# Architecture

ARVEN 0.1 uses a deliberately small pipeline:

`source -> lexer -> tokens -> Pratt parser -> AST -> bytecode compiler -> stack VM`

## Ownership boundaries

- `lexer.rs`: converts source characters into tokens and source positions.
- `parser.rs`: builds expressions and statements using a Pratt parser.
- `ast.rs`: defines the syntax tree.
- `compiler.rs`: emits bytecode and manages local variable slots.
- `bytecode.rs`: defines the stable instruction vocabulary for 0.1.
- `vm.rs`: executes bytecode without network or external services.
- `main.rs`: command-line entry point and file loading.

## Runtime model

The VM is a single-threaded stack machine. Local variables occupy indexed slots. Values are currently signed 64-bit integers and booleans. Runtime errors are explicit and reported to stderr.

## Non-goals for 0.1

No JIT, garbage collector, concurrency, FFI, package manager, network runtime, AI integration, or self-hosting.
