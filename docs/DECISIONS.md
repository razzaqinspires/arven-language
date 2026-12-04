# Engineering Decision Records

## ADR-0001: Rust implementation language
**Status:** Accepted for prototype 0.1

Rust is selected as the implementation language for the initial compiler and VM because it provides native compilation, strong type checking, and memory-safety guarantees for the implementation. This does not make ARVEN itself memory-safe by definition; language-level guarantees will require their own design and verification.

## ADR-0002: Handwritten front end
**Status:** Accepted for prototype 0.1

The lexer and Pratt parser are handwritten to keep the language grammar and parsing behavior directly owned by this project and to avoid a parser-generator dependency in the first milestone.

## ADR-0003: Stack bytecode VM
**Status:** Accepted for prototype 0.1

A stack-based bytecode VM is selected as the smallest practical execution target for validating language semantics before considering native code generation.

## ADR-0004: Standard-library-only prototype
**Status:** Accepted for prototype 0.1

The prototype uses no third-party Rust crates. The Rust standard library and compiler remain external development tools, not runtime services.
