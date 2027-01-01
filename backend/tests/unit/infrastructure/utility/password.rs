use backend::domain::{contracts::utility::Password, models::PasswordError};
use backend::infrastructure::utility::BcryptPassword;

#[test]
fn bcrypt_hashes_compares_and_never_truncates_long_passwords() {
    let adapter = BcryptPassword::new(4);
    let hash = adapter.hash("Aaaaaaa1!").unwrap();
    assert_ne!(hash, "Aaaaaaa1!");
    assert!(adapter.compare(&hash, "Aaaaaaa1!").is_ok());
    assert_eq!(
        adapter.compare(&hash, "wrong"),
        Err(PasswordError::Mismatch)
    );
    assert_eq!(
        adapter.compare("not-a-hash", "Aaaaaaa1!"),
        Err(PasswordError::CompareFailed)
    );
    let long = "a".repeat(73);
    assert_eq!(adapter.hash(&long), Err(PasswordError::HashFailed));
    assert_eq!(
        adapter.compare(&hash, &long),
        Err(PasswordError::CompareFailed)
    );
    assert!(BcryptPassword::new(999).hash("Aaaaaaa1!").is_ok());
}
