use serde::{Deserialize, Serialize};

/// 数字进制类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum NumberBase {
    Binary,      // 二进制
    Decimal,     // 十进制
    Hexadecimal, // 十六进制
}

/// 算术运算类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OperationType {
    Add,      // 加法
    Subtract, // 减法
    Multiply, // 乘法
    Divide,   // 除法
}

/// 算术运算请求
#[derive(Debug, Serialize, Deserialize)]
pub struct ArithmeticRequest {
    /// 第一个操作数
    pub operand1: String,
    /// 第二个操作数
    pub operand2: String,
    /// 操作数的进制
    pub input_base: NumberBase,
    /// 运算类型
    pub operation: OperationType,
    /// 输出结果的进制
    pub output_base: NumberBase,
}

/// 运算步骤
#[derive(Debug, Serialize, Deserialize)]
pub struct CalculationStep {
    /// 步骤序号
    pub step_number: usize,
    /// 步骤描述
    pub description: String,
    /// 当前状态的可视化表示
    pub visualization: String,
    /// 中间结果
    pub intermediate_result: Option<String>,
}

/// 算术运算响应
#[derive(Debug, Serialize, Deserialize)]
pub struct ArithmeticResponse {
    /// 最终结果
    pub result: String,
    /// 计算步骤列表
    pub steps: Vec<CalculationStep>,
    /// 输入操作数的不同进制表示
    pub operand1_representations: NumberRepresentations,
    pub operand2_representations: NumberRepresentations,
    /// 结果的不同进制表示
    pub result_representations: NumberRepresentations,
}

/// 数字的多进制表示
#[derive(Debug, Serialize, Deserialize)]
pub struct NumberRepresentations {
    pub binary: String,
    pub decimal: String,
    pub hexadecimal: String,
}
