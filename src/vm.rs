use crate::bytecode::{Chunk, Op, Value};
use std::fmt;

#[derive(Debug)]
pub struct RuntimeError(pub String);
impl fmt::Display for RuntimeError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) } }
impl std::error::Error for RuntimeError {}

pub fn run(chunk: &Chunk) -> Result<Vec<Value>, RuntimeError> {
    let mut stack: Vec<Value> = Vec::new();
    let mut locals: Vec<Option<Value>> = vec![None; chunk.local_count];
    let mut output = Vec::new();
    let mut ip = 0usize;
    while ip < chunk.code.len() {
        let op = chunk.code[ip].clone(); ip += 1;
        match op {
            Op::Const(i) => stack.push(chunk.constants.get(i).cloned().ok_or_else(|| RuntimeError("Invalid constant index".into()))?),
            Op::LoadLocal(i) => stack.push(locals.get(i).and_then(Clone::clone).ok_or_else(|| RuntimeError(format!("Uninitialized local slot {i}")))?),
            Op::StoreLocal(i) => { let v = pop(&mut stack)?; *locals.get_mut(i).ok_or_else(|| RuntimeError("Invalid local slot".into()))? = Some(v); }
            Op::Add => int_bin(&mut stack, |a,b| a.checked_add(b), "addition overflow")?,
            Op::Sub => int_bin(&mut stack, |a,b| a.checked_sub(b), "subtraction overflow")?,
            Op::Mul => int_bin(&mut stack, |a,b| a.checked_mul(b), "multiplication overflow")?,
            Op::Div => {
                let b = as_int(pop(&mut stack)?)?; let a = as_int(pop(&mut stack)?)?;
                if b == 0 { return Err(RuntimeError("Division by zero".into())); }
                stack.push(Value::Int(a.checked_div(b).ok_or_else(|| RuntimeError("Division overflow".into()))?));
            }
            Op::Neg => { let n = as_int(pop(&mut stack)?)?; stack.push(Value::Int(n.checked_neg().ok_or_else(|| RuntimeError("Negation overflow".into()))?)); }
            Op::Not => { let b = as_bool(pop(&mut stack)?)?; stack.push(Value::Bool(!b)); }
            Op::Eq | Op::Ne => { let b = pop(&mut stack)?; let a = pop(&mut stack)?; let eq = a == b; stack.push(Value::Bool(if matches!(op, Op::Eq) { eq } else { !eq })); }
            Op::Lt | Op::Le | Op::Gt | Op::Ge => {
                let b = as_int(pop(&mut stack)?)?; let a = as_int(pop(&mut stack)?)?;
                let result = match op { Op::Lt => a < b, Op::Le => a <= b, Op::Gt => a > b, _ => a >= b };
                stack.push(Value::Bool(result));
            }
            Op::Print => { let v = pop(&mut stack)?; output.push(v); }
            Op::Halt => break,
        }
    }
    Ok(output)
}
fn pop(s: &mut Vec<Value>) -> Result<Value, RuntimeError> { s.pop().ok_or_else(|| RuntimeError("Stack underflow".into())) }
fn as_int(v: Value) -> Result<i64, RuntimeError> { if let Value::Int(n) = v { Ok(n) } else { Err(RuntimeError("Expected integer".into())) } }
fn as_bool(v: Value) -> Result<bool, RuntimeError> { if let Value::Bool(b) = v { Ok(b) } else { Err(RuntimeError("Expected boolean".into())) } }
fn int_bin(s: &mut Vec<Value>, f: impl FnOnce(i64, i64) -> Option<i64>, msg: &str) -> Result<(), RuntimeError> {
    let b = as_int(pop(s)?)?; let a = as_int(pop(s)?)?;
    s.push(Value::Int(f(a,b).ok_or_else(|| RuntimeError(msg.into()))?)); Ok(())
}
