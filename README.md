# evm-asm

Compile-time EVM bytecode assembly for Rust.

## Usage

```rust
use evm_asm::evm_asm;

let bytecode = evm_asm! {
    PUSH1 0x42
    PUSH1 0x00
    MSTORE
    PUSH1 0x20
    PUSH1 0x00
    RETURN
};
```

All assembly and validation happens at compile time. Returns a `[u8; N]` array.

## Features

- Zero runtime overhead
- Compile-time validation
- Supports all standard EVM opcodes

## License

MIT
