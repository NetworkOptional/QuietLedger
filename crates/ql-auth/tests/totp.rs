use ql_auth::totp::{
    code, decode_secret, encode_secret, generate_secret, provisioning_uri, verify, SECRET_BYTES,
};

// RFC 6238 appendix B, SHA-1, truncated to six digits.
const RFC: &[u8] = b"12345678901234567890";

#[test]
fn matches_the_rfc_vectors() {
    assert_eq!(code(RFC, 59), "287082");
    assert_eq!(code(RFC, 1_111_111_109), "081804");
    assert_eq!(code(RFC, 1_234_567_890), "005924");
    assert_eq!(code(RFC, 2_000_000_000), "279037");
}

#[test]
fn allows_one_step_of_drift_only() {
    let now = 1_234_567_890;
    assert!(verify(RFC, &code(RFC, now - 30), now));
    assert!(verify(RFC, &code(RFC, now + 30), now));
    assert!(!verify(RFC, &code(RFC, now - 60), now));
    assert!(verify(RFC, "005 924", now));
    assert!(!verify(RFC, "00592", now));
    assert!(!verify(RFC, "abcdef", now));
}

#[test]
fn secrets_round_trip_through_base32() {
    let s = generate_secret();
    assert_eq!(s.len(), SECRET_BYTES);
    let typed = encode_secret(&s).to_lowercase();
    assert_eq!(decode_secret(&typed).unwrap(), s);
    assert_eq!(decode_secret("not base32 1"), None);
    let uri = provisioning_uri(&s, "Dennis Laptop");
    assert!(uri.starts_with("otpauth://totp/QuietLedger%3ADennis%20Laptop?secret="));
}
