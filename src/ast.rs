use serde::{Deserialize, Serialize};

use crate::token::Token;

/// Binary operators.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Neq,
    Lt,
    Gt,
    Le,
    Ge,
}

impl BinOp {
    /// Convert from token to binary operator, if applicable.
    pub fn from_token(tok: &Token) -> Option<Self> {
        match tok {
            Token::Plus => Some(BinOp::Add),
            Token::Minus => Some(BinOp::Sub),
            Token::Star => Some(BinOp::Mul),
            Token::Slash => Some(BinOp::Div),
            Token::Eq => Some(BinOp::Eq),
            Token::Neq => Some(BinOp::Neq),
            Token::Lt => Some(BinOp::Lt),
            Token::Gt => Some(BinOp::Gt),
            Token::Le => Some(BinOp::Le),
            Token::Ge => Some(BinOp::Ge),
            _ => None,
        }
    }
}

/// Unary operators.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum UnOp {
    Neg,
}

/// Expression nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Expr {
    Literal(f64),
    Var(String),
    Binary(Box<Expr>, BinOp, Box<Expr>),
    Unary(UnOp, Box<Expr>),
    If(Box<Expr>, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

/// Statement nodes.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Stmt {
    Let(String, Expr),
    Assign(String, Expr),
    If(Expr, Vec<Stmt>, Vec<Stmt>),
    Return(Expr),
    Expr(Expr),
}

/// A full program: a list of statements.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

/// Balanced ternary trit: {-1, 0, +1}.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trit {
    Neg,
    Zero,
    Pos,
}

impl Trit {
    /// Convert to integer value.
    pub fn value(self) -> i8 {
        match self {
            Trit::Neg => -1,
            Trit::Zero => 0,
            Trit::Pos => 1,
        }
    }

    /// Create from integer value.
    pub fn from_value(v: i8) -> Option<Self> {
        match v {
            -1 => Some(Trit::Neg),
            0 => Some(Trit::Zero),
            1 => Some(Trit::Pos),
            _ => None,
        }
    }
}

/// The operations of the stack machine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Opcode {
    /// Push `constants[operand]`.
    Const,
    /// Push the variable in slot `operand`.
    Load,
    /// Pop into the variable in slot `operand`.
    Store,
    /// Pop the right side, then the left, and push the result. The same holds
    /// for the other two-sided operators. Comparisons push 1 or 0.
    Add,
    Sub,
    Mul,
    Div,
    Eq,
    Neq,
    Lt,
    Gt,
    Le,
    Ge,
    /// Negate the top value.
    Neg,
    /// Go to instruction `operand`.
    Jump,
    /// Pop, and go to instruction `operand` if the value was zero.
    JumpIfZero,
    /// Pop the arguments of `calls[operand]` and push its result.
    Call,
    /// Pop and drop.
    Pop,
    /// Pop and stop with that value.
    Return,
}

/// A single ternary instruction.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TernaryInstruction {
    pub opcode: Opcode,
    /// A number in balanced ternary. What it indexes depends on the opcode.
    pub operand: Vec<Trit>,
}

/// Ternary bytecode: a sequence of ternary instructions plus a constant pool.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TernaryBytecode {
    pub instructions: Vec<TernaryInstruction>,
    pub constants: Vec<f64>,
    /// The variable name of each slot. A `let` makes a new slot.
    pub names: Vec<String>,
    /// Function name and argument count for each `Call`.
    pub calls: Vec<(String, usize)>,
}

impl Default for TernaryBytecode {
    fn default() -> Self {
        Self::new()
    }
}

impl TernaryBytecode {
    /// Create an empty bytecode object.
    pub fn new() -> Self {
        Self {
            instructions: Vec::new(),
            constants: Vec::new(),
            names: Vec::new(),
            calls: Vec::new(),
        }
    }
}

/// Balanced ternary number encoding utilities.
pub mod ternary {
    use crate::ast::Trit;

    /// Encode an integer into balanced ternary trits (most-significant first).
    pub fn encode_int(n: i64) -> Vec<Trit> {
        let mut n = i128::from(n);
        if n == 0 {
            return vec![Trit::Zero];
        }
        let mut trits = Vec::new();
        while n != 0 {
            let rem = n.rem_euclid(3);
            match rem {
                0 => trits.push(Trit::Zero),
                1 => trits.push(Trit::Pos),
                2 => trits.push(Trit::Neg),
                _ => unreachable!(),
            }
            n = (n - if rem == 2 { -1 } else { rem }) / 3;
        }
        trits.reverse();
        trits
    }

    /// Decode balanced ternary trits back to an integer.
    /// `None` if the number does not fit in an `i64`.
    pub fn decode_int(trits: &[Trit]) -> Option<i64> {
        let mut val: i128 = 0;
        for &t in trits {
            val = val.checked_mul(3)?.checked_add(t.value().into())?;
        }
        i64::try_from(val).ok()
    }
}
