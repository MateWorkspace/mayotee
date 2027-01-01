use std::{sync::Arc, time::Duration};

use crate::domain::{
    contracts::{
        caching::{Cache, CacheFuture, CacheKind, PermissionListCache},
        utility::Logger,
    },
    models::{AppContext, logger::Meta},
};

use super::namespace::CacheNamespace;

/// Wraps any cache backend to store permission-slug lists per role.
///
/// Serialization or backend failures are logged and treated as a miss so the
/// repository query remains the source of truth.
pub struct CachedPermissionList {
    cache: Arc<dyn Cache>,
    logger: Arc<dyn Logger>,
    ttl: Duration,
    namespace: CacheNamespace,
}

impl CachedPermissionList {
    pub fn new(
        cache: Arc<dyn Cache>,
        logger: Arc<dyn Logger>,
        ttl: Duration,
        namespace: impl Into<String>,
    ) -> Self {
        Self {
            cache,
            logger,
            ttl,
            namespace: CacheNamespace::new(namespace, "permission_list"),
        }
    }

    fn key(&self, generation: u64, role_slug: &str) -> String {
        self.namespace.text_key(generation, "slug", role_slug)
    }

    fn warn(&self, context: &AppContext, tag: &str, message: &str) {
        let meta = Meta::from([("ttl_secs".into(), self.ttl.as_secs().into())]);
        self.logger.warn(context, tag, message, Some(&meta));
    }
}

impl PermissionListCache for CachedPermissionList {
    fn get<'a>(
        &'a self,
        context: &'a AppContext,
        role_slug: &'a str,
    ) -> CacheFuture<'a, Option<Vec<String>>> {
        let key = self.key(self.namespace.generation(), role_slug);
        Box::pin(async move {
            let value = self.cache.get(context, &key).await?;
            match serde_json::from_slice::<Vec<String>>(&value) {
                Ok(permissions) => Some(permissions),
                Err(_) => {
                    self.warn(
                        context,
                        "cache/permission_list/get",
                        "cached permission list could not be decoded and was ignored",
                    );
                    None
                }
            }
        })
    }

    fn set<'a>(
        &'a self,
        context: &'a AppContext,
        role_slug: &'a str,
        permissions: &'a [String],
    ) -> CacheFuture<'a, ()> {
        let key = self.key(self.namespace.generation(), role_slug);
        let encoded = serde_json::to_vec(permissions).ok();
        Box::pin(async move {
            let Some(value) = encoded else {
                self.warn(
                    context,
                    "cache/permission_list/set",
                    "permission list could not be encoded for caching",
                );
                return;
            };

            self.cache.set(context, &key, CacheKind::List, value).await;
        })
    }

    fn invalidate<'a>(&'a self, _context: &'a AppContext) -> CacheFuture<'a, ()> {
        Box::pin(async move {
            self.namespace.invalidate();
        })
    }
}
