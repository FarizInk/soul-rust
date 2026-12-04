//! soul's `tests/Unit/ShortLink/VisitorContextTest.php`.

use laravel::testing::prelude::*;

use app::support::visitor_context::{Visit, VisitorContext};

const IPHONE: &str = "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
const IPAD: &str = "Mozilla/5.0 (iPad; CPU OS 17_0 like Mac OS X) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/17.0 Mobile/15E148 Safari/604.1";
const ANDROID: &str =
    "Mozilla/5.0 (Linux; Android 14; Pixel 8) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Mobile Safari/537.36";
const ANDROID_TABLET: &str =
    "Mozilla/5.0 (Linux; Android 14; SM-X710) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";
const WINDOWS_CHROME: &str =
    "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/130.0 Safari/537.36";

fn agent(user_agent: &str) -> VisitorContext {
    VisitorContext::from_visit(&Visit {
        user_agent: Some(user_agent),
        ip: "127.0.0.1",
        ..Visit::default()
    })
}

#[laravel::test]
async fn parses_a_desktop_chrome_visit(_app: Application) {
    let visitor = VisitorContext::from_visit(&Visit {
        user_agent: Some(WINDOWS_CHROME),
        ip: "203.0.113.9",
        country: Some("ID"),
        referrer: Some("https://www.Twitter.com/x/status/1"),
        query_string: None,
    });

    assert!(!visitor.is_bot);
    assert_eq!(visitor.device_type, "desktop");
    assert_eq!(visitor.browser, Some("Chrome"));
    assert_eq!(visitor.os, Some("Windows"));
    assert_eq!(visitor.country.as_deref(), Some("ID"));
    assert_eq!(visitor.referrer_host.as_deref(), Some("twitter.com"));
    assert_eq!(
        visitor.referrer_url.as_deref(),
        Some("https://www.Twitter.com/x/status/1")
    );
}

#[laravel::test]
async fn tells_edge_apart_from_chrome(_app: Application) {
    assert_eq!(agent(&format!("{WINDOWS_CHROME} Edg/130.0")).browser, Some("Edge"));
}

#[laravel::test]
async fn flags_preview_bots_and_empty_user_agents(_app: Application) {
    for user_agent in [
        "WhatsApp/2.23.20.0 A",
        "TelegramBot (like TwitterBot)",
        "facebookexternalhit/1.1",
        "curl/8.4.0",
        "",
        "   ",
    ] {
        let visitor = agent(user_agent);

        assert!(visitor.is_bot, "{user_agent:?} should be a bot");
        assert_eq!(visitor.device_type, "bot");
        assert_eq!((visitor.browser, visitor.os), (None, None));
    }

    let missing = VisitorContext::from_visit(&Visit {
        ip: "127.0.0.1",
        ..Visit::default()
    });
    assert!(missing.is_bot);
}

#[laravel::test]
async fn detects_iphone_safari_and_ipad(_app: Application) {
    let iphone = agent(IPHONE);

    assert_eq!(
        (iphone.device_type, iphone.browser, iphone.os),
        ("mobile", Some("Safari"), Some("iOS"))
    );
    assert_eq!(agent(IPAD).device_type, "tablet");
}

#[laravel::test]
async fn detects_android_mobile_and_tablet(_app: Application) {
    let phone = agent(ANDROID);

    assert_eq!(
        (phone.device_type, phone.browser, phone.os),
        ("mobile", Some("Chrome"), Some("Android"))
    );
    assert_eq!(agent(ANDROID_TABLET).device_type, "tablet");
}

#[laravel::test]
async fn checks_browsers_and_systems_in_soul_order(_app: Application) {
    let cases = [
        (
            "Mozilla/5.0 (Windows NT 10.0) Chrome/130.0 Safari/537.36 OPR/115.0",
            "Opera",
            "Windows",
        ),
        (
            "Mozilla/5.0 (Linux; Android 14) SamsungBrowser/25.0 Chrome/121.0 Mobile Safari/537.36",
            "Samsung Internet",
            "Android",
        ),
        (
            "Mozilla/5.0 (iPhone; CPU iPhone OS 17_0 like Mac OS X) FxiOS/130.0 Mobile/15E148 Safari/605.1.15",
            "Firefox",
            "iOS",
        ),
        (
            "Mozilla/5.0 (X11; CrOS x86_64 14541.0.0) Chrome/130.0 Safari/537.36",
            "Chrome",
            "ChromeOS",
        ),
        (
            "Mozilla/5.0 (X11; Linux x86_64; rv:131.0) Gecko/20100101 Firefox/131.0",
            "Firefox",
            "Linux",
        ),
        ("Mozilla/5.0", "Other", "Other"),
    ];

    for (user_agent, browser, os) in cases {
        let visitor = agent(user_agent);
        assert_eq!((visitor.browser, visitor.os), (Some(browser), Some(os)), "{user_agent}");
    }
    assert_eq!(agent("Mozilla/5.0").device_type, "unknown");
}

#[laravel::test]
async fn drops_unknown_country_codes_and_never_exposes_the_raw_ip(_app: Application) {
    for code in ["XX", "T1", "IDN", "1D", ""] {
        let visitor = VisitorContext::from_visit(&Visit {
            user_agent: Some("Mozilla/5.0"),
            ip: "198.51.100.7",
            country: Some(code),
            ..Visit::default()
        });

        assert_eq!(visitor.country, None, "{code}");
        assert_eq!(visitor.visitor_hash.len(), 32);
        assert!(!visitor.visitor_hash.contains("198.51.100.7"));
    }

    let lower = VisitorContext::from_visit(&Visit {
        ip: "1.1.1.1",
        country: Some(" sg "),
        ..Visit::default()
    });
    assert_eq!(lower.country.as_deref(), Some("SG"));
}

#[laravel::test]
async fn keeps_the_raw_incoming_query_string(_app: Application) {
    let visitor = VisitorContext::from_visit(&Visit {
        ip: "127.0.0.1",
        query_string: Some("utm_source=wa&x=1"),
        ..Visit::default()
    });

    assert_eq!(visitor.query_string.as_deref(), Some("utm_source=wa&x=1"));
}

#[laravel::test]
async fn referrer_host_follows_php_parse_url(_app: Application) {
    let host = |referrer: &str| {
        VisitorContext::from_visit(&Visit {
            ip: "127.0.0.1",
            referrer: Some(referrer),
            ..Visit::default()
        })
        .referrer_host
    };

    assert_eq!(
        host("https://user:pw@WWW.Example.COM:8443/path?q=1").as_deref(),
        Some("example.com")
    );
    assert_eq!(
        host("android-app://com.google.android.gm/").as_deref(),
        Some("com.google.android.gm")
    );
    assert_eq!(host("//cdn.example.com/x").as_deref(), Some("cdn.example.com"));
    assert_eq!(host("not a url"), None);
}

fn app_with_soul_key() -> Application {
    app::testing::configure()
        .with_env("APP_KEY", "base64:J63qRTDLub5NuZvP+kb8YIorGS6qFYHKVo6u7179stY=")
        .create()
}

/// The hash must equal soul's `substr(hash('sha256', ip|ua|config('app.key')), 0, 32)`,
/// with the `base64:` key as written, so existing unique-visitor counts stay whole.
#[laravel::test(app = app_with_soul_key)]
async fn visitor_hash_matches_soul(_app: Application) {
    let visitor = VisitorContext::from_visit(&Visit {
        user_agent: Some("  Mozilla/5.0 "),
        ip: "203.0.113.9",
        ..Visit::default()
    });

    // python3 -c "import hashlib; print(hashlib.sha256(b'203.0.113.9|Mozilla/5.0|base64:J63q...stY=').hexdigest()[:32])"
    assert_eq!(visitor.visitor_hash, "c2db5035a2021a1cd882b6c5d78eff5f");
}
