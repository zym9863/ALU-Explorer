/**
 * 数字进制类型
 */
export type NumberBase = 'Binary' | 'Decimal' | 'Hexadecimal'

/**
 * 算术运算类型
 */
export type OperationType = 'Add' | 'Subtract' | 'Multiply' | 'Divide'

/**
 * 算术运算请求
 */
export interface ArithmeticRequest {
  /** 第一个操作数 */
  operand1: string
  /** 第二个操作数 */
  operand2: string
  /** 操作数的进制 */
  input_base: NumberBase
  /** 运算类型 */
  operation: OperationType
  /** 输出结果的进制 */
  output_base: NumberBase
}

/**
 * 运算步骤
 */
export interface CalculationStep {
  /** 步骤序号 */
  step_number: number
  /** 步骤描述 */
  description: string
  /** 当前状态的可视化表示 */
  visualization: string
  /** 中间结果 */
  intermediate_result?: string
}

/**
 * 数字的多进制表示
 */
export interface NumberRepresentations {
  binary: string
  decimal: string
  hexadecimal: string
}

/**
 * 算术运算响应
 */
export interface ArithmeticResponse {
  /** 最终结果 */
  result: string
  /** 计算步骤列表 */
  steps: CalculationStep[]
  /** 输入操作数的不同进制表示 */
  operand1_representations: NumberRepresentations
  operand2_representations: NumberRepresentations
  /** 结果的不同进制表示 */
  result_representations: NumberRepresentations
}
