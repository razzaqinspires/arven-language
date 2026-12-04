# ARVEN Bytecode — 0.1

The VM uses a stack and indexed local slots.

| Instruction | Operand | Effect |
|---|---:|---|
| `Const` | constant index | Push constant |
| `LoadLocal` | slot | Push local |
| `StoreLocal` | slot | Pop into local |
| `Add` | — | Pop two integers, push sum |
| `Sub` | — | Pop two integers, push difference |
| `Mul` | — | Pop two integers, push product |
| `Div` | — | Pop two integers, push quotient |
| `Neg` | — | Negate integer |
| `Not` | — | Boolean negation |
| `Eq` / `Ne` | — | Equality comparison |
| `Lt` / `Le` / `Gt` / `Ge` | — | Integer comparison |
| `Print` | — | Pop and print |
| `Halt` | — | Stop execution |

Bytecode is an internal 0.1 representation, not yet a serialized compatibility format.
