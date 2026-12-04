use laravel::testing::prelude::*;

#[laravel::test]
async fn api_health_shape(app: Application) {
    let response = app.get("/api/health").await;

    response
        .assert_ok()
        .assert_json_path("status", "ok")
        .assert_json_path("service", "api")
        .assert_json_path("version", "1.0.0");
    let timestamp = response.json()["timestamp"].as_str().unwrap_or_default().to_owned();
    assert!(
        timestamp.len() >= 25 && timestamp.as_bytes()[10] == b'T',
        "`{timestamp}` is not ISO 8601"
    );
}

#[laravel::test]
async fn framework_health_is_up(app: Application) {
    app.get("/up").await.assert_ok();
}
