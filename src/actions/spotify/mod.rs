//! soul's Spotify connection (inventory §12, spec §4.14): the OAuth round trip that stores the
//! token in `metadata.spotify-token`, and the auto-refreshing token fariz.dev reads. The stored
//! JSON keeps soul's shape so a rollback reads it unchanged.

use laravel::http::client;
use laravel::model::create;
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;
use serde_json::{Value, json};

use crate::config::services::Spotify;
use crate::models::Metadata;
use crate::rules::parse_php_date;

const TOKEN: &str = "spotify-token";
const AUTHORIZE_URL: &str = "https://accounts.spotify.com/authorize";
const TOKEN_URL: &str = "https://accounts.spotify.com/api/token";
/// soul refreshed a minute early so fariz.dev never receives a token about to lapse.
const REFRESH_MARGIN_SECONDS: i64 = 60;

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum TokenError {
    #[error("No Spotify token available. Please connect Spotify first.")]
    NoToken,
    #[error("Failed to refresh token")]
    RefreshFailed,
}

#[derive(Debug, Serialize)]
pub struct AccessToken {
    pub access_token: Value,
    pub token_type: Value,
    pub expires_at: Value,
}

/// `SPOTIFY_SCOPES`, a comma-separated list.
pub fn scopes() -> Vec<String> {
    config()
        .scopes
        .split(',')
        .map(str::trim)
        .filter(|scope| !scope.is_empty())
        .map(str::to_owned)
        .collect()
}

pub fn authorize_url(scopes: &[String], state: &str) -> String {
    let config = config();
    let params = [
        ("response_type", "code"),
        ("client_id", config.client_id.as_deref().unwrap_or_default()),
        ("scope", &scopes.join(" ")),
        ("state", state),
        ("redirect_uri", config.redirect_uri.as_deref().unwrap_or_default()),
    ];

    url::Url::parse_with_params(AUTHORIZE_URL, params)
        .expect("a valid URL")
        .into()
}

/// The stored token row, created empty first if missing (soul's `getSpotifyToken`).
pub async fn token_row() -> laravel::Result<Metadata> {
    if let Some(row) = find_row().await? {
        return Ok(row);
    }

    create!(Metadata {
        name: TOKEN,
        data: json!({
            "access_token": "",
            "token_type": "",
            "expires_in": 0,
            "refresh_token": "",
            "scope": "",
            "expires_at": null,
        }),
    })
    .await
}

/// Trades the callback's `code` for a token and stores it. `false` when Spotify refuses.
pub async fn connect(code: &str) -> laravel::Result<bool> {
    let config = config();
    let Some(token) = request_token(&[
        ("code", code),
        ("redirect_uri", config.redirect_uri.as_deref().unwrap_or_default()),
        ("grant_type", "authorization_code"),
        ("client_id", config.client_id.as_deref().unwrap_or_default()),
        ("client_secret", config.client_secret.as_deref().unwrap_or_default()),
    ])
    .await
    else {
        return Ok(false);
    };

    let text = |key: &str| token.get(key).cloned().unwrap_or_else(|| json!(""));
    let expires_in = token.get("expires_in").and_then(Value::as_i64);
    let data = json!({
        "access_token": text("access_token"),
        "token_type": text("token_type"),
        "expires_in": expires_in.unwrap_or(0),
        "refresh_token": text("refresh_token"),
        "scope": text("scope"),
        "expires_at": iso8601(laravel::now().timestamp() + expires_in.unwrap_or(3600).seconds()),
    });
    store(data).await?;

    Ok(true)
}

/// The stored access token, refreshed first when it lapses within a minute.
pub async fn access_token() -> laravel::Result<Result<AccessToken, TokenError>> {
    let mut token = token_row().await?.data;
    if filled(&token, "access_token").is_none() || filled(&token, "refresh_token").is_none() {
        return Ok(Err(TokenError::NoToken));
    }

    let expires_at = token.get("expires_at").and_then(Value::as_str).and_then(parse_php_date);
    let lapsing = expires_at.is_some_and(|at| at - REFRESH_MARGIN_SECONDS.seconds() < laravel::now().timestamp());
    if lapsing {
        let Some(refreshed) = refresh(&token).await? else {
            return Ok(Err(TokenError::RefreshFailed));
        };
        token = refreshed;
    }

    let token_type = match token.get("token_type") {
        None | Some(Value::Null) => json!("Bearer"),
        Some(token_type) => token_type.clone(),
    };

    Ok(Ok(AccessToken {
        access_token: token["access_token"].clone(),
        token_type,
        expires_at: token.get("expires_at").cloned().unwrap_or(Value::Null),
    }))
}

async fn refresh(current: &Value) -> laravel::Result<Option<Value>> {
    let config = config();
    let refresh_token = filled(current, "refresh_token").unwrap_or_default();
    let Some(token) = request_token(&[
        ("grant_type", "refresh_token"),
        ("refresh_token", refresh_token),
        ("client_id", config.client_id.as_deref().unwrap_or_default()),
        ("client_secret", config.client_secret.as_deref().unwrap_or_default()),
    ])
    .await
    else {
        return Ok(None);
    };

    let field = |key: &str| token.get(key).cloned().unwrap_or(Value::Null);
    // Spotify may rotate the refresh token; without a new one the old one stays valid.
    let refresh_token = filled(&token, "refresh_token").unwrap_or(refresh_token);
    let mut data = json!({
        "access_token": field("access_token"),
        "token_type": field("token_type"),
        "expires_in": field("expires_in"),
        "refresh_token": refresh_token,
        "scope": field("scope"),
    });
    if let Some(expires_in) = token
        .get("expires_in")
        .and_then(Value::as_i64)
        .filter(|seconds| *seconds > 0)
    {
        data["expires_at"] = json!(iso8601(laravel::now().timestamp() + expires_in.seconds()));
    }
    store(data.clone()).await?;

    Ok(Some(data))
}

/// POSTs the form to Spotify's token endpoint; `None` when it fails or can't be reached.
async fn request_token(form: &[(&str, &str)]) -> Option<Value> {
    match client::post(TOKEN_URL).form(form.to_vec()).await {
        Ok(response) if response.successful() => response.json::<Value>().ok(),
        Ok(response) => {
            tracing::warn!(status = %response.status(), body = %response.text(), "Spotify token request failed");
            None
        }
        Err(error) => {
            tracing::warn!(%error, "Spotify token request failed");
            None
        }
    }
}

async fn store(data: Value) -> laravel::Result<()> {
    match find_row().await? {
        Some(mut row) => row.update().data(data).await?,
        None => {
            create!(Metadata {
                name: TOKEN,
                data: data
            })
            .await?;
        }
    }

    Ok(())
}

async fn find_row() -> laravel::Result<Option<Metadata>> {
    Metadata::query().filter(Metadata::name.eq(TOKEN)).first().await
}

/// Carbon's `toIso8601String()`, which soul wrote after a refresh.
fn iso8601(at: Timestamp) -> String {
    at.strftime("%Y-%m-%dT%H:%M:%S+00:00").to_string()
}

fn filled<'a>(token: &'a Value, key: &str) -> Option<&'a str> {
    token.get(key).and_then(Value::as_str).filter(|value| !value.is_empty())
}

fn config() -> Spotify {
    laravel::config().section::<Spotify>().clone()
}
