use crate::models::arithmetic::{NumberBase, NumberRepresentations};
use anyhow::{Result, anyhow};

/// 解析不同进制的数字字符串为十进制整数
/// 
/// 支持二进制、十进制和十六进制的输入解析
pub fn parse_number(input: &str, base: &NumberBase) -> Result<i64> {
    let cleaned_input = input.trim().to_lowercase();
    
    match base {
        NumberBase::Binary => {
            // 移除可能的 "0b" 前缀
            let binary_str = cleaned_input.strip_prefix("0b").unwrap_or(&cleaned_input);
            i64::from_str_radix(binary_str, 2)
                .map_err(|_| anyhow!("无效的二进制数字: {}", input))
        }
        NumberBase::Decimal => {
            cleaned_input.parse::<i64>()
                .map_err(|_| anyhow!("无效的十进制数字: {}", input))
        }
        NumberBase::Hexadecimal => {
            // 移除可能的 "0x" 前缀
            let hex_str = cleaned_input.strip_prefix("0x").unwrap_or(&cleaned_input);
            i64::from_str_radix(hex_str, 16)
                .map_err(|_| anyhow!("无效的十六进制数字: {}", input))
        }
    }
}

/// 将十进制数字格式化为指定进制的字符串
/// 
/// 根据指定的进制类型格式化数字输出
pub fn format_number(number: i64, base: &NumberBase) -> String {
    match base {
        NumberBase::Binary => {
            if number >= 0 {
                format!("0b{:b}", number)
            } else {
                format!("-0b{:b}", -number)
            }
        }
        NumberBase::Decimal => number.to_string(),
        NumberBase::Hexadecimal => {
            if number >= 0 {
                format!("0x{:X}", number)
            } else {
                format!("-0x{:X}", -number)
            }
        }
    }
}

/// 获取数字在所有进制下的表示
/// 
/// 返回二进制、十进制和十六进制的完整表示
pub fn get_all_representations(number: i64) -> NumberRepresentations {
    NumberRepresentations {
        binary: format_number(number, &NumberBase::Binary),
        decimal: format_number(number, &NumberBase::Decimal),
        hexadecimal: format_number(number, &NumberBase::Hexadecimal),
    }
}

/// 将数字转换为固定位数的二进制字符串
/// 
/// 用于电路模拟中的位级操作显示
pub fn to_fixed_binary(number: i64, bits: usize) -> String {
    if number >= 0 {
        format!("{:0width$b}", number, width = bits)
    } else {
        // 对于负数，使用二进制补码表示
        let mask = (1i64 << bits) - 1;
        let two_complement = (number & mask) as u64;
        format!("{:0width$b}", two_complement, width = bits)
    }
}

/// 解析二进制字符串为位数组
/// 
/// 将二进制字符串转换为布尔值数组，用于电路模拟
pub fn binary_to_bits(binary_str: &str) -> Result<Vec<bool>> {
    let cleaned = binary_str.trim().strip_prefix("0b").unwrap_or(binary_str);
    
    cleaned.chars()
        .map(|c| match c {
            '0' => Ok(false),
            '1' => Ok(true),
            _ => Err(anyhow!("无效的二进制字符: {}", c)),
        })
        .collect()
}

/// 将位数组转换为二进制字符串
/// 
/// 将布尔值数组转换为二进制字符串表示
pub fn bits_to_binary(bits: &[bool]) -> String {
    let binary_str: String = bits.iter()
        .map(|&bit| if bit { '1' } else { '0' })
        .collect();
    
    format!("0b{}", binary_str)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_binary() {
        assert_eq!(parse_number("1010", &NumberBase::Binary).unwrap(), 10);
        assert_eq!(parse_number("0b1010", &NumberBase::Binary).unwrap(), 10);
    }

    #[test]
    fn test_parse_decimal() {
        assert_eq!(parse_number("42", &NumberBase::Decimal).unwrap(), 42);
        assert_eq!(parse_number("-42", &NumberBase::Decimal).unwrap(), -42);
    }

    #[test]
    fn test_parse_hexadecimal() {
        assert_eq!(parse_number("FF", &NumberBase::Hexadecimal).unwrap(), 255);
        assert_eq!(parse_number("0xFF", &NumberBase::Hexadecimal).unwrap(), 255);
    }

    #[test]
    fn test_format_number() {
        assert_eq!(format_number(10, &NumberBase::Binary), "0b1010");
        assert_eq!(format_number(10, &NumberBase::Decimal), "10");
        assert_eq!(format_number(255, &NumberBase::Hexadecimal), "0xFF");
    }
}
