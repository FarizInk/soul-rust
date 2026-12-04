//! The public `GET /s/{slug}` redirect. It lives in a route file with no middleware
//! group, so visitors never get a session, cookie or CSRF token (spec §4.9).

use laravel::http::{HeaderValue, Method, header};
use laravel::prelude::*;

use crate::actions::short_links;
use crate::support::visitor_context::VisitorContext;

pub async fn show(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    if !is_slug(&slug) {
        laravel::abort!(404);
    }
    let Some(link) = short_links::resolve(&slug).await? else {
        laravel::abort!(404);
    };

    // HEAD comes from link checkers and monitors, not people opening the link...
    if request.method() != Method::HEAD
        && let Err(error) = short_links::record_click(&link, &VisitorContext::from_request(&request)).await
    {
        tracing::warn!(slug = %link.slug, %error, "Failed to record short link click");
    }

    let destination = short_links::build_destination_url(&link.destination_url, request.uri().query());

    Ok(redirect_away(&destination))
}

/// soul's route constraint `[A-Za-z0-9-]{1,64}`.
fn is_slug(slug: &str) -> bool {
    (1..=64).contains(&slug.len()) && slug.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
}

// LARAVEL-RUST-UPGRADE: cek apakah `Redirect::to` sudah menerima Location dengan byte non-ASCII (obs-text); kalau ya, ganti fungsi ini dengan `Redirect::to(..).header("Cache-Control", ..)`
/// `redirect()->away()` sends the URL as is. `Redirect::to` only accepts visible ASCII,
/// which would turn a destination with raw UTF-8 into a 500...
fn redirect_away(destination: &str) -> Response {
    let Ok(location) = HeaderValue::from_bytes(destination.as_bytes()) else {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    };

    let mut response = StatusCode::FOUND.into_response();
    response.headers_mut().insert(header::LOCATION, location);
    response
        .headers_mut()
        .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store, max-age=0"));

    response
}
