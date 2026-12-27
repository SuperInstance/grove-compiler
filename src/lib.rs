//! # grove-compiler
//!
//! A small season-based compiler: stack-machine bytecode with balanced-ternary
//! operands. It does not include a machine to run it.
//!
//! The four seasons of compilation:
//! - **Spring** — Lexing and parsing (source → tokens → AST)
//! - **Summer** — Scope checking (there are no types)
//! - **Autumn** — Optimization (constant folding, dead branch removal)
//! - **Winter** — Bytecode, operands in balanced ternary {-1, 0, +1}
//!
//! ## Example
//!
//! ```rust
//! use grove_compiler::spring;
//!
//! let program = spring("let x = 2 + 3;").unwrap();
//! assert_eq!(program.stmts.len(), 1);
//! ```

pub mod ast;
pub mod autumn;
pub mod error;
pub mod spring;
pub mod summer;
pub mod token;
pub mod winter;

pub use ast::{BinOp, Expr, Opcode, Program, Stmt, TernaryBytecode, TernaryInstruction, Trit};
pub use autumn::autumn;
pub use error::GroveError;
pub use spring::spring;
pub use summer::summer;
pub use token::Token;
pub use winter::winter;
