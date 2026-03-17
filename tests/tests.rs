use rlp_rs::{Rlp, decode, encode};

#[test]
fn test_basic() {
    // single byte
    let input = Rlp::Bytes(vec![0x7f]);
    assert_eq!(encode(&input), vec![0x7f]);
    assert_eq!(decode(&[0x7f]).unwrap().0, input);

    // empty string
    let input = Rlp::Bytes(vec![]);
    assert_eq!(encode(&input), vec![0x80]);

    // short string
    let input = Rlp::Bytes(b"dog".to_vec());
    let enc = encode(&input);
    assert_eq!(enc, vec![0x83, b'd', b'o', b'g']);
    assert_eq!(decode(&enc).unwrap().0, input);

    // long string
    let data = vec![b'a'; 60];
    let input = Rlp::Bytes(data.clone());
    let enc = encode(&input);
    assert_eq!(decode(&enc).unwrap().0, input);

    // empty list
    let input = Rlp::List(vec![]);
    assert_eq!(encode(&input), vec![0xc0]);
}

#[test]
fn test_false_boolean() {
    let input = Rlp::Bytes(vec![]); // false = empty
    let encoded = encode(&input);
    assert_eq!(encoded, vec![0x80]);
}

#[test]
fn test_short_string() {
    let input = Rlp::Bytes(b"dog".to_vec());
    let encoded = encode(&input);
    assert_eq!(encoded, vec![0x83, b'd', b'o', b'g']);

    let (decoded, _) = decode(&encoded).unwrap();
    assert_eq!(decoded, input);
}

#[test]
fn test_long_string() {
    let data = vec![b'a'; 60];
    let input = Rlp::Bytes(data.clone());
    let encoded = encode(&input);

    assert_eq!(encoded[0], 0xb8);
    assert_eq!(encoded[1], 60);

    let (decoded, _) = decode(&encoded).unwrap();
    assert_eq!(decoded, input);
}

#[test]
fn test_empty_list() {
    let input = Rlp::List(vec![]);
    let encoded = encode(&input);
    assert_eq!(encoded, vec![0xc0]);
}

#[test]
fn test_nested_list() {
    let input = Rlp::List(vec![
        Rlp::Bytes(b"cat".to_vec()),
        Rlp::Bytes(b"dog".to_vec()),
    ]);

    let encoded = encode(&input);
    assert_eq!(
        encoded,
        vec![0xc8, 0x83, b'c', b'a', b't', 0x83, b'd', b'o', b'g']
    );
}

#[test]
fn test_multiple_decoding_cases() {
    // single byte
    let (d1, _) = decode(&[0x05]).unwrap();
    assert_eq!(d1, Rlp::Bytes(vec![0x05]));

    // short string
    let (d2, _) = decode(&[0x83, b'c', b'a', b't']).unwrap();
    assert_eq!(d2, Rlp::Bytes(b"cat".to_vec()));

    // long string
    let mut long = vec![0xb8, 60];
    long.extend(vec![b'a'; 60]);
    let (d3, _) = decode(&long).unwrap();
    assert_eq!(d3, Rlp::Bytes(vec![b'a'; 60]));
}
