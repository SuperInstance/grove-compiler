use grove_compiler::{autumn, spring, summer, winter};

fn main() -> Result<(), grove_compiler::GroveError> {
    let mut program = spring("let x = 2 + 3; if x > 4 { x = x * 1; } return x;")?;
    summer(&program)?;
    autumn(&mut program);
    let bytecode = winter(&program)?;
    for instruction in &bytecode.instructions {
        println!("{:?} {:?}", instruction.opcode, instruction.operand);
    }
    Ok(())
}
