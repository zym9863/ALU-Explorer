/**
 * 逻辑门类型
 */
export type GateType = 'And' | 'Or' | 'Not' | 'Nand' | 'Nor' | 'Xor' | 'Xnor'

/**
 * 逻辑门信息
 */
export interface GateInfo {
  gate_type: GateType
  name: string
  description: string
  input_count: number
  symbol: string
}

/**
 * 位置坐标
 */
export interface Position {
  x: number
  y: number
}

/**
 * 逻辑门实例
 */
export interface Gate {
  id: string
  gate_type: GateType
  inputs: string[]  // 输入信号ID列表
  output: string    // 输出信号ID
  position: Position // 在电路图中的位置
}

/**
 * 信号连接
 */
export interface Connection {
  from: string  // 源信号ID
  to: string    // 目标信号ID
}

/**
 * 电路配置
 */
export interface Circuit {
  name: string
  gates: Gate[]
  connections: Connection[]
  inputs: string[]   // 输入信号ID列表
  outputs: string[]  // 输出信号ID列表
}

/**
 * 电路模拟请求
 */
export interface CircuitRequest {
  circuit: Circuit
  input_values: Record<string, boolean>  // 输入信号值
}

/**
 * 信号状态
 */
export interface SignalState {
  signal_id: string
  value: boolean
  timestamp: number  // 信号变化的时间步
}

/**
 * 模拟步骤
 */
export interface SimulationStep {
  step_number: number
  description: string
  signal_states: SignalState[]
  active_gates: string[]  // 当前步骤中活跃的门ID
}

/**
 * 电路模拟响应
 */
export interface CircuitResponse {
  output_values: Record<string, boolean>
  simulation_steps: SimulationStep[]
  total_delay: number  // 总传播延迟
}
