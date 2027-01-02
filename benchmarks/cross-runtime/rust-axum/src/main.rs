//! Equivalent 3-route commerce HTTP server in Rust + Axum for `WI-042` cross-runtime benchmarks.

use axum::{
    extract::{Path, Query},
    http::{HeaderMap, StatusCode},
    routing::{get, post},
    Json, Router,
};
use serde::Deserialize;
use serde_json::{json, Value};

#[derive(Deserialize)]
struct TaxQuery {
    rate: i64,
}

#[derive(Deserialize)]
struct VipBody {
    active: bool,
}

async fn healthz() -> Json<Value> {
    Json(json!({ "status": "ok", "runtime": "rust-axum" }))
}

async fn discount(Json(payload): Json<Value>) -> (StatusCode, Json<Value>) {
    if let Some(arr) = payload.as_array() {
        if arr.len() == 2 {
            if let (Some(a), Some(b)) = (arr[0].as_i64(), arr[1].as_i64()) {
                return (
                    StatusCode::OK,
                    Json(json!({ "result": (a as i32).wrapping_sub(b as i32) })),
                );
            }
        }
    }
    if let (Some(a), Some(b)) = (
        payload.get("subtotal").and_then(Value::as_i64),
        payload.get("discount").and_then(Value::as_i64),
    ) {
        return (
            StatusCode::OK,
            Json(json!({ "result": (a as i32).wrapping_sub(b as i32) })),
        );
    }
    (StatusCode::BAD_REQUEST, Json(json!({ "error": "E_INVALID_ARGS" })))
}

async fn tax(Path(amount): Path<i64>, Query(q): Query<TaxQuery>) -> Json<Value> {
    Json(json!({ "result": (amount.wrapping_mul(q.rate)) / 100 }))
}

async fn vip(headers: HeaderMap, Json(body): Json<VipBody>) -> (StatusCode, Json<Value>) {
    let Some(orders) = headers
        .get("x-orders")
        .and_then(|v| v.to_str().ok())
        .and_then(|s| s.parse::<i32>().ok())
    else {
        return (StatusCode::BAD_REQUEST, Json(json!({ "error": "E_MISSING_HEADER" })));
    };
    (
        StatusCode::OK,
        Json(json!({ "result": orders >= 5 && body.active })),
    )
}

#[tokio::main]
async fn main() {
    let port = std::env::var("PORT").unwrap_or_else(|_| "18085".to_string());
    let addr = format!("127.0.0.1:{port}");
    let app = Router::new()
        .route("/healthz", get(healthz))
        .route("/discount", post(discount))
        .route("/tax/:amount", get(tax))
        .route("/vip", post(vip));
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("bind axum listener");
    eprintln!(
        "{}",
        json!({ "event": "server_started", "runtime": "rust-axum", "bind": format!("http://{addr}") })
    );
    axum::serve(listener, app).await.expect("serve axum");
}
