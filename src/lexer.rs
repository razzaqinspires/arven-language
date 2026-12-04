use std::fmt;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TokenKind {
    Int(i64), Ident(String),
    Let, Print, True, False,
    Plus, Minus, Star, Slash, Bang,
    EqEq, BangEq, Lt, Le, Gt, Ge, Assign,
    LParen, RParen, Semicolon, Eof,
}
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token { pub kind: TokenKind, pub line: usize, pub column: usize }
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexError { pub message: String, pub line: usize, pub column: usize }
impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}:{}", self.message, self.line, self.column)
    }
}
impl std::error::Error for LexError {}

pub fn lex(source: &str) -> Result<Vec<Token>, LexError> {
    let chars: Vec<char> = source.chars().collect();
    let (mut i, mut line, mut col) = (0usize, 1usize, 1usize);
    let mut out = Vec::new();
    while i < chars.len() {
        let c = chars[i];
        if c == '\n' { i += 1; line += 1; col = 1; continue; }
        if c.is_whitespace() { i += 1; col += 1; continue; }
        if c.is_ascii_digit() {
            let start = i; let start_col = col;
            while i < chars.len() && chars[i].is_ascii_digit() { i += 1; col += 1; }
            let text: String = chars[start..i].iter().collect();
            let value = text.parse::<i64>().map_err(|_| LexError { message: "Integer literal exceeds i64 range".into(), line, column: start_col })?;
            out.push(Token { kind: TokenKind::Int(value), line, column: start_col }); continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i; let start_col = col;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; col += 1; }
            let word: String = chars[start..i].iter().collect();
            let kind = match word.as_str() { "let" => TokenKind::Let, "print" => TokenKind::Print, "true" => TokenKind::True, "false" => TokenKind::False, _ => TokenKind::Ident(word) };
            out.push(Token { kind, line, column: start_col }); continue;
        }
        let start_col = col;
        let two = if i + 1 < chars.len() { Some((c, chars[i+1])) } else { None };
        let (kind, consumed) = match two {
            Some(('=', '=')) => (TokenKind::EqEq, 2),
            Some(('!', '=')) => (TokenKind::BangEq, 2),
            Some(('<', '=')) => (TokenKind::Le, 2),
            Some(('>', '=')) => (TokenKind::Ge, 2),
            _ => (match c {
                '+' => TokenKind::Plus, '-' => TokenKind::Minus, '*' => TokenKind::Star, '/' => TokenKind::Slash,
                '!' => TokenKind::Bang, '<' => TokenKind::Lt, '>' => TokenKind::Gt, '=' => TokenKind::Assign,
                '(' => TokenKind::LParen, ')' => TokenKind::RParen, ';' => TokenKind::Semicolon,
                _ => return Err(LexError { message: format!("Unexpected character '{c}'"), line, column: col }),
            }, 1)
        };
        out.push(Token { kind, line, column: start_col }); i += consumed; col += consumed;
    }
    out.push(Token { kind: TokenKind::Eof, line, column: col });
    Ok(out)
}
