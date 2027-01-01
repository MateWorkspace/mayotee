use std::sync::atomic::{AtomicU64, Ordering};

/// Versioned cache keys and invalidation state for one repository namespace.
///
/// A successful write advances the generation, making earlier keys unreachable
/// without a scan; their entries expire through the adapter TTL and capacity
/// policy. Invalidation is process-local, so a multi-instance deployment relies on
/// the TTL to bound staleness.
pub(crate) struct CacheNamespace {
    prefix: String,
    entity: &'static str,
    generation: AtomicU64,
}

impl CacheNamespace {
    pub(crate) fn new(prefix: impl Into<String>, entity: &'static str) -> Self {
        Self {
            prefix: prefix.into(),
            entity,
            generation: AtomicU64::new(0),
        }
    }

    pub(crate) fn generation(&self) -> u64 {
        self.generation.load(Ordering::Acquire)
    }

    pub(crate) fn text_key(&self, generation: u64, kind: &str, value: &str) -> String {
        format!(
            "{}:{}:g{}:{}:{}",
            self.prefix, self.entity, generation, kind, value
        )
    }

    pub(crate) fn invalidate(&self) {
        self.generation.fetch_add(1, Ordering::AcqRel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalidation_advances_generation() {
        let namespace = CacheNamespace::new("mayotee:v1", "permission_list");
        let before = namespace.generation();

        namespace.invalidate();

        assert_eq!(namespace.generation(), before + 1);
    }

    #[test]
    fn keys_are_scoped_by_entity_and_generation() {
        let namespace = CacheNamespace::new("mayotee:v1", "permission_list");
        let key = namespace.text_key(1, "slug", "admin");
        let other = namespace.text_key(2, "slug", "admin");

        assert!(key.contains("permission_list"));
        assert!(key.contains("admin"));
        assert_ne!(key, other);
    }
}
