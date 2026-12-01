use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::State;

#[derive(Clone, Serialize, Deserialize)]
pub struct CalcState {
    pub current: String,
    pub expression: String,
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            current: "0".to_string(),
            expression: String::new(),
        }
    }
}

pub struct Calculator(pub Mutex<CalcState>);

#[tauri::command]
fn clear_calc(state: State<'_, Calculator>) -> Result<String, String> {
    let mut calc = state.0.lock().map_err(|e| e.to_string())?;
    calc.current = "0".to_string();
    calc.expression.clear();
    Ok(serde_json::to_string(&*calc).unwrap_or_default())
}

#[tauri::command]
fn append_digit(digit: char, state: State<'_, Calculator>) -> Result<String, String> {
    let mut calc = state.0.lock().map_err(|e| e.to_string())?;
    
    if calc.current == "0" && digit == '.' {
        calc.current = "0.".to_string();
    } else if calc.current == "0" && (digit.is_ascii_digit() || digit == '.') {
        calc.current = digit.to_string();
    } else if digit == '.' {
        if !calc.current.contains('.') {
            calc.current.push('.');
        }
    } else {
        if !calc.current.starts_with("0.") && calc.current == "0" {
            calc.current = digit.to_string();
        } else {
            calc.current.push(digit);
        }
    }

    Ok(serde_json::to_string(&*calc).unwrap_or_default())
}

#[tauri::command]
fn append_operator(op: String, state: State<'_, Calculator>) -> Result<String, String> {
    let mut calc = state.0.lock().map_err(|e| e.to_string())?;
    
    if !calc.current.ends_with('.') {
        let op_char = match op.as_str() {
            "÷" => '/',
            "×" => '*',
            "−" => '-',
            "+" => '+',
            _ => op.chars().next().unwrap_or('+'),
        };
        
        calc.expression.push(' ');
        calc.expression.push(op_char);
        calc.expression.push_str(&format!("{} ", op));
        calc.current = "0".to_string();
    }

    Ok(serde_json::to_string(&*calc).unwrap_or_default())
}

#[tauri::command]
fn backspace(state: State<'_, Calculator>) -> Result<String, String> {
    let mut calc = state.0.lock().map_err(|e| e.to_string())?;
    
    if calc.current.len() > 1 {
        calc.current.pop();
    } else {
        calc.current = "0".to_string();
    }

    Ok(serde_json::to_string(&*calc).unwrap_or_default())
}

#[tauri::command]
fn calculate(state: State<'_, Calculator>) -> Result<String, String> {
    let calc = state.0.lock().map_err(|e| e.to_string())?;
    
    let expr = calc.current.clone() + " " + &calc.expression;
    
    let result: Result<f64, String> = (|| {
        let mut tokens = Vec::new();
        let mut i = 0;
        let chars: Vec<char> = expr.chars().filter(|c| !c.is_whitespace()).collect();
        
        while i < chars.len() {
            if chars[i].is_ascii_digit() || chars[i] == '.' {
                let mut num_start = i;
                while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                    i += 1;
                }
                tokens.push(chars[num_start..i].iter().collect::<String>());
            } else if ['+', '-', '*', '/'].contains(&chars[i]) {
                let op = match chars[i] {
                    '+' => '+',
                    '-' => '-',
                    '*' => '*',
                    '/' => '/',
                    _ => return Err("Invalid operator".to_string()),
                };
                tokens.push(op.to_string());
                i += 1;
            } else {
                i += 1;
            }
        }

        let mut numbers: Vec<f64> = Vec::new();
        let mut ops: Vec<char> = Vec::new();
        
        for token in tokens {
            if let Ok(num) = token.parse::<f64>() {
                numbers.push(num);
            } else if ["+", "-", "*", "/"].contains(&token.as_str()) {
                let curr_op = token.chars().next().unwrap();
                
                while !ops.is_empty() {
                    let top = ops[ops.len() - 1];
                    if (top == '*' || top == '/') && (curr_op == '+' || curr_op == '-') {
                        continue;
                    } else if (top == '*' || top == '/') && (curr_op == '*' || curr_op == '/') {
                        continue;
                    } else {
                        break;
                    }
                }
                
                if !ops.is_empty() {
                    let op = ops.pop().unwrap();
                    let b = numbers.pop().unwrap();
                    let a = numbers.pop().unwrap();
                    let res = match op {
                        '+' => a + b,
                        '-' => a - b,
                        '*' => a * b,
                        '/' => {
                            if b == 0.0 {
                                return Err("Division by zero".to_string());
                            }
                            a / b
                        }
                        _ => 0.0,
                    };
                    numbers.push(res);
                }
                
                ops.push(curr_op);
            }
        }

        while !ops.is_empty() {
            let op = ops.pop().unwrap();
            let b = numbers.pop().unwrap();
            let a = numbers.pop().unwrap();
            let res = match op {
                '+' => a + b,
                '-' => a - b,
                '*' => a * b,
                '/' => {
                    if b == 0.0 {
                        return Err("Division by zero".to_string());
                    }
                    a / b
                }
                _ => 0.0,
            };
            numbers.push(res);
        }

        Ok(numbers.pop().unwrap_or(0.0))
    })();

    match result {
        Ok(val) => {
            let mut calc = state.0.lock().map_err(|e| e.to_string())?;
            let formatted = if val.fract() == 0.0 {
                format!("{:.0}", val)
            } else {
                format!("{:.6}", val).trim_end_matches('0').trim_end_matches('.').to_string()
            };
            calc.current = formatted.clone();
            Ok(serde_json::to_string(&*calc).unwrap_or_default())
        }
        Err(e) => Ok(format!("{{\"current\":\"Error\",\"expression\":\"{}\"}}", &calc.expression)),
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Calculator(Mutex::new(CalcState::default())))
        .invoke_handler(tauri::generate_handler![
            clear_calc,
            append_digit,
            append_operator,
            backspace,
            calculate
        ])
        .run(tauri::generate_context!())
        .expect("error while running calculator application");
}
