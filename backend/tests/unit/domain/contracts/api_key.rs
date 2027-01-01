use backend::domain::contracts::repository::api_key::ApiKeyAuth;
use chrono::{Duration, Utc};

fn auth() -> ApiKeyAuth {
    ApiKeyAuth {
        api_key_id: 1,
        key_is_active: true,
        user_id: 2,
        user_name: "Ada".into(),
        user_is_active: true,
        suspended_until: None,
        role_id: 3,
        role_name: "Admin".into(),
        username: Some("ada".into()),
        email: Some("ada@example.test".into()),
    }
}

#[test]
fn a_key_is_usable_only_when_key_and_owner_are_active_and_unsuspended() {
    let now = Utc::now();
    assert!(auth().is_usable(now));
    let mut value = auth();
    value.key_is_active = false;
    assert!(!value.is_usable(now));
    let mut value = auth();
    value.user_is_active = false;
    assert!(!value.is_usable(now));
    let mut value = auth();
    value.suspended_until = Some(now + Duration::seconds(30));
    assert!(!value.is_usable(now));
    let mut value = auth();
    value.suspended_until = Some(now - Duration::seconds(30));
    assert!(value.is_usable(now));
}

#[test]
fn claims_project_the_live_owner_identity() {
    let claims = auth().claims();
    assert_eq!(claims.user_id, 2);
    assert_eq!(claims.role_name, "Admin");
    assert_eq!(claims.username.as_deref(), Some("ada"));
}
