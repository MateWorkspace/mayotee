use backend::domain::usecases::auth::SessionUser;

#[test]
fn session_user_projects_access_claims() {
    let user = SessionUser {
        id: 4,
        name: "Ada".into(),
        role_id: 7,
        role_name: "Admin".into(),
        username: Some("ada".into()),
        email: None,
    };
    let claims = user.claims();
    assert_eq!(claims.user_id, 4);
    assert_eq!(claims.role_id, 7);
    assert_eq!(claims.name, "Ada");
    assert_eq!(claims.role_name, "Admin");
    assert_eq!(claims.username.as_deref(), Some("ada"));
    assert!(claims.email.is_none());
}
