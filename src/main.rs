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
    let output = vm::run(&chunk).unwrap_or_else(|e| { eprintln("Runtime error: {e}"); process::exit(1); });
    for value in output {
        match value { arven::bytecode::Value::Int(n) => println!("{n}"), arven::bytecode::Value::Bool(b) => println!("{b}") }
    }
}

#[cfg(test)]
mod tests {
    use arven::{bytecode::Value, compiler, lexer, parser::Parser, vm};
    fn execute(src: &str) -> Result<Vec<Value>, String> {
        let tokens = lexer::lex(src).map_err(_KќЧЬЭљ[™К
JOОВ€]\ЭH\њЩ\ЋЋ›™]КЪЩ[њКKњ\њЩJ
K›X\Щ\њЉ_KќЧЬЭљ[™К
JOОВ€]Ъ[љИHЫЫ\[\ЋЋЫЫ\[J	\Э
K›X\Щ\њЉ_KќЧЬЭљ[™К
JOОВ€›NЋњќ[Љ	Ъ[љКK›X\Щ\њЉ_KќЧЬЭљ[™К
JB€B€ЦЭ\ЭH›€\љ]Y]XЧЬ™XЩY[ЩJ
HВ€\ЬЩ\ќЩ\HJ^XЭ]Jњљ[ќ€
ИИ
€ИЉKќ[ќЬ\

K™XИVХ[YNЋ’[ќ
M
WJNВ€B€ЦЭ\ЭH›€\љXX›\ЧШ[™ШЫЫ\\љ\ЫЫњК
HВ€\ЬЩ\ќЩ\HJ^XЭ]J›]HЊH
€ЋИљ[ќOHЋИЉKќ[ќЬ\

K™XИVХ[YNЋђ›ЫЫ
ќYJWJNВ€B€ЦЭ\ЭH›€[\ћWЫЬ\]ЬњК
HВ€\ЬЩ\ќЩ\HJ^XЭ]Jњљ[ќMОИљ[ќY[ЩNИЉKќ[ќЬ\

K™XИVХ[YNЋ’[ќ
MКK[YNЋђ›ЫЫ
ќYJWJNВ€B€ЦЭ\ЭH›€]љ\Ъ[Ы—ШћWЮ™\›ЧЪ\ЧЩ\њ›ЬЉ
HВ€\ЬЩ\ќJ^XЭ]Jњљ[ќИИЉKќ[ќЬ\Щ\њЉ
KЫЫќZ[њК‘]љ\Ъ[Ы€ћH™\›ИЉJNВ€B€ЦЭ\ЭH›€[™Yљ[™YЭ\љXX›WЪ\ЧЩ\њ›ЬЉ
HВ€\ЬЩ\ќJ^XЭ]Jњљ[ќZ\ЬЪ[™ОИЉKќ[ќЬ\Щ\њЉ
KЫЫќZ[њК•[™Yљ[™Y\љXX›HЉJNВ€BџB