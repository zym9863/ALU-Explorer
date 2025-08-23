use crate::models::arithmetic::*;
use crate::utils::number_converter;
use anyhow::Result;

/// 执行带步骤的算术运算
/// 
/// 根据请求参数执行相应的算术运算，并返回详细的计算步骤
pub async fn calculate_with_steps(request: &ArithmeticRequest) -> Result<ArithmeticResponse> {
    // 将输入转换为十进制数值进行计算
    let num1 = number_converter::parse_number(&request.operand1, &request.input_base)?;
    let num2 = number_converter::parse_number(&request.operand2, &request.input_base)?;
    
    // 根据运算类型执行计算
    let (result, steps) = match request.operation {
        OperationType::Add => perform_addition(num1, num2).await?,
        OperationType::Subtract => perform_subtraction(num1, num2).await?,
        OperationType::Multiply => perform_multiplication(num1, num2).await?,
        OperationType::Divide => perform_division(num1, num2).await?,
    };
    
    // 生成不同进制的表示
    let operand1_representations = number_converter::get_all_representations(num1);
    let operand2_representations = number_converter::get_all_representations(num2);
    let result_representations = number_converter::get_all_representations(result);
    
    // 根据输出进制格式化最终结果
    let formatted_result = number_converter::format_number(result, &request.output_base);
    
    Ok(ArithmeticResponse {
        result: formatted_result,
        steps,
        operand1_representations,
        operand2_representations,
        result_representations,
    })
}

/// 执行加法运算并生成步骤
async fn perform_addition(a: i64, b: i64) -> Result<(i64, Vec<CalculationStep>)> {
    let mut steps = Vec::new();
    let result = a + b;
    
    // 步骤1：显示原始操作数
    steps.push(CalculationStep {
        step_number: 1,
        description: "设置操作数".to_string(),
        visualization: format!("A = {}, B = {}", a, b),
        intermediate_result: None,
    });
    
    // 步骤2：转换为二进制表示
    let a_binary = format!("{:b}", a);
    let b_binary = format!("{:b}", b);
    steps.push(CalculationStep {
        step_number: 2,
        description: "转换为二进制".to_string(),
        visualization: format!("A = {}₂, B = {}₂", a_binary, b_binary),
        intermediate_result: None,
    });
    
    // 步骤3：执行二进制加法
    steps.push(CalculationStep {
        step_number: 3,
        description: "执行二进制加法".to_string(),
        visualization: generate_binary_addition_visualization(a, b),
        intermediate_result: Some(format!("{}", result)),
    });
    
    // 步骤4：显示最终结果
    let result_binary = format!("{:b}", result);
    steps.push(CalculationStep {
        step_number: 4,
        description: "计算完成".to_string(),
        visualization: format!("结果 = {}₂ = {}", result_binary, result),
        intermediate_result: Some(format!("{}", result)),
    });
    
    Ok((result, steps))
}

/// 执行减法运算并生成步骤
async fn perform_subtraction(a: i64, b: i64) -> Result<(i64, Vec<CalculationStep>)> {
    let mut steps = Vec::new();
    let result = a - b;
    
    steps.push(CalculationStep {
        step_number: 1,
        description: "设置操作数".to_string(),
        visualization: format!("A = {}, B = {}", a, b),
        intermediate_result: None,
    });
    
    // 如果是负数，使用补码表示
    if b > a {
        steps.push(CalculationStep {
            step_number: 2,
            description: "使用补码进行减法".to_string(),
            visualization: generate_subtraction_visualization(a, b),
            intermediate_result: Some(format!("{}", result)),
        });
    } else {
        steps.push(CalculationStep {
            step_number: 2,
            description: "执行减法".to_string(),
            visualization: format!("{} - {} = {}", a, b, result),
            intermediate_result: Some(format!("{}", result)),
        });
    }
    
    Ok((result, steps))
}

/// 执行乘法运算并生成步骤
async fn perform_multiplication(a: i64, b: i64) -> Result<(i64, Vec<CalculationStep>)> {
    let mut steps = Vec::new();
    let result = a * b;
    
    steps.push(CalculationStep {
        step_number: 1,
        description: "设置操作数".to_string(),
        visualization: format!("A = {}, B = {}", a, b),
        intermediate_result: None,
    });
    
    // 生成乘法步骤（简化版）
    steps.push(CalculationStep {
        step_number: 2,
        description: "执行乘法".to_string(),
        visualization: generate_multiplication_visualization(a, b),
        intermediate_result: Some(format!("{}", result)),
    });
    
    Ok((result, steps))
}

/// 执行除法运算并生成步骤
async fn perform_division(a: i64, b: i64) -> Result<(i64, Vec<CalculationStep>)> {
    if b == 0 {
        return Err(anyhow::anyhow!("除数不能为零"));
    }
    
    let mut steps = Vec::new();
    let result = a / b;
    let remainder = a % b;
    
    steps.push(CalculationStep {
        step_number: 1,
        description: "设置操作数".to_string(),
        visualization: format!("A = {}, B = {}", a, b),
        intermediate_result: None,
    });
    
    steps.push(CalculationStep {
        step_number: 2,
        description: "执行除法".to_string(),
        visualization: format!("{} ÷ {} = {} 余 {}", a, b, result, remainder),
        intermediate_result: Some(format!("{}", result)),
    });
    
    Ok((result, steps))
}

/// 生成二进制加法的可视化表示
fn generate_binary_addition_visualization(a: i64, b: i64) -> String {
    let a_binary = format!("{:08b}", a);
    let b_binary = format!("{:08b}", b);
    let result_binary = format!("{:08b}", a + b);
    
    format!(
        "  {}\n+ {}\n-------\n  {}",
        a_binary, b_binary, result_binary
    )
}

/// 生成减法的可视化表示
fn generate_subtraction_visualization(a: i64, b: i64) -> String {
    format!("{} - {} = {}", a, b, a - b)
}

/// 生成乘法的可视化表示
fn generate_multiplication_visualization(a: i64, b: i64) -> String {
    format!("{} × {} = {}", a, b, a * b)
}
