use grove_compiler::*;

fn optimized(src: &str) -> Program {
    let mut p = spring(src).unwrap();
    autumn(&mut p);
    p
}

#[test]
fn constant_true_if_keeps_its_body() {
    let p = optimized("let x = 0; if 1 { x = 5; }");
    assert!(format!("{p:?}").contains("Literal(5.0)"), "{p:?}");
}

#[test]
fn different_operators_give_different_bytecode() {
    let f = |s| format!("{:?}", winter(&spring(s).unwrap()));
    assert_ne!(f("return 1 - 2;"), f("return 1 / 2;"));
    assert_ne!(f("return 1 < 2;"), f("return 1 + 2;"));
    assert_ne!(
        f("let a = 1; let b = 2; return a;"),
        f("let a = 1; let b = 2; return b;")
    );
}

#[test]
fn if_expression_never_drops_statements_silently() {
    assert!(spring("let y = if 1 { 1; 2; } else { 3; };").is_err());
    assert!(spring("let y = if 1 { return 5; } else { 3; };").is_err());
    assert!(spring("let y = if 0 { 1; };").is_err());
}

#[test]
fn malformed_numbers_are_errors() {
    assert!(spring("return 1.2.3;").is_err());
    assert!(spring(&format!("return {};", "9".repeat(400))).is_err());
}

#[test]
fn then_branch_names_are_not_visible_in_else() {
    let p = spring("if 0 { let a = 1; } else { return a; }").unwrap();
    assert!(summer(&p).is_err());
}

#[test]
fn folding_never_makes_a_number_json_cannot_hold() {
    let big = "9".repeat(300);
    let p = optimized(&format!("return {big} * {big};"));
    let back: Program = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
    assert_eq!(back, p);
}

#[test]
fn doubling_does_not_copy_the_tree() {
    let src = format!(
        "let x = 1; return {}x{};",
        "(".repeat(14),
        " * 2)".repeat(14)
    );
    assert!(format!("{:?}", optimized(&src)).len() < 5_000);
}
