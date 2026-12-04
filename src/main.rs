use std::{env, fs, process};
use arven::{compiler, lexer, parser::Parser, vm};

fn main() {
    let path = match env::args().nth(1) {
        Some(p) => p,
        None => { eprintln!("Usage: arven <source-file.arv>"); process::exit(2); }
    };
    let source = fs::read_to_string(&path).unwrap_or_else(|e| { eprintln!("Cannot read {path}: {e}"); process::exit(2); });
    let tokens = lexer::lex(&source).unwrap_or_else(|e| { eprintln!("Lex error: {e}"); process::exit(1); });
    let statements = Parser::new(tokens).parse().unwrap_or_else(|e| { eprintln!("Parse error: {e}"); process::exit(1); });
    let chunk = compiler::compile(&statements).unwrap_or_else(|e| { eprintln!("Compile error: {e}"); process::exit(1); });
    let output = vm::run(&chunk).unwrap_or_else(|e| { eprintln!("Runtime error: {e}"); process::exit(1); });
    for value in output {
        match value { arven::bytecode::Value::Int(n) => println!("{n}"), arven::bytecode::Value::Bool(b) => println!("{b}") }
    }
}

#[cfg(test)]
mod tests {
    use arven::{bytecode::Value, compiler, lexer, parser::Parser, vm};
    fn execute(src: &str) -> Result<Vec<Value>, String> {
        let tokens = lexer::lex(src).map_err(|e| e.to_string())?;
        let ast = Parser::new(tokens).parse().map_err(|e| e.to_string())?;
        let chunk = compiler::compile(&ast).map_err(|e| e.to_string())?;
        vm::run(&chunk).map_err(|e| e.to_string())
    }
    #[test] fn arithmetic_precedence() {
        assert_eq!(execute("print 2 + 3 * 4;").unwrap(), vec![Value::Int(14)]);
    }
    #[test] fn variables_and_comparisons() {
        assert_eq!(execute("let x = 21 * 2; print x == 42;").unwrap(), vec![Value::Bool(true)]);
    }
    #[test] fn unary_operators() {
        assert_eq!(execute("print -7; print !false;").unwrap(), vec![Value::Int(-7), Value::Bool(true)]);
    }
    #[test] fn division_by_zero_is_error() {
        assert!(execute("print 4 / 0;").unwrap_err().contains("Division by zero"));
    }
    #[test] fn undefined_variable_is_error() {
        assert!(execute("print missing;").unwrap_err().contains("Undefined variable"));
    }
}