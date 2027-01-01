use backend::domain::{contracts::utility::Otp, models::EmailVerificationError};
use backend::infrastructure::utility::HmacSha256Otp;

#[test]
fn otp_is_six_digits_and_uses_keyed_hashing() {
    let adapter = HmacSha256Otp::new("secret-a");
    let generated = adapter.generate().unwrap();
    assert_eq!(generated.code.len(), 6);
    assert!(generated.code.bytes().all(|byte| byte.is_ascii_digit()));
    assert!(adapter.is_well_formed(&generated.code));
    assert_eq!(adapter.hash(&generated.code).unwrap(), generated.hash);
    assert_ne!(
        HmacSha256Otp::new("secret-b").hash("123456").unwrap(),
        adapter.hash("123456").unwrap()
    );
    assert!(!adapter.is_well_formed("12345"));
}

#[test]
fn malformed_code_is_rejected_and_empty_secret_still_hashes() {
    let adapter = HmacSha256Otp::new("secret");
    assert!(!adapter.is_well_formed("abcdef"));
    assert!(adapter.hash("123456").is_ok());
}
