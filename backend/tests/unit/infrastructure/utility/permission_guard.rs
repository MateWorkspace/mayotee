use crate::mock::support::fixtures::{authenticated_context, permission};
use backend::domain::{contracts::utility::PermissionGuard, models::Permission};
use backend::infrastructure::utility::ContextPermission;

#[test]
fn every_required_permission_must_be_present_by_slug() {
    let guard = ContextPermission::new();
    let context = authenticated_context(&["user:get", "user:list"]);
    let required = [permission(1, "user:get"), permission(2, "user:list")];
    assert!(guard.check(&context, &required));
    assert!(!guard.check(&context, &[permission(1, "user:delete")]));
    assert!(guard.check(&context, &[]));
    assert!(guard.check_slugs(&context, &["user:get"]));
    assert!(!guard.check_slugs(&context, &["user:delete"]));
}
