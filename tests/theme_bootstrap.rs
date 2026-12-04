//! soul's `tests/Feature/ThemeBootstrapTest.php`: the dark-default theme is applied before the
//! first paint, on Inertia pages and on the Excalidraw share page alike.

use laravel::model::create;
use laravel::testing::prelude::*;

use app::models::{Drawing, User};

#[laravel::test]
async fn bootstraps_the_dark_default_theme_before_paint_on_inertia_pages(app: Application) -> laravel::Result<()> {
    app.get("/login")
        .await
        .assert_ok()
        .assert_see_html(r##"<meta name="theme-color" content="#09070f">"##)
        .assert_see_html("localStorage.getItem('theme') || 'dark'")
        .assert_see_html("dataset.theme = 'light'")
        .assert_dont_see("fonts.bunny.net");
    Ok(())
}

#[laravel::test]
async fn bootstraps_the_same_theme_on_the_excalidraw_share_page(app: Application) -> laravel::Result<()> {
    let drawing = create!(Drawing {
        user_id: User::factory().create().await?.id,
        title: "Public sketch",
        data: json!({ "elements": [], "appState": {}, "files": {} }),
        is_public: true,
    })
    .await?;

    app.get(format!("/excalidraw/s/{}", drawing.id))
        .await
        .assert_ok()
        .assert_see_html(r##"<meta name="theme-color" content="#09070f">"##)
        .assert_see_html("localStorage.getItem('theme') || 'dark'")
        .assert_dont_see("fonts.bunny.net");
    Ok(())
}
