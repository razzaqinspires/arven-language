# ARVEN Language Specification — 0.1

## Lexical rules

Whitespace is ignored. Identifiers begin with an ASCII letter or `_`, followed by ASCII letters, digits, or `_`. Integer literals are decimal signed-64-bit magnitudes; unary minus is an operator. Statements end with `;`.

Keywords: `let`, `print`, `true`, `false`.

Operators: `+ - * / ! == != < <= > >=`.

## Statements

```text
let identifier = expression;
print expression;
```

A variable is immutable after declaration in 0.1. Redeclaration in the same program is an error.

## Expressions and precedence

From lowest to highest:

1. `== != < <= > >=`
2. `+ -`
3. `* /`
4. unary `- !`
5. literals, identifiers, parenthesized expressions

Binary operators are left-associative. Comparisons produce booleans. Arithmetic requires integers. Equality requires matching value types.

## Values

- `i64`
- `bool`

## Errors

Lexical, syntax, compile-time name-resolution, division-by-zero, stack, and type errors terminate execution with a diagnostic.
