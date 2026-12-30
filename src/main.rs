use axum::{http::StatusCode, routing::get, Router};
use tokio::process::Command;

#[tokio::main(flavor = "current_thread")]
async fn main() {
    let app = Router::new()
        .route("/healthz", get(|| async { "ok" }))
        .route("/hostname", get(|| async {
            Command::new("hostname").output().await
                .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
                .map_err(|e| (StatusCode::INTERNAL_SERVER_ERROR, e.to_string()))
        }));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
