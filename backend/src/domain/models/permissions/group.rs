use super::slug::{
    APIKEY_CREATE, APIKEY_DELETE, APIKEY_LIST, APIKEY_ROTATE, APIKEY_UPDATE, PERMISSION_LIST,
    ROLE_CREATE, ROLE_DELETE, ROLE_GRANT, ROLE_LIST, ROLE_UPDATE, USER_CREATE, USER_DELETE,
    USER_GET, USER_LIST, USER_RESET_PASSWORD, USER_UPDATE,
};

pub const USER_GROUP: &[&str] = &[
    USER_CREATE,
    USER_DELETE,
    USER_GET,
    USER_LIST,
    USER_RESET_PASSWORD,
    USER_UPDATE,
];

pub const ROLE_GROUP: &[&str] = &[ROLE_CREATE, ROLE_DELETE, ROLE_GRANT, ROLE_LIST, ROLE_UPDATE];

pub const PERMISSION_GROUP: &[&str] = &[PERMISSION_LIST];

pub const APIKEY_GROUP: &[&str] = &[
    APIKEY_CREATE,
    APIKEY_DELETE,
    APIKEY_LIST,
    APIKEY_ROTATE,
    APIKEY_UPDATE,
];

/// Resource keys, display labels, and ordered slugs for the compiled catalog.
pub const PERMISSION_GROUPS: &[(&str, &str, &[&str])] = &[
    ("user", "User", USER_GROUP),
    ("role", "Role", ROLE_GROUP),
    ("permission", "Permission", PERMISSION_GROUP),
    ("apikey", "API key", APIKEY_GROUP),
];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn each_group_matches_its_resource_and_has_unique_slugs() {
        let mut slugs = HashSet::new();
        for &(resource, _, group) in PERMISSION_GROUPS {
            for &slug in group {
                assert_eq!(
                    slug.split_once(':').map(|(prefix, _)| prefix),
                    Some(resource)
                );
                assert!(slugs.insert(slug), "duplicate permission slug {slug}");
            }
        }
    }
}
