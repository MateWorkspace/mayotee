use backend::domain::models::{
    ApiKeyError, EmailVerificationError, PasswordError, PasswordResetError, RepositoryError,
    StorageError, TokenError, UsecaseError, ValidatorError,
};

#[test]
fn diagnostic_codes_are_stable_and_conversions_preserve_classification() {
    assert_eq!(ApiKeyError::HashFailed.code(), "API_KEY_HASH_FAILED");
    assert_eq!(PasswordError::Mismatch.code(), "PASSWORD_MISMATCH");
    assert_eq!(TokenError::Expired.code(), "TOKEN_EXPIRED");
    assert_eq!(StorageError::NotConfigured.code(), "STORAGE_NOT_CONFIGURED");
    assert_eq!(
        ValidatorError::EmailOtpFormatInvalid.code(),
        "EMAIL_OTP_FORMAT_INVALID"
    );
    assert_eq!(RepositoryError::ApiKeyNotFound.code(), "API_KEY_NOT_FOUND");
    assert_eq!(
        EmailVerificationError::AttemptsExceeded.code(),
        "EMAIL_OTP_ATTEMPTS_EXCEEDED"
    );
    assert_eq!(
        PasswordResetError::NotVerified.code(),
        "PASSWORD_RESET_NOT_VERIFIED"
    );

    let cases = [
        UsecaseError::from(ValidatorError::PasswordTooShort),
        UsecaseError::from(RepositoryError::UserNotFound),
        UsecaseError::from(PasswordError::Mismatch),
        UsecaseError::from(TokenError::Invalid),
        UsecaseError::from(ApiKeyError::GenerationFailed),
        UsecaseError::from(EmailVerificationError::Expired),
        UsecaseError::from(PasswordResetError::Expired),
        UsecaseError::from(StorageError::PresignFailed),
    ];
    assert_eq!(cases[0].code(), "AUTH_PASSWORD_TOO_SHORT");
    assert_eq!(cases[1].code(), "USER_NOT_FOUND");
    assert_eq!(cases[2].code(), "PASSWORD_MISMATCH");
    assert_eq!(cases[3].code(), "TOKEN_INVALID");
    assert_eq!(cases[4].code(), "API_KEY_GENERATION_FAILED");
    assert_eq!(cases[5].code(), "EMAIL_OTP_EXPIRED");
    assert_eq!(cases[6].code(), "PASSWORD_RESET_EXPIRED");
    assert_eq!(cases[7].code(), "STORAGE_PRESIGN_FAILED");
    assert_eq!(UsecaseError::Forbidden.code(), "FORBIDDEN");
    assert_eq!(
        UsecaseError::Unauthorized.to_string(),
        "the request is not authenticated"
    );
}
