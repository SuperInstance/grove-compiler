use crate::ast::{BinOp, Expr, Program, Stmt, UnOp};

/// Autumn: optimizer.
///
/// Performs constant folding, dead code elimination, and strength reduction.
/// Optimize a full program in place.
pub fn autumn(program: &mut Program) {
    program.stmts = optimize_stmts(&program.stmts);
}

fn optimize_stmts(stmts: &[Stmt]) -> Vec<Stmt> {
    stmts.iter().flat_map(optimize_stmt).collect()
}

fn optimize_stmt(stmt: &Stmt) -> Vec<Stmt> {
    vec![match stmt {
        Stmt::Let(name, expr) => Stmt::Let(name.clone(), optimize_expr(expr)),
        Stmt::Assign(name, expr) => Stmt::Assign(name.clone(), optimize_expr(expr)),
        Stmt::If(cond, then_b, else_b) => {
            let cond = optimize_expr(cond);
            let Expr::Literal(n) = cond else {
                return vec![Stmt::If(
                    cond,
                    optimize_stmts(then_b),
                    optimize_stmts(else_b),
                )];
            };
            let taken = optimize_stmts(if n != 0.0 { then_b } else { else_b });
            // A `let` must stay inside its block, or it would hide an outer name.
            if !taken.iter().any(|s| matches!(s, Stmt::Let(..))) {
                return taken;
            }
            if n != 0.0 {
                Stmt::If(cond, taken, vec![])
            } else {
                Stmt::If(cond, vec![], taken)
            }
        }
        Stmt::Return(expr) => Stmt::Return(optimize_expr(expr)),
        Stmt::Expr(expr) => Stmt::Expr(optimize_expr(expr)),
    }]
}

pub fn optimize_expr(expr: &Expr) -> Expr {
    match expr {
        Expr::Literal(n) => Expr::Literal(*n),
        Expr::Var(name) => Expr::Var(name.clone()),
        Expr::Binary(left, op, right) => {
            let opt_left = optimize_expr(left);
            let opt_right = optimize_expr(right);

            // Constant folding
            if let (Expr::Literal(l), Expr::Literal(r)) = (&opt_left, &opt_right) {
                if let Some(result) = eval_binop(*l, op, *r) {
                    return Expr::Literal(result);
                }
            }

            // Strength reduction: x * 2 → x + x, x * 1 → x
            match op {
                BinOp::Mul => {
                    if let Expr::Literal(1.0) = opt_right {
                        return opt_left;
                    }
                    if let Expr::Literal(1.0) = opt_left {
                        return opt_right;
                    }
                }
                BinOp::Sub => {
                    // Only +0.0: `x - -0.0` can change the sign of a zero.
                    if matches!(opt_right, Expr::Literal(z) if z.to_bits() == 0) {
                        return opt_left;
                    }
                }
                BinOp::Div => {
                    if let Expr::Literal(1.0) = opt_right {
                        return opt_left;
                    }
                }
                _ => {}
            }

            Expr::Binary(Box::new(opt_left), op.clone(), Box::new(opt_right))
        }
        Expr::Unary(op, e) => {
            let opt_e = optimize_expr(e);
            // Constant fold unary
            match op {
                UnOp::Neg => {
                    if let Expr::Literal(n) = &opt_e {
                        return Expr::Literal(-n);
                    }
                }
            }
            Expr::Unary(op.clone(), Box::new(opt_e))
        }
        Expr::If(cond, then_e, else_e) => {
            let opt_cond = optimize_expr(cond);
            let opt_then = optimize_expr(then_e);
            let opt_else = optimize_expr(else_e);
            // Constant-fold if-expression
            if let Expr::Literal(n) = &opt_cond {
                if *n != 0.0 {
                    return opt_then;
                } else {
                    return opt_else;
                }
            }
            Expr::If(Box::new(opt_cond), Box::new(opt_then), Box::new(opt_else))
        }
        Expr::Call(name, args) => {
            let opt_args: Vec<Expr> = args.iter().map(optimize_expr).collect();
            Expr::Call(name.clone(), opt_args)
        }
    }
}

/// `None` when the result is not a finite number: it is left to run time.
fn eval_binop(l: f64, op: &BinOp, r: f64) -> Option<f64> {
    let value = match op {
        BinOp::Add => Some(l + r),
        BinOp::Sub => Some(l - r),
        BinOp::Mul => Some(l * r),
        BinOp::Div => {
            if r == 0.0 {
                None
            } else {
                Some(l / r)
            }
        }
        BinOp::Eq => Some(f64::from((l == r) as u8)),
        BinOp::Neq => Some(f64::from((l != r) as u8)),
        BinOp::Lt => Some(f64::from((l < r) as u8)),
        BinOp::Gt => Some(f64::from((l > r) as u8)),
        BinOp::Le => Some(f64::from((l <= r) as u8)),
        BinOp::Ge => Some(f64::from((l >= r) as u8)),
    };
    value.filter(|v| v.is_finite())
}
