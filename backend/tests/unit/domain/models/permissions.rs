use backend::domain::models::permissions::group::PERMISSION_GROUPS;
use std::collections::HashSet;

#[test]
fn catalog_groups_are_unique_and_scoped_to_their_resource() {
    let mut seen = HashSet::new();
    for &(resource, _, slugs) in PERMISSION_GROUPS {
        assert!(!slugs.is_empty());
        for &slug in slugs {
            assert_eq!(
                slug.split_once(':').map(|(prefix, _)| prefix),
                Some(resource)
            );
            assert!(seen.insert(slug), "duplicate slug {slug}");
        }
    }
}
