//! Winter: code generation. The checked and pruned program becomes
//! instructions for a stack machine. Operands are balanced ternary numbers.

use std::collections::HashMap;

use crate::ast::{
    ternary, BinOp, Expr, Opcode, Program, Stmt, TernaryBytecode, TernaryInstruction, UnOp,
};
use crate::error::GroveError;

/// Emits bytecode. It is an error to use a variable that is not in scope.
///
/// Jumps go to instruction indexes. A program that runs off the end has no
/// value; `Return` stops it with one.
pub fn winter(program: &Program) -> Result<TernaryBytecode, GroveError> {
    let mut emitter = Emitter {
        bytecode: TernaryBytecode::new(),
    };
    emitter.emit_block(&program.stmts, &mut HashMap::new())?;
    Ok(emitter.bytecode)
}

/// Variable name to slot, for the names in scope.
type Scope<'a> = HashMap<&'a str, usize>;

struct Emitter {
    bytecode: TernaryBytecode,
}

fn slot(scope: &Scope, name: &str) -> Result<usize, GroveError> {
    scope.get(name).copied().ok_or_else(|| GroveError::Emit {
        message: format!("undefined variable: {name}"),
    })
}

impl Emitter {
    /// Adds an instruction and returns its index.
    fn emit(&mut self, opcode: Opcode, operand: Option<usize>) -> usize {
        // An index into a `Vec` always fits in an `i64`.
        let operand = operand.map_or_else(Vec::new, |n| ternary::encode_int(n as i64));
        self.bytecode
            .instructions
            .push(TernaryInstruction { opcode, operand });
        self.bytecode.instructions.len() - 1
    }

    /// Points the jump at `at` to the next instruction to be emitted.
    fn land(&mut self, at: usize) {
        let here = self.bytecode.instructions.len();
        self.bytecode.instructions[at].operand = ternary::encode_int(here as i64);
    }

    fn emit_block<'a>(
        &mut self,
        stmts: &'a [Stmt],
        scope: &mut Scope<'a>,
    ) -> Result<(), GroveError> {
        // What this block's `let`s hid, so that it can be put back.
        let mut hidden = Vec::new();
        for stmt in stmts {
            match stmt {
                Stmt::Let(name, expr) => {
                    self.emit_expr(expr, scope)?;
                    let new = self.bytecode.names.len();
                    self.bytecode.names.push(name.clone());
                    hidden.push((name.as_str(), scope.insert(name, new)));
                    self.emit(Opcode::Store, Some(new));
                }
                Stmt::Assign(name, expr) => {
                    self.emit_expr(expr, scope)?;
                    let at = slot(scope, name)?;
                    self.emit(Opcode::Store, Some(at));
                }
                Stmt::If(cond, then_b, else_b) => {
                    self.emit_expr(cond, scope)?;
                    let to_else = self.emit(Opcode::JumpIfZero, None);
                    self.emit_block(then_b, scope)?;
                    let to_end = self.emit(Opcode::Jump, None);
                    self.land(to_else);
                    self.emit_block(else_b, scope)?;
                    self.land(to_end);
                }
                Stmt::Return(expr) => {
                    self.emit_expr(expr, scope)?;
                    self.emit(Opcode::Return, None);
                }
                Stmt::Expr(expr) => {
                    self.emit_expr(expr, scope)?;
                    self.emit(Opcode::Pop, None);
                }
            }
        }
        for (name, old) in hidden.into_iter().rev() {
            match old {
                Some(old) => scope.insert(name, old),
                None => scope.remove(name),
            };
        }
        Ok(())
    }

    fn emit_expr(&mut self, expr: &Expr, scope: &Scope) -> Result<(), GroveError> {
        match expr {
            Expr::Literal(n) => {
                let at = self.bytecode.constants.len();
                self.bytecode.constants.push(*n);
                self.emit(Opcode::Const, Some(at));
            }
            Expr::Var(name) => {
                let at = slot(scope, name)?;
                self.emit(Opcode::Load, Some(at));
            }
            Expr::Binary(left, op, right) => {
                self.emit_expr(left, scope)?;
                self.emit_expr(right, scope)?;
                let opcode = match op {
                    BinOp::Add => Opcode::Add,
                    BinOp::Sub => Opcode::Sub,
                    BinOp::Mul => Opcode::Mul,
                    BinOp::Div => Opcode::Div,
                    BinOp::Eq => Opcode::Eq,
                    BinOp::Neq => Opcode::Neq,
                    BinOp::Lt => Opcode::Lt,
                    BinOp::Gt => Opcode::Gt,
                    BinOp::Le => Opcode::Le,
                    BinOp::Ge => Opcode::Ge,
                };
                self.emit(opcode, None);
            }
            Expr::Unary(UnOp::Neg, e) => {
                self.emit_expr(e, scope)?;
                self.emit(Opcode::Neg, None);
            }
            Expr::If(cond, then_e, else_e) => {
                self.emit_expr(cond, scope)?;
                let to_else = self.emit(Opcode::JumpIfZero, None);
                self.emit_expr(then_e, scope)?;
                let to_end = self.emit(Opcode::Jump, None);
                self.land(to_else);
                self.emit_expr(else_e, scope)?;
                self.land(to_end);
            }
            Expr::Call(name, args) => {
                for arg in args {
                    self.emit_expr(arg, scope)?;
                }
                let at = self.bytecode.calls.len();
                self.bytecode.calls.push((name.clone(), args.len()));
                self.emit(Opcode::Call, Some(at));
            }
        }
        Ok(())
    }
}
