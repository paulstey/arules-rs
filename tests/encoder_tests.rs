use arules::ItemEncoder;

#[test]
fn encoder_roundtrip_and_dedup() {
    let mut enc = ItemEncoder::new();
    let a = enc.encode_str("apple");
    let b = enc.encode_str("banana");
    let a2 = enc.encode_str("apple");
    assert_eq!(a, a2, "same string maps to same id");

    // transaction encodes sorted & deduped
    let tx = enc.encode_transaction(["banana", "apple", "banana"]);
    assert_eq!(tx.len(), 2);
    assert_eq!(tx, vec![a, b]);

    // decode
    let decoded = enc.decode_many(&tx);
    assert_eq!(decoded, vec!["apple", "banana"]);
}
