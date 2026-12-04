#[derive(Debug, Clone, PartialEq)]
pub enum Value { Int(i64), Bool(bool) }
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Op {
    Const(usize), LoadLocal(usize), StoreLocal(usize),
    Add, Sub, Mul, Div, Neg, Not, Eq, Ne, Lt, Le, Gt, Ge, Print, Halt,
}
#[derive(Debug, Clone)]
pub struct Chunk { pub constants: Vec<Value>, pub code: Vec<Op>, pub local_count: usize }
