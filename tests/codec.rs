use b32core::error::B32Error;
use b32core::{decode, encode};

#[test]
fn encodes_rfc4648_vectors() {
    let cases = [
        ("", ""),
        ("f", "MY======"),
        ("fo", "MZXQ===="),
        ("foo", "MZXW6==="),
        ("foob", "MZXW6YQ="),
        ("fooba", "MZXW6YTB"),
        ("foobar", "MZXW6YTBOI======"),
    ];
    for (input, expected) in cases {
        assert_eq!(encode(input.as_bytes(), true, false), expected);
        assert_eq!(decode(expected).unwrap().as_slice(), input.as_bytes());
    }
}

#[test]
fn supports_unpadded_and_lowercase_output() {
    let encoded = encode(b"sqlite backup", false, true);
    assert!(!encoded.contains('='));
    assert_eq!(encoded, encoded.to_ascii_lowercase());
    assert_eq!(decode(&encoded).unwrap(), b"sqlite backup".to_vec());
}

#[test]
fn rejects_invalid_symbols() {
    let error = decode("MZ$").unwrap_err();
    match error {
        B32Error::InvalidSymbol { byte, index } => {
            assert_eq!(byte, b'$');
            assert_eq!(index, 2);
        }
        other => panic!("unexpected error: {other}"),
    }
}

#[test]
fn rejects_bad_padding() {
    assert!(matches!(decode("MY==="), Err(B32Error::InvalidPadding { .. })));
    assert!(matches!(decode("M=Y====="), Err(B32Error::InvalidPadding { .. })));
    assert_eq!(decode("MY======").unwrap(), b"f".to_vec());
}

#[test]
fn rejects_non_zero_trailing_bits() {
    assert!(matches!(decode("MZ"), Err(B32Error::NonZeroTrailingBits { bits: 2 })));
}

#[test]
fn round_trips_arbitrary_bytes() {
    let mut data = Vec::new();
    for value in 0u16..=255 {
        data.push(value as u8);
    }
    for padding in [true, false] {
        let encoded = encode(&data, padding, false);
        assert_eq!(decode(&encoded).unwrap(), data);
    }
}
