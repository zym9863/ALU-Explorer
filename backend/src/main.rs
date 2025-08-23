use axum::{
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;
use tower::ServiceBuilder;
use tower_http::{
    cors::{Any, CorsLayer},
    services::ServeDir,
};

mod handlers;
mod models;
mod services;
mod utils;

use handlers::{arithmetic, circuit};

#[derive(Serialize)]
struct HealthResponse {
    status: String,
    message: String,
}

/// 健康检查端点
async fn health() -> Json<HealthResponse> {
    Json(HealthResponse {
        status: "ok".to_string(),
        message: "ALU Explorer API is running".to_string(),
    })
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // 创建CORS层
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods(Any)
        .allow_headers(Any);

    // 创建API路由
    let api_routes = Router::new()
        .route("/health", get(health))
        .route("/arithmetic/calculate", post(arithmetic::calculate))
        .route("/circuit/simulate", post(circuit::simulate))
        .route("/circuit/gates", get(circuit::get_available_gates));

    // 创建主应用路由
    let app = Router::new()
        .nest("/api", api_routes)
        .nest_service("/", ServeDir::new("../frontend/dist"))
        .layer(ServiceBuilder::new().layer(cors));

    // 启动服务器
    let addr = SocketAddr::from(([0, 0, 0, 0], 3000));
    println!("ALU Explorer server running on http://{}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
