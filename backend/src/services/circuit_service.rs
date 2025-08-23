use crate::models::circuit::*;
use anyhow::Result;
use std::collections::HashMap;

/// 模拟电路运行
/// 
/// 根据电路配置和输入信号，模拟信号在电路中的传播过程
pub async fn simulate_circuit(request: &CircuitRequest) -> Result<CircuitResponse> {
    let mut signal_values: HashMap<String, bool> = request.input_values.clone();
    let mut simulation_steps = Vec::new();
    let mut step_number = 0;
    
    // 初始化输入信号状态
    let initial_signals: Vec<SignalState> = signal_values
        .iter()
        .map(|(id, &value)| SignalState {
            signal_id: id.clone(),
            value,
            timestamp: 0,
        })
        .collect();
    
    simulation_steps.push(SimulationStep {
        step_number: 0,
        description: "初始化输入信号".to_string(),
        signal_states: initial_signals,
        active_gates: Vec::new(),
    });
    
    // 模拟信号传播
    let mut changed = true;
    while changed {
        changed = false;
        step_number += 1;
        let mut step_signals = Vec::new();
        let mut active_gates = Vec::new();
        
        for gate in &request.circuit.gates {
            // 检查门的所有输入是否都有值
            let input_values: Option<Vec<bool>> = gate.inputs
                .iter()
                .map(|input_id| signal_values.get(input_id).copied())
                .collect();
            
            if let Some(inputs) = input_values {
                // 计算门的输出
                let output_value = calculate_gate_output(&gate.gate_type, &inputs);
                
                // 检查输出是否发生变化
                if signal_values.get(&gate.output) != Some(&output_value) {
                    signal_values.insert(gate.output.clone(), output_value);
                    changed = true;
                    active_gates.push(gate.id.clone());
                    
                    step_signals.push(SignalState {
                        signal_id: gate.output.clone(),
                        value: output_value,
                        timestamp: step_number,
                    });
                }
            }
        }
        
        if changed {
            simulation_steps.push(SimulationStep {
                step_number,
                description: format!("信号传播 - 步骤 {}", step_number),
                signal_states: step_signals,
                active_gates,
            });
        }
    }
    
    // 收集输出信号值
    let output_values: HashMap<String, bool> = request.circuit.outputs
        .iter()
        .filter_map(|output_id| {
            signal_values.get(output_id).map(|&value| (output_id.clone(), value))
        })
        .collect();
    
    Ok(CircuitResponse {
        output_values,
        simulation_steps,
        total_delay: step_number,
    })
}

/// 计算逻辑门的输出
/// 
/// 根据门类型和输入值计算输出结果
fn calculate_gate_output(gate_type: &GateType, inputs: &[bool]) -> bool {
    match gate_type {
        GateType::And => inputs.iter().all(|&x| x),
        GateType::Or => inputs.iter().any(|&x| x),
        GateType::Not => !inputs[0],
        GateType::Nand => !inputs.iter().all(|&x| x),
        GateType::Nor => !inputs.iter().any(|&x| x),
        GateType::Xor => inputs.iter().fold(false, |acc, &x| acc ^ x),
        GateType::Xnor => !inputs.iter().fold(false, |acc, &x| acc ^ x),
    }
}

/// 获取可用的逻辑门信息
/// 
/// 返回系统支持的所有逻辑门类型和描述
pub fn get_available_gates() -> Vec<GateInfo> {
    vec![
        GateInfo {
            gate_type: GateType::And,
            name: "与门".to_string(),
            description: "当所有输入都为1时输出1，否则输出0".to_string(),
            input_count: 2,
            symbol: "∧".to_string(),
        },
        GateInfo {
            gate_type: GateType::Or,
            name: "或门".to_string(),
            description: "当至少一个输入为1时输出1，否则输出0".to_string(),
            input_count: 2,
            symbol: "∨".to_string(),
        },
        GateInfo {
            gate_type: GateType::Not,
            name: "非门".to_string(),
            description: "输出与输入相反的值".to_string(),
            input_count: 1,
            symbol: "¬".to_string(),
        },
        GateInfo {
            gate_type: GateType::Nand,
            name: "与非门".to_string(),
            description: "与门的输出取反".to_string(),
            input_count: 2,
            symbol: "⊼".to_string(),
        },
        GateInfo {
            gate_type: GateType::Nor,
            name: "或非门".to_string(),
            description: "或门的输出取反".to_string(),
            input_count: 2,
            symbol: "⊽".to_string(),
        },
        GateInfo {
            gate_type: GateType::Xor,
            name: "异或门".to_string(),
            description: "当输入不同时输出1，相同时输出0".to_string(),
            input_count: 2,
            symbol: "⊕".to_string(),
        },
        GateInfo {
            gate_type: GateType::Xnor,
            name: "同或门".to_string(),
            description: "当输入相同时输出1，不同时输出0".to_string(),
            input_count: 2,
            symbol: "⊙".to_string(),
        },
    ]
}
