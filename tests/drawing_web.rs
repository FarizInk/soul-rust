//! The Excalidraw pages (inventory §8): server-rendered views that mount the React island from
//! `resources/js/excalidraw.ts`, not Inertia pages.

use laravel::model::create;
use laravel::testing::prelude::*;
use serde_json::Value;

use app::models::{Drawing, User};

const HOSTILE_TITLE: &str = r#""><script>alert('x')</script>&"#;

fn url(path: &str) -> String {
    format!("{}{path}", laravel::config().app.url)
}

async fn drawing_of(user: &User, title: &str, is_public: bool) -> laravel::Result<Drawing> {
    create!(Drawing {
        user_id: user.id,
        title: title,
        data: json!({ "elements": [{ "id": "a", "text": HOSTILE_TITLE }], "appState": {}, "files": {} }),
        is_public: is_public,
    })
    .await
}

/// The JSON a page put in `attribute`, as the browser's `dataset` reads it.
fn embedded_json(html: &str, attribute: &str) -> Value {
    let start = html.find(&format!("{attribute}='")).expect("attribute present") + attribute.len() + 2;
    let end = start + html[start..].find('\'').expect("attribute closed");
    let decoded = html[start..end]
        .replace("&#x27;", "'")
        .replace("&quot;", "\"")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&amp;", "&");

    serde_json::from_str(&decoded).expect("valid JSON")
}

#[laravel::test]
async fn guests_are_sent_to_login_from_the_private_pages(app: Application) -> laravel::Result<()> {
    let drawing = drawing_of(&User::factory().create().await?, "Mine", false).await?;

    app.get("/excalidraw").await.assert_redirect_to(url("/login"));
    app.get("/excalidraw/new").await.assert_redirect_to(url("/login"));
    app.get(format!("/excalidraw/{}", drawing.id))
        .await
        .assert_redirect_to(url("/login"));
    Ok(())
}

#[laravel::test]
async fn the_list_page_embeds_my_drawings_for_the_island(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, HOSTILE_TITLE, false).await?;
    drawing_of(&User::factory().create().await?, "Theirs", false).await?;

    let page = app.get("/excalidraw").acting_as(&me).await;

    page.assert_ok()
        .assert_view_is("excalidraw.index")
        .assert_see_html(r#"<div id="excalidraw-list" data-drawings='"#)
        .assert_see("<title>Excalidraw - ")
        .assert_dont_see_html("<script>alert(");
    let drawings = embedded_json(&page.text(), "data-drawings");
    assert_eq!(drawings.as_array().map(Vec::len), Some(1));
    assert_eq!(drawings[0]["id"], drawing.id.to_string());
    assert_eq!(drawings[0]["title"], HOSTILE_TITLE);
    assert!(drawings[0].get("data").is_none());
    Ok(())
}

#[laravel::test]
async fn the_new_page_mounts_an_empty_editor(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.get("/excalidraw/new")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_view_is("excalidraw.editor")
        .assert_see_html("data-drawing='null'")
        .assert_see_html(r#"data-drawing-id="""#);
    Ok(())
}

#[laravel::test]
async fn the_editor_embeds_my_drawing_and_forbids_others(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;
    let drawing = drawing_of(&me, HOSTILE_TITLE, false).await?;

    let page = app.get(format!("/excalidraw/{}", drawing.id)).acting_as(&me).await;

    page.assert_ok()
        .assert_view_is("excalidraw.editor")
        .assert_see_html(&format!(r#"data-drawing-id="{}""#, drawing.id))
        .assert_dont_see_html("<script>alert(");
    let embedded = embedded_json(&page.text(), "data-drawing");
    assert_eq!(embedded["id"], drawing.id.to_string());
    assert_eq!(embedded["title"], HOSTILE_TITLE);
    assert_eq!(embedded["data"]["elements"][0]["text"], HOSTILE_TITLE);
    assert_eq!(embedded["is_public"], false);

    app.get(format!("/excalidraw/{}", drawing.id))
        .acting_as(&User::factory().create().await?)
        .await
        .assert_forbidden();
    Ok(())
}

#[laravel::test]
async fn a_public_drawing_is_shared_with_anyone(app: Application) -> laravel::Result<()> {
    let drawing = drawing_of(&User::factory().create().await?, HOSTILE_TITLE, true).await?;

    let page = app.get(format!("/excalidraw/s/{}", drawing.id)).await;

    page.assert_ok()
        .assert_view_is("excalidraw.share")
        .assert_see_html(r#"<div id="excalidraw-share" data-drawing='"#)
        .assert_dont_see_html("<script>alert(")
        .assert_dont_see_html(r#""><script>"#);
    let embedded = embedded_json(&page.text(), "data-drawing");
    assert_eq!(embedded["id"], drawing.id.to_string());
    assert_eq!(embedded["title"], HOSTILE_TITLE);
    assert_eq!(embedded["data"]["elements"][0]["text"], HOSTILE_TITLE);
    assert_eq!(embedded["is_public"], true);
    Ok(())
}

#[laravel::test]
async fn a_private_or_unknown_drawing_is_not_shared(app: Application) -> laravel::Result<()> {
    let owner = User::factory().create().await?;
    let drawing = drawing_of(&owner, "Private", false).await?;

    app.get(format!("/excalidraw/s/{}", drawing.id))
        .await
        .assert_not_found();
    app.get(format!("/excalidraw/s/{}", drawing.id))
        .acting_as(&owner)
        .await
        .assert_not_found();
    app.get("/excalidraw/s/not-a-drawing").await.assert_not_found();
    Ok(())
}

#[laravel::test]
async fn the_island_pages_carry_the_csrf_meta(app: Application) -> laravel::Result<()> {
    let me = User::factory().create().await?;

    app.get("/excalidraw")
        .acting_as(&me)
        .await
        .assert_ok()
        .assert_see_html(r#"<meta name="csrf-token" content=""#);
    Ok(())
}
