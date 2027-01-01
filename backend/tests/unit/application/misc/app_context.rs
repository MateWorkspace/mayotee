use crate::mock::{
    infrastructure::utility::context::MockContextFactory, support::fixtures::claims,
};
use backend::{
    application::misc::AppContextCreator,
    domain::{contracts::utility::ContextFactory, usecases::misc::CreateAppContext},
};
use std::sync::Arc;
use uuid::Uuid;

#[tokio::test]
async fn constructors_apply_actor_conventions_and_preserve_claims_and_permissions() {
    let factory = MockContextFactory::new();
    let creator = AppContextCreator::new(Arc::new(factory.clone()));
    let request_id = Uuid::from_u128(5);
    let open = creator.create_open(Some(request_id)).await.unwrap();
    assert_eq!(open.actor.as_deref(), Some("open"));
    assert!(open.access.is_none());
    assert!(open.permissions.is_empty());
    let system = creator.create_system(Some(request_id)).await.unwrap();
    assert_eq!(system.actor.as_deref(), Some("system"));
    let access = claims(1, 2);
    let authenticated = creator
        .create_authenticated(
            access,
            Some(request_id),
            Some(vec![crate::mock::support::fixtures::permission(
                1,
                "user:list",
            )]),
        )
        .await
        .unwrap();
    assert_eq!(authenticated.actor.as_deref(), Some("Ada"));
    assert_eq!(authenticated.access.as_ref().unwrap().user_id, 1);
    assert_eq!(authenticated.permissions.len(), 1);
    assert_eq!(factory.calls(), 3);
}
