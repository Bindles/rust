use app::models::User;
use laravel::testing::prelude::*;

fn xsrf(response: &laravel::testing::TestResponse) -> String {
    let raw = response
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|value| value.to_str().ok())
        .find_map(|value| {
            let (name, rest) = value.split_once('=')?;
            (name == "XSRF-TOKEN").then(|| rest.split(';').next().unwrap_or("").to_owned())
        })
        .expect("the response sets an XSRF token");

    let bytes = raw.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(byte) = u8::from_str_radix(hex, 16) {
                out.push(byte as char);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i] as char);
        i += 1;
    }
    out
}

fn channel(id: u64) -> String {
    format!("private-example-channel.{id}")
}

#[laravel::test]
async fn a_guest_cannot_authorize_a_private_channel(app: Application) {
    let page = app.get("/").await;
    let token = xsrf(&page);

    let response = app
        .post("/broadcasting/auth")
        .with_cookies_from(&page)
        .header("x-xsrf-token", &token)
        .json(serde_json::json!({ "socket_id": "3.97", "channel_name": channel(1) }))
        .await;

    assert!(
        response.status() == 401 || response.status() == 403,
        "a guest must be refused, got {}",
        response.status()
    );
    assert!(
        !response.text().contains("\"auth\""),
        "a guest must not receive a subscription grant"
    );
}

#[laravel::test]
async fn a_user_can_authorize_their_own_private_channel(app: Application) {
    let user = User::factory().create().await.expect("user");
    let page = app.get("/").acting_as(&user).await;
    let token = xsrf(&page);

    let response = app
        .post("/broadcasting/auth")
        .acting_as(&user)
        .with_cookies_from(&page)
        .header("x-xsrf-token", &token)
        .json(serde_json::json!({ "socket_id": "3.97", "channel_name": channel(user.id) }))
        .await;

    response.assert_ok();
    assert!(
        response.text().contains("\"auth\""),
        "the owner must receive a subscription grant"
    );
}

#[laravel::test]
async fn a_user_cannot_authorize_another_users_private_channel(app: Application) {
    let owner = User::factory().create().await.expect("owner");
    let other = User::factory().create().await.expect("other");
    let page = app.get("/").acting_as(&other).await;
    let token = xsrf(&page);

    app.post("/broadcasting/auth")
        .acting_as(&other)
        .with_cookies_from(&page)
        .header("x-xsrf-token", &token)
        .json(serde_json::json!({ "socket_id": "3.97", "channel_name": channel(owner.id) }))
        .await
        .assert_forbidden();
}

#[laravel::test]
async fn a_browser_404_renders_the_apps_inertia_error_page(app: Application) {
    let response = app.get("/no-such-page").await;

    response.assert_not_found();
    let body = response.text();
    assert!(body.contains("data-page"), "the response must be an Inertia page");
    assert!(body.contains("Error"), "the page component must be Error");
}

#[laravel::test]
async fn an_unknown_api_route_still_answers_as_api(app: Application) {
    let response = app.get("/api/no-such-route").await;

    response.assert_not_found();
    assert!(
        !response.text().contains("data-page"),
        "an API caller must not receive the Inertia error page"
    );
}

#[laravel::test]
async fn a_cors_preflight_can_be_cached_for_a_day(app: Application) {
    let response = app
        .request(laravel::http::Method::OPTIONS, "/api/status")
        .header("origin", "https://app.example.com")
        .header("access-control-request-method", "GET")
        .await;

    response.assert_ok();
    assert_eq!(response.header("access-control-max-age"), Some("86400"));
}

#[laravel::test]
async fn the_skeleton_does_not_publish_the_framework_version(app: Application) {
    let page = app.get("/").await;
    assert!(
        !page.text().contains(laravel::VERSION),
        "the welcome page must not disclose the framework version"
    );

    app.get("/api/version").await.assert_not_found();
    let status = app.get("/api/status").await;
    status.assert_ok();
    assert!(
        !status.text().contains(laravel::VERSION),
        "the API must not disclose the framework version"
    );
}

#[laravel::test]
async fn every_response_carries_the_policy_headers(app: Application) {
    for path in ["/", "/api/status", "/no-such-page"] {
        let response = app.get(path).await;

        assert_eq!(
            response.header("referrer-policy"),
            Some("strict-origin-when-cross-origin"),
            "{path} must send a referrer policy"
        );
        assert_eq!(
            response.header("permissions-policy"),
            Some("camera=(), microphone=(), geolocation=()"),
            "{path} must send a permissions policy"
        );
        assert_eq!(
            response.header("x-content-type-options"),
            Some("nosniff"),
            "{path} must refuse MIME sniffing"
        );
    }
}
