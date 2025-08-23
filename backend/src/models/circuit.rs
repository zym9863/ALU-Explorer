use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// 逻辑门类型
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum GateType {
    And,    // 与门
    Or,     // 或门
    Not,    // 非门
    Nand,   // 与非门
    Nor,    // 或非门
    Xor,    // 异或门
    Xnor,   // 同或门
}

/// 逻辑门信息
#[derive(Debug, Serialize, Deserialize)]
pub struct GateInfo {
    pub gate_type: GateType,
    pub name: String,
    pub description: String,
    pub input_count: usize,
    pub symbol: String,
}

/// 逻辑门实例
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Gate {
    pub id: String,
    pub gate_type: GateType,
    pub inputs: Vec<String>,  // 输入信号ID列表
    pub output: String,       // 输出信号ID
    pub position: Position,   // 在电路图中的位置
}

/// 位置坐标
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

/// 信号连接
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Connection {
    pub from: String,  // 源信号ID
    pub to: String,    // 目标信号ID
}

/// 电路配置
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Circuit {
    pub name: String,
    pub gates: Vec<Gate>,
    pub connections: Vec<Connection>,
    pub inputs: Vec<String>,   // 输入信号ID列表
    pub outputs: Vec<String>,  // 输出信号ID列表
}

/// 电路模拟请求
#[derive(Debug, Serialize, Deserialize)]
pub struct CircuitRequest {
    pub circuit: Circuit,
    pub input_values: HashMap<String, bool>,  // 输入信号值
}

/// 信号状态
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SignalState {
    pub signal_id: String,
    pub value: bool,
    pub timestamp: usize,  // 信号变化的时间步
}

/// 模拟步骤
#[derive(Debug, Serialize, Deserialize)]
pub struct SimulationStep {
    pub step_number: usize,
    pub description: String,
    pub signal_states: Vec<SignalState>,
    pub active_gates: Vec<String>,  // 当前步骤中活跃的门ID
}

/// 电路模拟响应
#[derive(Debug, Serialize, Deserialize)]
pub struct CircuitResponse {
    pub output_values: HashMap<String, bool>,
    pub simulation_steps: Vec<SimulationStep>,
    pub total_delay: usize,  // 总传播延迟
}
