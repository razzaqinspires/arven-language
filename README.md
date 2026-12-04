# ARVEN — Independent Programming Language

**Project ID:** RV-ENG-001  
**Version:** 0.1.0  
**Status:** Research prototype

ARVEN is an independently designed programming language and bytecode virtual machine. The initial milestone is a small deterministic language with a handwritten lexer, Pratt parser, AST, bytecode compiler, stack-based VM, and standard-library-only core.

## Independence policy

- No external AI APIs or hosted AI services.
- Core language semantics, lexer, parser, compiler, bytecode format, and VM are implemented in this repository.
- The first prototype uses Rust's standard library only.
- No network access is required to build or run the interpreter.
- Dependencies must be justified, pinned, licensed, and recorded before adoption.

## Current capabilities

- Integer and boolean literals
- Arithmetic: `+`, `-`, `*`, `/`
- Comparisons: `==`, `!=`, `<`, `<=`, `>`, `>=`
- Unary operators: `-`, `!`
- Immutable `let` declarations
- `print` statements
- Parenthesized expressions
- Handwritten lexer and Pratt expression parser
- Stack bytecode compiler and virtual machine

## Quick start

Requires a stable Rust toolchain.

```sh
cargo test
cargo run -- examples/hello.arv
cargo run -- examples/math.arv
```

## Example

```text
let base = 12;
let height = 5;
let area = base * height / 2;
print area;
print area >= 20;
```

## Repository layout

- `src/` — lexer, parser, AST, compiler, bytecode, VM, CLI
- `docs/` — architecture, language specification, bytecode, decisions, roadmap
- `examples/` — sample ARVEN programs

## Design boundary

ARVEN 0.1 is a research interpreter, not a production language. It does not yet include functions, user-defined types, modules, garbage collection, JIT, optimizer, or self-hosting compiler.

## License

MIT. See `LICENSE`.