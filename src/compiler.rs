use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::bytecode::{Chunk, Op, Value};
use std::collections::HashMap;
use std::fmt;

#[derive(Debug)]
pub struct CompileError(pub String);
impl fmt::Display for CompileError { fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.0) } }
impl std::error::Error for CompileError {}

pub fn compile(statements: &[Stmt]) -> Result<Chunk, CompileError> {
    let mut c = Compiler { chunk: Chunk { constants: vec![], code: vec![], local_count: 0 }, locals: HashMap::new() };
    for stmt in statements { c.statement(stmt)?; }
    c.chunk.code.push(Op::Halt);
    Ok(c.chunk)
}
struct Compiler { chunk: Chunk, locals: HashMap<String, usize> }
impl Compiler {
    fn constant(&mut self, v: Value) -> usize { self.chunk.constants.push(v); self.chunk.constants.len() - 1 }
    fn statement(&mut self, stmt: &Stmt) -> Result<(), CompileError> {
        match stmt {
            Stmt::Let { name, value } => {
                if self.locals.contains_key(name) { return Err(CompileError(format!("Variable '{name}' is already declared"))); }
                self.expr(value)?;
                let slot = self.chunk.local_count; self.chunk.local_count += 1;
                self.locals.insert(name.clone(), slot); self.chunk.code.push(Op::StoreLocal(slot));
            }
            Stmt::Print(expr) => { self.expr(expr)?; self.chunk.code.push(Op::Print); }
        }
        Ok(())
    }
    fn expr(&mut self, expr: &Expr) -> Result<(), CompileError> {
        match expr {
            Expr::Int(n) => { let i = self.constant(Value::Int(*n)); self.chunk.code.push(Op::Const(i)); }
            Expr::Bool(b) => { let i = self.constant(Value::Bool(*b)); self.chunk.code.push(Op::Const(i)); }
            Expr::Variable(name) => {
                let slot = *self.locals.get(name).ok_or_else(|| CompileError(format!("Undefined variable '{name}'")))?;
                self.chunk.code.push(Op::LoadLocal(slot));
            }
            Expr::Unary { op, expr } => { self.expr(expr)?; self.chunk.code.push(match op { UnaryOp::Neg => Op::Neg, UnaryOp::Not => Op::Not }); }
            Expr::Binary { left, op, right } => {
                self.expr(left)?; self.expr(right)?;
                self.chunk.code.push(match op {
                    BinaryOp::Add => Op::Add, BinaryOp::Sub => Op::Sub, BinaryOp::Mul => Op::Mul, BinaryOp::Div => Op::Div,
                    BinaryOp::Eq => Op::Eq, BinaryOp::Ne => Op::Ne, BinaryOp::Lt => Op::Lt, BinaryOp::Le => Op::Le,
                    BinaryOp::Gt => Op::Gt, BinaryOp::Ge => Op::Ge,
                });
            }
        }
        Ok(())
    }
}
