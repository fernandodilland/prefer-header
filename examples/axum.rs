//! A handler that lets the client choose between a full and an empty answer.
//!
//! ```sh
//! cargo run --example axum --features axum-08
//! curl -i -X POST -H 'Prefer: return=minimal' http://127.0.0.1:3000/orders
//! ```
use axum::{Router, response::IntoResponse, routing::post};
use http::{HeaderMap, StatusCode};
use prefer_header::{Applied, Preferences, Return};

async fn create_order(prefer: Preferences) -> impl IntoResponse {
    let mut headers = HeaderMap::new();
    if prefer.return_preference() == Some(Return::Minimal) {
        Applied::new()
            .return_preference(Return::Minimal)
            .write_to(&mut headers);
        return (StatusCode::NO_CONTENT, headers, "");
    }
    (
        StatusCode::CREATED,
        headers,
        r#"{"id": 1, "status": "new"}"#,
    )
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> std::io::Result<()> {
    let app = Router::new().route("/orders", post(create_order));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await?;
    axum::serve(listener, app).await
}
