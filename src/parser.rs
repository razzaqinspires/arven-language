use crate::ast::{BinaryOp, Expr, Stmt, UnaryOp};
use crate::lexer::{Token, TokenKind};
use std::fmt;

#[derive(Debug, Clone)]
pub struct ParseError { pub message: String, pub line: usize, pub column: usize }
impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{} at {}:{}", self.message, self.line, self.column) }
}
impl std::error::Error for ParseError {}

pub struct Parser { tokens: Vec<Token>, current: usize }
impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self { Self { tokens, current: 0 } }
    fn current(&self) -> &Token { &self.tokens[self.current] }
    fn advance(&mut self) -> Token { let t = self.tokens[self.current].clone(); if !matches!(t.kind, TokenKind::Eof) { self.current += 1; } t }
    fn error<T>(&self, msg: &str) -> Result<T, ParseError> { let t = self.current(); Err(ParseError { message: msg.into(), line: t.line, column: t.column }) }
    fn eat(&mut self, expected: &TokenKind) -> bool { if std::mem::discriminant(&self.current().kind) == std::mem::discriminant(expected) { self.advance(); true } else { false } }
    fn semicolon(&mut self) -> Result<(), ParseError> { if self.eat(&TokenKind::Semicolon) { Ok(()) } else { self.error("Expected ';' after statement") } }
    pub fn parse(&mut self) -> Result<Vec<Stmt>, ParseError> {
        let mut statements = Vec::new();
        while !matches!(self.current().kind, TokenKind::Eof) { statements.push(self.statement()?); }
        Ok(statements)
    }
    fn statement(&mut self) -> Result<Stmt, ParseError> {
        if self.eat(&TokenKind::Let) {
            let name = match self.advance().kind { TokenKind::Ident(n) => n, _ => return self.error("Expected variable name after 'let'") };
            if !self.eat(&TokenKind::Assign) { return self.error("Expected '=' in variable declaration"); }
            let value = self.expression(0)?; self.semicolon()?;
            return Ok(Stmt::Let { name, value });
        }
        if self.eat(&TokenKind::Print) {
            let expr = self.expression(0)?; self.semicolon()?; return Ok(Stmt::Print(expr));
        }
        self.error("Expected statement: 'let' or 'print'")
    }
    fn binding_power(kind: &TokenKind) -> Option<(u8, BinaryOp)> {
        Some(match kind {
            TokenKind::EqEq => (1, BinaryOp::Eq), TokenKind::BangEq => (1, BinaryOp::Ne),
            TokenKind::Lt => (1, BinaryOp::Lt), TokenKind::Le => (1, BinaryOp::Le),
            TokenKind::Gt => (1, BinaryOp::Gt), TokenKind::Ge => (1, BinaryOp::Ge),
            TokenKind::Plus => (2, BinaryOp::Add), TokenKind::Minus => (2, BinaryOp::Sub),
            TokenKind::Star => (3, BinaryOp::Mul), TokenKind::Slash => (3, BinaryOp::Div),
            _ => return None,
        })
    }
    fn expression(&mut self, min_bp: u8) -> Result<Expr, ParseError> {
        let token = self.advance();
        let mut lhs = match token.kind {
            TokenKind::Int(n) => Expr::Int(n), TokenKind::True => Expr::Bool(true), TokenKind::False => Expr::Bool(false),
            TokenKind::Ident(name) => Expr::Variable(name),
            TokenKind::Minus => Expr::Unary { op: UnaryOp::Neg, expr: Box::new(self.expression(4)?) },
            TokenKind::Bang => Expr::Unary { op: UnaryOp::Not, expr: Box::new(self.expression(4)?) },
            TokenKind::LParen => { let e = self.expression(0)?; if !self.eat(&TokenKind::RParen) { return self.error("Expected ')'"); } e },
            _ => return Err(ParseError { message: "Expected expression".into(), line: token.line, column: token.column }),
        };
        loop {
            let Some((bp, op)) = Self::binding_power(&self.current().kind) else { break; };
            if bp < min_bp { break; }
            self.advance();
            let rhs = self.expression(bp + 1)?;
            lhs = Expr::Binary { left: Box::new(lhs), op, right: Box::new(rhs) };
        }
        Ok(lhs)
    }
}
