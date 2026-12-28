#![forbid(unsafe_code)]

#[path = "../src/bytes_prototype.rs"]
mod bytes_prototype;

use bytes_prototype::{ByteSeq, ByteValueInput};

#[test]
fn round_trips_ascii_bengali_and_multibyte_unicode() {
    let samples = ["hello", "বাংলা", "Café ☕"];
    for s in samples {
        let encoded = ByteSeq::from_utf8_text(s, 64).expect("encode succeeds");
        assert_eq!(encoded.byte_len(), s.len());
        let decoded = encoded.to_utf8_text(64).expect("decode succeeds");
        assert_eq!(decoded, s);
    }

    let bangla = "বাংলা";
    let encoded = ByteSeq::from_utf8_text(bangla, 64).expect("encode bengali");
    assert_eq!(bangla.chars().count(), 5);
    assert_eq!(encoded.byte_len(), 15);
}

#[test]
fn handles_empty_data_and_deterministic_one_based_indexing() {
    let empty = ByteSeq::from_utf8_text("", 16).expect("encode empty");
    assert_eq!(empty.byte_len(), 0);
    assert_eq!(empty.to_utf8_text(16).expect("decode empty"), "");
    assert!(empty.byte_at_one_based(1).is_err());

    let hi = ByteSeq::from_utf8_text("hi", 16).expect("encode hi");
    assert_eq!(hi.byte_at_one_based(1).unwrap(), b'h');
    assert_eq!(hi.byte_at_one_based(2).unwrap(), b'i');
    assert!(hi.byte_at_one_based(0).is_err());
    assert!(hi.byte_at_one_based(3).is_err());
}

#[test]
fn rejects_invalid_utf8_without_replacement_characters() {
    let lone_continuation = ByteSeq::from_inputs(&[ByteValueInput::Integer(0x80)], 16).unwrap();
    let err = lone_continuation.to_utf8_text(16).unwrap_err();
    assert!(err.message.contains("Invalid UTF-8"));

    let truncated = ByteSeq::from_inputs(
        &[ByteValueInput::Integer(0xE0), ByteValueInput::Integer(0xA6)],
        16,
    )
    .unwrap();
    assert!(truncated.to_utf8_text(16).is_err());
}

#[test]
fn rejects_out_of_range_and_fractional_byte_values() {
    let neg = ByteSeq::from_inputs(&[ByteValueInput::Integer(-1)], 16).unwrap_err();
    assert!(neg.message.contains("out of range"));

    let high = ByteSeq::from_inputs(&[ByteValueInput::Integer(256)], 16).unwrap_err();
    assert!(high.message.contains("out of range"));

    let frac = ByteSeq::from_inputs(&[ByteValueInput::Decimal(1.5)], 16).unwrap_err();
    assert!(frac.message.contains("fractional"));
}

#[test]
fn enforces_allocation_limits_before_copying() {
    let err_enc = ByteSeq::from_utf8_text("hello", 4).unwrap_err();
    assert!(err_enc.message.contains("exceeds limit"));

    let seq = ByteSeq::from_utf8_text("hello", 16).unwrap();
    let err_dec = seq.to_utf8_text(4).unwrap_err();
    assert!(err_dec.message.contains("exceeds limit"));

    let inputs = [
        ByteValueInput::Integer(1),
        ByteValueInput::Integer(2),
        ByteValueInput::Integer(3),
    ];
    let err_in = ByteSeq::from_inputs(&inputs, 2).unwrap_err();
    assert!(err_in.message.contains("exceeds limit"));
}
