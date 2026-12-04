//! The session-only `/api/drawings` JSON API behind the Excalidraw island (inventory §8), with
//! its status and key contract.

use laravel::db::{self, col};
use laravel::model::create;
use laravel::str::Uuid;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::models::{Drawing, User};
use app::support::sanctum::issue_token;

async fn drawing_of(user: &User, title: &str) -> laravel::Result<Drawing> {
    create!(Drawing {
        user_id: user.id,
        title: title,
        data: json!({ "type": "excalidraw", "elements": [{ "id": "a" }], "appState": {} }),
        thumbnail: "data:image/png;base64,AAAA",
    })
    .await
}

#[laravel::test]
async fn index_lists_only_my_drawings_most_recently_updated_first(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let older = drawing_of(&me, "Older").await?;
    db::table("drawings")
        .filter(col("id").eq(older.id))
        .update(db::values! { updated_at: laravel::now().minus(1.day()) })
        .await?;
    let newer = drawing_of(&me, "Newer").await?;
    drawing_of(&User::factory().create().await?, "Someone else's").await?;

    app.get("/api/drawings")
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_count(2)
        .assert_json_path("0.id", newer.id.to_string())
        .assert_json_path("0.title", "Newer")
        .assert_json_path("0.thumbnail", "data:image/png;base64,AAAA")
        .assert_json_path("0.is_public", false)
        .assert_json_path("1.id", older.id.to_string())
        .assert_exact_json_structure(json!({
            "*": ["id", "title", "thumbnail", "is_public", "updated_at", "created_at"],
        }));
    Ok(())
}

#[laravel::test]
async fn store_creates_an_untitled_drawing_owned_by_me(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let data = json!({ "type": "excalidraw", "version": 2, "elements": [{ "id": "x", "text": "hi" }], "appState": { "gridSize": null } });

    let created = app
        .post("/api/drawings")
        .acting_as(&me)
        .json(json!({ "data": data, "thumbnail": "data:image/png;base64,BBBB" }))
        .await;

    created.assert_created().assert_json_matches(|json| {
        json.has("id")
            .equals("user_id", me.id)
            .equals("title", "Untitled Drawing")
            .equals("data", data.clone())
            .equals("thumbnail", "data:image/png;base64,BBBB")
            .equals("is_public", false)
            .has("created_at")
            .has("updated_at")
    });
    let drawing = Drawing::find(created.json()["id"].as_str().unwrap_or_default().parse::<Uuid>()?)
        .await?
        .expect("stored");
    assert_eq!(drawing.user_id, me.id);
    assert_eq!(drawing.data, Some(data));
    Ok(())
}

#[laravel::test]
async fn store_keeps_a_given_title_and_ignores_is_public(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/api/drawings")
        .acting_as(&me)
        .json(json!({ "title": "Plan", "is_public": true }))
        .await
        .assert_created()
        .assert_json_path("title", "Plan")
        .assert_json_path("data", Value::Null)
        .assert_json_path("thumbnail", Value::Null)
        .assert_json_path("is_public", false);
    Ok(())
}

#[laravel::test]
async fn store_validates_like_soul(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/api/drawings")
        .acting_as(&me)
        .json(json!({ "title": "x".repeat(256), "data": "not a scene", "thumbnail": 5 }))
        .await
        .assert_unprocessable()
        .assert_json_path(
            "errors.title.0",
            "The title field must not be greater than 255 characters.",
        )
        .assert_json_path("errors.data.0", "The data field must be an array.")
        .assert_json_path("errors.thumbnail.0", "The thumbnail field must be a string.");
    app.post("/api/drawings")
        .acting_as(&me)
        .json(json!({ "data": [1, 2] }))
        .await
        .assert_created()
        .assert_json_path("data", json!([1, 2]));
    assert_eq!(Drawing::query().count().await?, 1);
    Ok(())
}

#[laravel::test]
async fn show_returns_my_drawing_with_every_column(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, "Mine").await?;

    app.get(format!("/api/drawings/{}", drawing.id))
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_matches(|json| {
            json.equals("id", drawing.id.to_string())
                .equals("user_id", me.id)
                .equals("title", "Mine")
                .equals(
                    "data",
                    json!({ "type": "excalidraw", "elements": [{ "id": "a" }], "appState": {} }),
                )
                .equals("thumbnail", "data:image/png;base64,AAAA")
                .equals("is_public", false)
                .has("created_at")
                .has("updated_at")
        });
    Ok(())
}

#[laravel::test]
async fn someone_elses_drawing_is_forbidden_for_every_action(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let theirs = drawing_of(&User::factory().create().await?, "Theirs").await?;
    let path = format!("/api/drawings/{}", theirs.id);

    app.get(&path)
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "message": "Forbidden" }));
    app.put(&path)
        .acting_as(&me)
        .json(json!({ "title": "Mine now" }))
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "message": "Forbidden" }));
    app.put(&path)
        .acting_as(&me)
        .json(json!({ "title": "x".repeat(256), "data": "invalid" }))
        .await
        .assert_forbidden();
    app.patch(format!("{path}/toggle-public"))
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "message": "Forbidden" }));
    app.delete(&path)
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_forbidden()
        .assert_exact_json(json!({ "message": "Forbidden" }));

    let theirs = Drawing::find(theirs.id).await?.expect("kept");
    assert_eq!(theirs.title, "Theirs");
    assert!(!theirs.is_public);
    Ok(())
}

#[laravel::test]
async fn update_changes_only_the_fields_sent(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, "Before").await?;
    let path = format!("/api/drawings/{}", drawing.id);

    app.put(&path)
        .acting_as(&me)
        .json(json!({ "title": "After", "is_public": true }))
        .await
        .assert_ok()
        .assert_json_matches(|json| {
            json.equals("id", drawing.id.to_string())
                .equals("user_id", me.id)
                .equals("title", "After")
                .equals("data", drawing.data.clone().unwrap_or_default())
                .equals("thumbnail", "data:image/png;base64,AAAA")
                .equals("is_public", true)
                .has("created_at")
                .has("updated_at")
        });
    app.put(&path)
        .acting_as(&me)
        .json(json!({ "data": { "elements": [] }, "thumbnail": null, "is_public": "0" }))
        .await
        .assert_ok()
        .assert_json_path("title", "After")
        .assert_json_path("data", json!({ "elements": [] }))
        .assert_json_path("thumbnail", Value::Null)
        .assert_json_path("is_public", false);
    Ok(())
}

#[laravel::test]
async fn update_keeps_not_null_columns_when_sent_null(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, "Named").await?;

    app.put(format!("/api/drawings/{}", drawing.id))
        .acting_as(&me)
        .json(json!({ "title": "", "is_public": null }))
        .await
        .assert_ok()
        .assert_json_path("title", "Named")
        .assert_json_path("is_public", false);
    Ok(())
}

#[laravel::test]
async fn update_validates_like_soul(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, "Named").await?;

    app.put(format!("/api/drawings/{}", drawing.id))
        .acting_as(&me)
        .json(json!({ "title": "x".repeat(256), "data": 3, "is_public": "maybe" }))
        .await
        .assert_unprocessable()
        .assert_json_path(
            "errors.title.0",
            "The title field must not be greater than 255 characters.",
        )
        .assert_json_path("errors.data.0", "The data field must be an array.")
        .assert_json_path("errors.is_public.0", "The is public field must be true or false.");
    Ok(())
}

#[laravel::test]
async fn toggle_public_flips_the_flag_and_returns_the_drawing(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, "Share me").await?;
    let path = format!("/api/drawings/{}/toggle-public", drawing.id);

    app.patch(&path)
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_matches(|json| {
            json.equals("id", drawing.id.to_string())
                .equals("user_id", me.id)
                .equals("title", "Share me")
                .has("data")
                .has("thumbnail")
                .equals("is_public", true)
                .has("created_at")
                .has("updated_at")
        });
    app.patch(&path)
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("is_public", false);
    Ok(())
}

#[laravel::test]
async fn destroy_deletes_my_drawing(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, "Bye").await?;

    app.delete(format!("/api/drawings/{}", drawing.id))
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_exact_json(json!({ "message": "Deleted" }));
    assert!(Drawing::find(drawing.id).await?.is_none());
    Ok(())
}

#[laravel::test]
async fn an_unknown_drawing_is_not_found(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.get(format!("/api/drawings/{}", laravel::str::uuid()))
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_not_found();
    app.get("/api/drawings/not-a-uuid")
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_not_found();
    Ok(())
}

#[laravel::test]
async fn guests_and_bearer_tokens_are_unauthenticated(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let token = issue_token(&user, "api-token").await?;

    app.get("/api/drawings")
        .header("accept", "application/json")
        .await
        .assert_unauthorized()
        .assert_exact_json(json!({ "message": "Unauthenticated." }));
    app.get("/api/drawings")
        .token(&token)
        .header("accept", "application/json")
        .await
        .assert_unauthorized();
    app.post("/api/drawings")
        .token(&token)
        .json(json!({ "title": "Nope" }))
        .await
        .assert_unauthorized();
    assert_eq!(Drawing::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn cross_site_writes_without_a_csrf_token_are_rejected(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.post("/api/drawings")
        .acting_as(&me)
        .header("sec-fetch-site", "cross-site")
        .json(json!({ "title": "Forged" }))
        .await
        .assert_status(419);
    assert_eq!(Drawing::query().count().await?, 0);
    Ok(())
}

#[laravel::test]
async fn data_round_trips_as_json_text_written_by_php(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let id = laravel::str::uuid();
    db::table("drawings")
        .insert(db::values! {
            id: id,
            user_id: me.id,
            title: "From PHP",
            data: r#"{"type":"excalidraw","elements":[{"id":"p","text":"café"}],"appState":[]}"#,
            is_public: 0,
            created_at: laravel::now().timestamp(),
            updated_at: laravel::now().timestamp(),
        })
        .await?;

    app.get(format!("/api/drawings/{id}"))
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok()
        .assert_json_path("data.elements.0.text", "café")
        .assert_json_path("data.appState", json!([]));

    app.put(format!("/api/drawings/{id}"))
        .acting_as(&me)
        .json(json!({ "data": { "elements": [{ "id": "q" }] } }))
        .await
        .assert_ok();
    let stored: Option<String> = db::table("drawings").filter(col("id").eq(id)).value("data").await?;
    let stored: Value = serde_json::from_str(&stored.unwrap_or_default())?;
    assert_eq!(stored, json!({ "elements": [{ "id": "q" }] }));
    Ok(())
}

#[laravel::test]
async fn saving_or_sharing_moves_a_drawing_to_the_top_of_the_list(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let first = drawing_of(&me, "First").await?;
    let second = drawing_of(&me, "Second").await?;
    db::table("drawings")
        .filter(col("id").eq(first.id))
        .update(db::values! { updated_at: laravel::now().minus(2.days()) })
        .await?;
    db::table("drawings")
        .filter(col("id").eq(second.id))
        .update(db::values! { updated_at: laravel::now().minus(1.day()) })
        .await?;

    app.put(format!("/api/drawings/{}", first.id))
        .acting_as(&me)
        .json(json!({ "title": "First, edited" }))
        .await
        .assert_ok();
    app.get("/api/drawings")
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_json_path("0.id", first.id.to_string());
    db::table("drawings")
        .filter(col("id").eq(first.id))
        .update(db::values! { updated_at: laravel::now().minus(1.hour()) })
        .await?;

    app.patch(format!("/api/drawings/{}/toggle-public", second.id))
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_ok();
    app.get("/api/drawings")
        .acting_as(&me)
        .header("accept", "application/json")
        .await
        .assert_json_path("0.id", second.id.to_string());
    Ok(())
}

#[laravel::test]
async fn a_drawing_may_be_bigger_than_the_default_body_limit(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let thumbnail = format!("data:image/png;base64,{}", "A".repeat(3 * 1024 * 1024));

    app.post("/api/drawings")
        .acting_as(&me)
        .json(json!({ "title": "Big", "thumbnail": thumbnail }))
        .await
        .assert_created();
    Ok(())
}
