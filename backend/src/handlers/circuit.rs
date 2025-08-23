use axum::{response::Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use crate::services::circuit_service;
use crate::models::circuit::{CircuitRequest, CircuitResponse, GateInfo};

/// 处理电路模拟请求
/// 
/// 接收电路配置和输入信号，返回信号传播过程
pub async fn simulate(
    Json(request): Json<CircuitRequest>,
) -> Result<Json<CircuitResponse>, StatusCode> {
    match circuit_service::simulate_circuit(&request).await {
        Ok(response) => Ok(Json(response)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}

/// 获取可用的逻辑门信息
/// 
/// 返回系统支持的所有逻辑门类型和描述
pub async fn get_available_gates() -> Json<Vec<GateInfo>> {
    Json(circuit_service::get_available_gates())
}
