use evm_asm::evm_asm;

#[test]
fn test_macro() {
    let asm = evm_asm! {
        PUSH2 0x4241
        PUSH32 0x78d550aaccfa2e526e75e1a88bb24a54e3693e9606030b32a292d078b3a47b54
        PUSH32 0x01
        PUSH1 0x00
        MSTORE
        PUSH1 0x20
        PUSH1 0x00
        RETURN
    };

    assert_eq!(
        hex::encode(asm),
        "6142417f78d550aaccfa2e526e75e1a88bb24a54e3693e9606030b32a292d078b3a47b547f000000000000000000000000000000000000000000000000000000000000000160005260206000f3"
    );
}
