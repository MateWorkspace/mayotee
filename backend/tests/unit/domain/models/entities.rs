use crate::mock::support::fixtures::{api_key, base_auth, email_verification, password_reset};

#[test]
fn credential_debug_output_never_contains_secrets() {
    let auth = format!("{:?}", base_auth(1, 2));
    assert!(!auth.contains("hash"));
    let key = format!("{:?}", api_key(1, 2, "digest-secret"));
    assert!(!key.contains("digest-secret"));
    let email = format!("{:?}", email_verification(1, 2, "email-session"));
    assert!(!email.contains("otp-hash"));
    let reset = format!("{:?}", password_reset(1, 2, "reset-session"));
    assert!(!reset.contains("otp-hash"));
}
