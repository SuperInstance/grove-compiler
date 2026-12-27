# 🌳 Grove Compiler

*A small tree-based compiler for the [SuperInstance](https://github.com/SuperInstance) ecosystem.*

**The forest is the program. The seasons are the compiler passes.**

It takes a tiny language and produces instructions for a stack machine. It does
not include that machine: to run the bytecode you write one (there is a short
one in `tests/run.rs`).

## Install

```bash
cargo add grove-compiler
```

## The seasons

| Season | Function | What it does |
|---|---|---|
| 🌱 Spring | `spring(source)` | Lexes and parses into a `Program` |
| ☀️ Summer | `summer(&program)` | Checks that every variable is declared. There is no type checking |
| 🍂 Autumn | `autumn(&mut program)` | Folds constants, removes branches that cannot be taken, and `x * 1`, `x / 1`, `x - 0` |
| ❄️ Winter | `winter(&program)` | Emits `TernaryBytecode` |

## Quick start

```rust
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
```

## The language

```text
let x = 1 + 2 * 3;            declare (a `let` inside `{ }` stays inside)
x = x - 1;                    assign
if x >= 2 { x = 0; } else if x == 1 { x = 2; }
let y = (if x != 0 { 1; } else { -x; });
emit(y, 2);                   call a function your machine provides
return y;
```

* Numbers are `f64`. Comparisons give 1 or 0. `if` treats 0 as false.
* An `if` used as a value needs an `else`, and each branch is exactly one
  expression. At the start of a statement or branch, `if` is a statement, so
  put a nested `if` value in brackets.
* `fn` is a reserved word; you cannot define functions.
* One statement may be at most 128 brackets, operators and `if`s deep
  (`spring::MAX_DEPTH`). Deeper source is an error.

## Bytecode

Each instruction is an `Opcode` and an operand in balanced ternary
(`ast::ternary::decode_int` reads it). `Const` indexes `constants`, `Load` and
`Store` index the variable slots in `names`, `Call` indexes `calls`, and jumps
name an instruction index. `Return` stops with a value; a program that runs off
the end has none. Division by zero is left to your machine.

## Testing

`cargo test`. One test runs 20,000 random programs and compares a plain
interpreter of the source tree with a small machine running the bytecode, before
and after autumn.

## Installation

```toml
[dependencies]
grove-compiler = "0.2"
```

## Limitations

This is a 0.x research-grade crate: the API may change between minor versions, and it has not been independently audited. Where results are numerical, they are computed in floating point with tolerances, so validate against your own references before relying on them in production.

## Links

- API docs: https://docs.rs/grove-compiler
- crates.io: https://crates.io/crates/grove-compiler

## License

MIT

---

*From seed to bytecode, the grove endures.* 🌲
