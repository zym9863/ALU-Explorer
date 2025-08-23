use axum::{response::Json, http::StatusCode};
use serde::{Deserialize, Serialize};
use crate::services::arithmetic_service;
use crate::models::arithmetic::{ArithmeticRequest, ArithmeticResponse};

/// 处理算术运算请求
/// 
/// 接收用户输入的两个操作数和运算类型，返回分步计算过程
pub async fn calculate(
    Json(request): Json<ArithmeticRequest>,
) -> Result<Json<ArithmeticResponse>, StatusCode> {
    match arithmetic_service::calculate_with_steps(&request).await {
        Ok(response) => Ok(Json(response)),
        Err(_) => Err(StatusCode::BAD_REQUEST),
    }
}
