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
        .nest_service("/", ServeDir::new("./frontend/dist"))
        .layer(ServiceBuilder::new().layer(cors));

    // 从环境变量获取端口，Render会自动设置PORT变量
    let port = std::env::var("PORT")
        .unwrap_or_else(|_| "3000".to_string())
        .parse::<u16>()
        .unwrap_or(3000);
    
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    println!("ALU Explorer server running on http://0.0.0.0:{}", port);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
