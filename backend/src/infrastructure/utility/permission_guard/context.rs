use crate::domain::{
    contracts::utility::permission_guard::PermissionGuard,
    models::{AppContext, Permission},
};

/// Authorizes required permissions against the list already attached to the context.
#[derive(Clone, Copy, Debug, Default)]
pub struct ContextPermission;

impl ContextPermission {
    pub const fn new() -> Self {
        Self
    }
}

impl PermissionGuard for ContextPermission {
    fn check(&self, context: &AppContext, permissions: &[Permission]) -> bool {
        permissions.iter().all(|required| {
            context
                .permissions
                .iter()
                .any(|granted| granted.slug == required.slug)
        })
    }

    fn check_slugs(&self, context: &AppContext, required: &[&str]) -> bool {
        required.iter().all(|required| {
            context
                .permissions
                .iter()
                .any(|granted| granted.slug == *required)
        })
    }
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;

    use super::*;

    fn permission(slug: &str) -> Permission {
        Permission {
            id: 1,
            slug: slug.to_owned(),
            name: slug.to_owned(),
            description: String::new(),
            created_at: DateTime::UNIX_EPOCH,
        }
    }

    fn context() -> AppContext {
        AppContext {
            actor: None,
            request_id: None,
            trace_id: uuid::Uuid::nil(),
            access: None,
            permissions: vec![permission("user:get"), permission("user:list")],
        }
    }

    #[test]
    fn requires_every_permission_to_be_present() {
        let checker = ContextPermission::new();
        let context = context();

        assert!(checker.check(&context, &[permission("user:get")]));
        assert!(checker.check(&context, &[permission("user:get"), permission("user:list")]));
        assert!(!checker.check(
            &context,
            &[permission("user:get"), permission("user:delete")]
        ));
        assert!(checker.check(&context, &[]));
    }
}
