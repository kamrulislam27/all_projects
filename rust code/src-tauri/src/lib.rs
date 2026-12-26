// Rust Calculator backend: stateful Tauri commands for the UI keypad.
use serde::Serialize;
use std::sync::Mutex;
use tauri::State;

#[derive(Clone, Serialize)]
pub struct CalcView {
    pub display: String,
    pub expression: String,
}

struct CalcState {
    display: String,
    tokens: Vec<String>,
    expression: String,
    entering: bool,
    error: bool,
    last_operator: Option<String>,
    last_operand: Option<String>,
}

impl Default for CalcState {
    fn default() -> Self {
        Self {
            display: "0".to_string(),
            tokens: Vec::new(),
            expression: String::new(),
            entering: false,
            error: false,
            last_operator: None,
            last_operand: None,
        }
    }
}

impl CalcState {
    fn is_operator(token: &str) -> bool {
        matches!(token, "+" | "-" | "*" | "/")
    }

    fn operator_symbol(token: &str) -> &str {
        match token {
            "*" => "×",
            "/" => "÷",
            "-" => "−",
            other => other,
        }
    }

    fn normalize_operator(op: &str) -> Option<&'static str> {
        match op {
            "+" => Some("+"),
            "-" | "−" => Some("-"),
            "*" | "×" => Some("*"),
            "/" | "÷" => Some("/"),
            _ => None,
        }
    }

    fn tokens_text(tokens: &[String]) -> String {
        tokens
            .iter()
            .map(|t| {
                if Self::is_operator(t) {
                    Self::operator_symbol(t).to_string()
                } else {
                    t.clone()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn expression_text(&self) -> String {
        Self::tokens_text(&self.tokens)
    }

    fn view(&self) -> CalcView {
        CalcView {
            display: self.display.clone(),
            expression: if self.expression.is_empty() {
                self.expression_text()
            } else {
                self.expression.clone()
            },
        }
    }

    fn reset(&mut self) {
        *self = Self::default();
    }

    fn current_value(&self) -> Option<f64> {
        let raw = self.display.trim_end_matches('.').to_string();
        raw.parse::<f64>().ok().filter(|v| v.is_finite())
    }

    fn enter_error(&mut self, history: Option<String>) {
        self.display = "Error".to_string();
        self.tokens.clear();
        self.entering = false;
        self.error = true;
        self.last_operator = None;
        self.last_operand = None;
        self.expression = history.unwrap_or_default();
    }
}

fn format_number(value: f64) -> String {
    if value == 0.0 {
        return "0".to_string();
    }
    if value.fract() == 0.0 && value.abs() < 1e15 {
        return format!("{:.0}", value);
    }
    let formatted = format!("{:.10}", value);
    let trimmed = formatted
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string();
    if trimmed.is_empty() || trimmed == "-0" {
        "0".to_string()
    } else {
        trimmed
    }
}

fn precedence(op: char) -> u8 {
    match op {
        '+' | '-' => 1,
        '*' | '/' => 2,
        _ => 0,
    }
}

fn apply_operator(values: &mut Vec<f64>, op: char) -> Result<(), String> {
    let b = values.pop().ok_or_else(|| "Missing operand".to_string())?;
    let a = values.pop().ok_or_else(|| "Missing operand".to_string())?;
    let result = match op {
        '+' => a + b,
        '-' => a - b,
        '*' => a * b,
        '/' => {
            if b == 0.0 {
                return Err("Division by zero".to_string());
            }
            a / b
        }
        _ => return Err("Invalid operator".to_string()),
    };
    if !result.is_finite() {
        return Err("Result is not finite".to_string());
    }
    values.push(result);
    Ok(())
}

fn evaluate(tokens: &[String]) -> Result<f64, String> {
    if tokens.is_empty() || tokens.len() % 2 == 0 {
        return Err("Incomplete expression".to_string());
    }

    let mut values: Vec<f64> = Vec::new();
    let mut ops: Vec<char> = Vec::new();

    for (index, token) in tokens.iter().enumerate() {
        if index % 2 == 0 {
            let value = token
                .parse::<f64>()
                .map_err(|_| "Invalid number".to_string())?;
            if !value.is_finite() {
                return Err("Invalid number".to_string());
            }
            values.push(value);
        } else {
            let op = match token.as_str() {
                "+" => '+',
                "-" => '-',
                "*" => '*',
                "/" => '/',
                _ => return Err("Invalid operator".to_string()),
            };
            while let Some(&top) = ops.last() {
                if precedence(top) >= precedence(op) {
                    apply_operator(&mut values, ops.pop().unwrap())?;
                } else {
                    break;
                }
            }
            ops.push(op);
        }
    }

    while let Some(op) = ops.pop() {
        apply_operator(&mut values, op)?;
    }

    values.pop().ok_or_else(|| "Empty expression".to_string())
}

fn push_operand(tokens: &mut Vec<String>, display: &str) {
    let value = display.trim_end_matches('.').to_string();
    tokens.push(if value.is_empty() || value == "-" {
        "0".to_string()
    } else {
        value
    });
}

pub struct Calculator(Mutex<CalcState>);

type CalcResult = Result<CalcView, String>;

fn lock_state<'a>(
    state: &'a State<'_, Calculator>,
) -> Result<std::sync::MutexGuard<'a, CalcState>, String> {
    state.0.lock().map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_calc(state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    calc.reset();
    Ok(calc.view())
}

#[tauri::command]
fn append_digit(digit: String, state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
    }
    let ch = digit.chars().next().unwrap_or('0');
    if !ch.is_ascii_digit() {
        return Ok(calc.view());
    }
    if !calc.entering {
        calc.display = ch.to_string();
        calc.expression.clear();
        calc.last_operator = None;
        calc.last_operand = None;
        calc.entering = true;
    } else if calc.display == "0" {
        calc.display = ch.to_string();
    } else if calc.display == "-0" {
        calc.display = format!("-{}", ch);
    } else {
        calc.display.push(ch);
    }
    Ok(calc.view())
}

#[tauri::command]
fn append_dot(state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
    }
    if !calc.entering {
        calc.display = "0.".to_string();
        calc.expression.clear();
        calc.last_operator = None;
        calc.last_operand = None;
        calc.entering = true;
    } else if !calc.display.contains('.') {
        calc.display.push('.');
    }
    Ok(calc.view())
}

#[tauri::command]
fn toggle_sign(state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
    }
    calc.entering = true;
    if let Some(stripped) = calc.display.strip_prefix('-') {
        calc.display = stripped.to_string();
    } else if calc.display != "0" && calc.display != "0." {
        calc.display = format!("-{}", calc.display);
    }
    Ok(calc.view())
}

#[tauri::command]
fn percent(state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
    }
    let Some(value) = calc.current_value() else {
        calc.display = "0".to_string();
        calc.entering = true;
        return Ok(calc.view());
    };

    let converted = match calc.tokens.last().map(String::as_str) {
        Some("+" | "-") => {
            let base_tokens = &calc.tokens[..calc.tokens.len() - 1];
            let base = if base_tokens.is_empty() {
                0.0
            } else {
                evaluate(base_tokens).unwrap_or(0.0)
            };
            base * value / 100.0
        }
        _ => value / 100.0,
    };

    calc.display = format_number(converted);
    calc.entering = true;
    calc.expression.clear();
    calc.last_operator = None;
    calc.last_operand = None;
    Ok(calc.view())
}

#[tauri::command]
fn backspace(state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
        return Ok(calc.view());
    }
    if calc.entering {
        calc.display.pop();
        if calc.display.is_empty() || calc.display == "-" {
            calc.display = "0".to_string();
            calc.entering = false;
        }
    }
    Ok(calc.view())
}

#[tauri::command]
fn append_operator(op: String, state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
    }
    let Some(op) = CalcState::normalize_operator(&op) else {
        return Ok(calc.view());
    };

    if calc.entering {
        let shown = calc.display.clone();
        push_operand(&mut calc.tokens, &shown);
        calc.entering = false;

        if calc.tokens.len() >= 3 {
            match evaluate(&calc.tokens) {
                Ok(value) => calc.display = format_number(value),
                Err(_) => {
                    let history = format!("{} =", CalcState::tokens_text(&calc.tokens));
                    calc.enter_error(Some(history));
                    return Ok(calc.view());
                }
            }
        }
        calc.tokens.push(op.to_string());
    } else if calc.tokens.last().map(|t| CalcState::is_operator(t)).unwrap_or(false) {
        let len = calc.tokens.len();
        calc.tokens[len - 1] = op.to_string();
        if len > 1 {
            if let Ok(value) = evaluate(&calc.tokens[..len - 1]) {
                calc.display = format_number(value);
            }
        }
    } else {
        let shown = calc.display.clone();
        calc.tokens.push(shown);
        calc.tokens.push(op.to_string());
        calc.entering = false;
        calc.expression.clear();
        calc.last_operator = None;
        calc.last_operand = None;
    }
    Ok(calc.view())
}

#[tauri::command]
fn calculate(state: State<'_, Calculator>) -> CalcResult {
    let mut calc = lock_state(&state)?;
    if calc.error {
        calc.reset();
        return Ok(calc.view());
    }

    if calc.entering {
        let shown = calc.display.clone();
        push_operand(&mut calc.tokens, &shown);
        calc.entering = false;
    } else if calc.tokens.last().map(|t| CalcState::is_operator(t)).unwrap_or(false) {
        let shown = calc.display.clone();
        calc.tokens.push(shown);
    } else if calc.tokens.is_empty() {
        if let (Some(op), Some(operand)) = (calc.last_operator.clone(), calc.last_operand.clone()) {
            let shown = calc.display.clone();
            calc.tokens = vec![shown, op, operand];
        } else {
            return Ok(calc.view());
        }
    }

    if calc.tokens.is_empty() {
        return Ok(calc.view());
    }

    let history = format!("{} =", CalcState::tokens_text(&calc.tokens));
    if calc.tokens.len() >= 3 {
        calc.last_operator = Some(calc.tokens[calc.tokens.len() - 2].clone());
        calc.last_operand = Some(calc.tokens[calc.tokens.len() - 1].clone());
    }

    match evaluate(&calc.tokens) {
        Ok(value) => {
            calc.display = format_number(value);
            calc.expression = history;
            calc.tokens.clear();
            calc.entering = false;
            calc.error = false;
        }
        Err(_) => {
            calc.enter_error(Some(history));
        }
    }

    Ok(calc.view())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .manage(Calculator(Mutex::new(CalcState::default())))
        .setup(|app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            clear_calc,
            append_digit,
            append_dot,
            toggle_sign,
            percent,
            backspace,
            append_operator,
            calculate
        ])
        .run(tauri::generate_context!())
        .expect("error while building tauri application");
}
