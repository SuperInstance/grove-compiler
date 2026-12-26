//! Random programs: a plain interpreter of the tree as written must agree with
//! a small machine that runs the bytecode of the pruned tree.

use grove_compiler::ast::{ternary, UnOp};
use grove_compiler::*;
use std::collections::HashMap;

fn bin(op: &BinOp, l: f64, r: f64) -> f64 {
    let t = |b: bool| if b { 1.0 } else { 0.0 };
    match op {
        BinOp::Add => l + r,
        BinOp::Sub => l - r,
        BinOp::Mul => l * r,
        BinOp::Div => l / r,
        BinOp::Eq => t(l == r),
        BinOp::Neq => t(l != r),
        BinOp::Lt => t(l < r),
        BinOp::Gt => t(l > r),
        BinOp::Le => t(l <= r),
        BinOp::Ge => t(l >= r),
    }
}

fn eval(e: &Expr, env: &HashMap<String, f64>) -> f64 {
    match e {
        Expr::Literal(n) => *n,
        Expr::Var(n) => env[n],
        Expr::Binary(l, op, r) => bin(op, eval(l, env), eval(r, env)),
        Expr::Unary(UnOp::Neg, e) => -eval(e, env),
        Expr::If(c, t, f) => eval(if eval(c, env) != 0.0 { t } else { f }, env),
        Expr::Call(..) => unreachable!("not generated"),
    }
}

fn exec(stmts: &[Stmt], env: &mut HashMap<String, f64>) -> Option<f64> {
    let mut lets: Vec<(String, Option<f64>)> = Vec::new();
    let mut result = None;
    for s in stmts {
        match s {
            Stmt::Let(n, e) => {
                let v = eval(e, env);
                lets.push((n.clone(), env.insert(n.clone(), v)));
            }
            Stmt::Assign(n, e) => {
                let v = eval(e, env);
                env.insert(n.clone(), v);
            }
            Stmt::If(c, t, f) => result = exec(if eval(c, env) != 0.0 { t } else { f }, env),
            Stmt::Return(e) => result = Some(eval(e, env)),
            Stmt::Expr(e) => {
                eval(e, env);
            }
        }
        if result.is_some() {
            break;
        }
    }
    for (n, old) in lets.into_iter().rev() {
        match old {
            Some(v) => env.insert(n, v),
            None => env.remove(&n),
        };
    }
    result
}

fn machine(code: &TernaryBytecode) -> Option<f64> {
    let mut stack = Vec::new();
    let mut slots = vec![0.0; code.names.len()];
    let mut pc = 0;
    while let Some(i) = code.instructions.get(pc) {
        pc += 1;
        let arg = ternary::decode_int(&i.operand).unwrap() as usize;
        let op = match i.opcode {
            Opcode::Const => {
                stack.push(code.constants[arg]);
                continue;
            }
            Opcode::Load => {
                stack.push(slots[arg]);
                continue;
            }
            Opcode::Jump => {
                pc = arg;
                continue;
            }
            Opcode::Add => BinOp::Add,
            Opcode::Sub => BinOp::Sub,
            Opcode::Mul => BinOp::Mul,
            Opcode::Div => BinOp::Div,
            Opcode::Eq => BinOp::Eq,
            Opcode::Neq => BinOp::Neq,
            Opcode::Lt => BinOp::Lt,
            Opcode::Gt => BinOp::Gt,
            Opcode::Le => BinOp::Le,
            Opcode::Ge => BinOp::Ge,
            other => {
                let v = stack.pop().unwrap();
                match other {
                    Opcode::Store => slots[arg] = v,
                    Opcode::Neg => stack.push(-v),
                    Opcode::JumpIfZero if v == 0.0 => pc = arg,
                    Opcode::Return => return Some(v),
                    Opcode::JumpIfZero | Opcode::Pop => {}
                    _ => unreachable!("no calls generated"),
                }
                continue;
            }
        };
        let r = stack.pop().unwrap();
        let l = stack.pop().unwrap();
        stack.push(bin(&op, l, r));
    }
    assert!(stack.is_empty(), "values left on the stack");
    None
}

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: u64) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 % n
    }
}

fn expr(r: &mut Rng, vars: &[String], depth: u32) -> String {
    match r.below(if depth > 2 { 2 } else { 6 }) {
        0 => ["0", "1", "2", "3", "0.5"][r.below(5) as usize].into(),
        1 if !vars.is_empty() => vars[r.below(vars.len() as u64) as usize].clone(),
        1 => "7".into(),
        2 => format!("-({})", expr(r, vars, depth + 1)),
        3 => format!(
            "(if {} {{ {}; }} else {{ {}; }})",
            expr(r, vars, depth + 1),
            expr(r, vars, depth + 1),
            expr(r, vars, depth + 1)
        ),
        _ => {
            let op = ["+", "-", "*", "/", "==", "!=", "<", ">", "<=", ">="][r.below(10) as usize];
            format!(
                "({} {op} {})",
                expr(r, vars, depth + 1),
                expr(r, vars, depth + 1)
            )
        }
    }
}

fn block(r: &mut Rng, vars: &mut Vec<String>, depth: u32) -> String {
    let outer = vars.len();
    let mut out = String::new();
    for _ in 0..r.below(5) {
        match r.below(6) {
            0 | 1 => {
                let name = ["a", "b", "c"][r.below(3) as usize].to_string();
                out += &format!("let {name} = {}; ", expr(r, vars, 0));
                vars.push(name);
            }
            2 if !vars.is_empty() => {
                let name = vars[r.below(vars.len() as u64) as usize].clone();
                out += &format!("{name} = {}; ", expr(r, vars, 0));
            }
            3 if depth < 3 => {
                let c = expr(r, vars, 1);
                let t = block(r, vars, depth + 1);
                let f = block(r, vars, depth + 1);
                out += &format!("if {c} {{ {t}}} else {{ {f}}} ");
            }
            4 => out += &format!("return {}; ", expr(r, vars, 0)),
            _ => out += &format!("{}; ", expr(r, vars, 1)),
        }
    }
    vars.truncate(outer);
    out
}

#[test]
fn random_programs_run_the_same() {
    let mut r = Rng(0x9e3779b97f4a7c15);
    let mut returned = 0;
    for _ in 0..20_000 {
        let mut vars = Vec::new();
        let src = block(&mut r, &mut vars, 0);
        let mut program = spring(&src).unwrap();
        summer(&program).unwrap();
        let want = exec(&program.stmts, &mut HashMap::new());
        returned += usize::from(want.is_some());
        for pass in 0..2 {
            let got = machine(&winter(&program).unwrap());
            let same = match (want, got) {
                (Some(a), Some(b)) => a == b || (a.is_nan() && b.is_nan()),
                (a, b) => a.is_none() && b.is_none(),
            };
            assert!(same, "pass {pass}: {want:?} vs {got:?} for {src}");
            autumn(&mut program);
        }
    }
    assert!(returned > 2_000, "{returned}");
}

#[test]
fn deep_source_is_an_error_not_a_crash() {
    for src in [
        "(".repeat(100_000),
        "-".repeat(100_000),
        format!("return 1{};", " + 1".repeat(100_000)),
        "if 1 {".repeat(100_000),
        "f(".repeat(100_000),
        format!("if 0 {{}}{}", " else if 0 {}".repeat(100_000)),
    ] {
        assert!(spring(&src).is_err());
    }
    assert!(spring(&format!("return 1{};", " + 1".repeat(100))).is_ok());
    assert!(spring(&"1; ".repeat(10_000)).is_ok());
}

#[test]
fn the_deepest_allowed_source_fits_a_small_stack() {
    let worst = [
        format!("return {}1{};", "(".repeat(126), ")".repeat(126)),
        format!("{}1;{}", "if 1 {".repeat(127), "}".repeat(127)),
        format!("return {}1{};", "f(".repeat(63), ")".repeat(63)),
        format!(
            "return {}1{};",
            "(if 1 {".repeat(42),
            ";} else {2;})".repeat(42)
        ),
    ];
    for src in &worst {
        let mut program = spring(src).unwrap_or_else(|e| panic!("{e}: {src}"));
        summer(&program).unwrap();
        autumn(&mut program);
        winter(&program).unwrap();
    }
}
