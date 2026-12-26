# Changelog

## 0.2.0

The default branch had replaced the 0.1.0 code with a different one that did
not pass its own tests. This release continues from the published 0.1.0.

### Fixed
- `autumn` no longer deletes the body of an `if` with a constant condition.
- Every operation now has its own opcode (0.1.0 shared three between ten).
- An `if` expression no longer turns into 0 when a branch is not one expression.
- Numbers such as `1.2.3` are errors, not 0.
- Names declared in a `then` branch are not visible in `else`.
- Deeply nested source is an error, not a stack overflow.
- Folding never produces infinity or NaN, and `x * 2` no longer copies `x`.

### Changed
- `TernaryInstruction::opcode` is an `Opcode`; `TernaryBytecode` has `names` and `calls`.
- `winter` returns a `Result`; `decode_int` and `Trit::from_value` return an `Option`.
- `x + 0` is no longer rewritten (it can change the sign of zero).
- Licence text is MIT, as `Cargo.toml` already said.
