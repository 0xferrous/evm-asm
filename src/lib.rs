use proc_macro::TokenStream;
use quote::quote;
use revm_bytecode::opcode::OpCode;
use ruint::aliases::U256;
use syn::{
    Ident, LitInt, Result,
    parse::{Parse, ParseStream},
    parse_macro_input,
};

struct AsmInstruction {
    opcode: Ident,
    immediate: Option<LitInt>,
}

impl Parse for AsmInstruction {
    fn parse(input: ParseStream) -> Result<Self> {
        let opcode: Ident = input.parse()?;

        // Check if there's an immediate value following
        let immediate = if !input.is_empty() && !input.peek(Ident) {
            Some(input.parse()?)
        } else {
            None
        };

        Ok(AsmInstruction { opcode, immediate })
    }
}

struct AsmProgram {
    instructions: Vec<AsmInstruction>,
}

impl Parse for AsmProgram {
    fn parse(input: ParseStream) -> Result<Self> {
        let mut instructions = Vec::new();

        while !input.is_empty() {
            instructions.push(input.parse()?);
        }

        Ok(AsmProgram { instructions })
    }
}

/// Compile-time EVM assembly macro that converts EVM assembly instructions into bytecode.
///
/// This macro takes EVM assembly syntax and produces a byte array containing the compiled
/// bytecode at compile time. All validation and assembly happens during compilation, ensuring
/// zero runtime overhead.
///
/// # Syntax
///
/// ```text
/// evm_asm! {
///     OPCODE [immediate_value]
///     OPCODE [immediate_value]
///     ...
/// }
/// ```
///
/// Instructions are written as identifiers (like `PUSH1`, `ADD`, `MSTORE`). Instructions that
/// require immediate values (like `PUSH1`, `PUSH2`, etc.) must be followed by an integer literal.
///
/// # Examples
///
/// Basic arithmetic and storage:
/// ```ignore
/// let bytecode = evm_asm! {
///     PUSH1 0x42
///     PUSH1 0x00
///     MSTORE
/// };
/// ```
///
/// Return "Hello" (stored at memory position 0):
/// ```ignore
/// let bytecode = evm_asm! {
///     PUSH2 0x4241
///     PUSH1 0x00
///     MSTORE
///     PUSH1 0x20
///     PUSH1 0x00
///     RETURN
/// };
/// ```
///
/// # Compile-Time Validation
///
/// The macro performs extensive validation at compile time:
/// - Unknown opcodes produce compile errors
/// - Missing immediate values for PUSH instructions are caught
/// - Immediate values that are too large for their PUSH variant are rejected
/// - Unexpected immediate values on opcodes that don't take them are errors
///
/// # Supported Opcodes
///
/// All standard EVM opcodes are supported via the `revm-bytecode` crate, including:
/// - Arithmetic: `ADD`, `SUB`, `MUL`, `DIV`, etc.
/// - Comparison: `LT`, `GT`, `EQ`, etc.
/// - Memory/Storage: `MLOAD`, `MSTORE`, `SLOAD`, `SSTORE`
/// - Stack: `PUSH1` through `PUSH32`, `POP`, `DUP1` through `DUP16`
/// - Control flow: `JUMP`, `JUMPI`, `JUMPDEST`, `STOP`, `RETURN`, `REVERT`
/// - And all other standard EVM opcodes
///
/// # Returns
///
/// Returns a byte array `[u8; N]` where `N` is determined at compile time based on the
/// assembled instructions. The array is `const` and has zero runtime cost.
#[proc_macro]
pub fn evm_asm(input: TokenStream) -> TokenStream {
    let program = parse_macro_input!(input as AsmProgram);

    match assemble_bytecode(program) {
        Ok(bytecode) => {
            let expanded = quote! {
                [#(#bytecode),*]
            };
            expanded.into()
        }
        Err(e) => e.to_compile_error().into(),
    }
}

fn assemble_bytecode(program: AsmProgram) -> Result<Vec<u8>> {
    let mut bytecode = Vec::with_capacity(program.instructions.len() * 2);

    for instruction in program.instructions {
        let opcode_str = instruction.opcode.to_string();
        let (opcode_byte, immediate_size) = match to_opcode(&opcode_str) {
            Some(info) => info,
            None => {
                return Err(syn::Error::new_spanned(
                    instruction.opcode,
                    format!("unknown opcode: {}", opcode_str),
                ));
            }
        };

        bytecode.push(opcode_byte);

        // Handle immediate values
        if immediate_size > 0 {
            let lit = instruction.immediate.ok_or_else(|| {
                syn::Error::new_spanned(
                    &instruction.opcode,
                    format!("{} requires an immediate value", opcode_str),
                )
            })?;

            let value = parse_literal(&lit)?;
            let value_bytes = encode_immediate(value, immediate_size, &lit)?;
            bytecode.extend_from_slice(&value_bytes);
        } else if instruction.immediate.is_some() {
            return Err(syn::Error::new_spanned(
                instruction.immediate.unwrap(),
                format!("{} does not take an immediate value", opcode_str),
            ));
        }
    }

    Ok(bytecode)
}

fn parse_literal(lit: &LitInt) -> Result<U256> {
    let value_str = lit.base10_digits();
    value_str
        .parse::<U256>()
        .map_err(|e| syn::Error::new_spanned(lit, format!("invalid literal: {}", e)))
}

fn encode_immediate(value: U256, size: u8, lit: &LitInt) -> Result<Vec<u8>> {
    let byte_len = value.byte_len();

    if byte_len > size as usize {
        return Err(syn::Error::new_spanned(
            lit,
            format!("value too large for {}-byte immediate", size),
        ));
    }

    // Convert to big-endian bytes, taking only the rightmost `size` bytes
    let all_bytes = value.to_be_bytes::<32>();
    let offset = 32 - size as usize;
    Ok(all_bytes[offset..].to_vec())
}

/// Look up opcode byte and immediate size from opcode name.
/// Returns None if the opcode is invalid.
fn to_opcode(name: &str) -> Option<(u8, u8)> {
    let opcode = OpCode::parse(name)?;
    let opcode_byte = opcode.get();
    let info = OpCode::info_by_op(opcode_byte)?;
    Some((opcode_byte, info.immediate_size()))
}
