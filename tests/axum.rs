//! The extractor and the header helpers inside a real axum router.
use axum::{Router, body::Body, response::IntoResponse, routing::post};
use http::{HeaderMap, Request, StatusCode};
use prefer_header::{Applied, Preferences, Return};
use tower::ServiceExt;

async fn create(prefer: Preferences) -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    if prefer.return_preference() == Some(Return::Minimal) {
        Applied::new()
            .return_preference(Return::Minimal)
            .write_to(&mut headers);
        return (StatusCode::NO_CONTENT, headers, String::new());
    }
    (StatusCode::CREATED, headers, "{\"id\":1}".to_owned())
}

async fn send(prefer: Option<&str>) -> http::Response<Body> {
    let mut request = Request::post("/");
    if let Some(prefer) = prefer {
        request = request.header("prefer", prefer);
    }
    let app = Router::new().route("/", post(create));
    app.oneshot(request.body(Body::empty()).unwrap())
        .await
        .unwrap()
}

#[tokio::test]
async fn a_preference_changes_the_response() {
    let minimal = send(Some("return=minimal")).await;
    assert_eq!(minimal.status(), StatusCode::NO_CONTENT);
    assert_eq!(minimal.headers()["preference-applied"], "return=minimal");
    assert_eq!(minimal.headers()["vary"], "prefer");
}

#[tokio::test]
async fn requests_without_usable_preferences_are_not_rejected() {
    for prefer in [None, Some(""), Some("===")] {
        let response = send(prefer).await;
        assert_eq!(response.status(), StatusCode::CREATED);
        assert!(!response.headers().contains_key("preference-applied"));
    }
}

#[test]
fn vary_is_extended_only_when_needed() {
    for existing in ["*", "accept, Prefer"] {
        let mut headers = HeaderMap::new();
        headers.insert("vary", existing.parse().unwrap());
        Applied::new().respond_async().write_to(&mut headers);
        assert_eq!(headers.get_all("vary").iter().count(), 1);
    }
}
