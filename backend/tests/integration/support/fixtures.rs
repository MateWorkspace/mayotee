use backend::{
    domain::{
        contracts::utility::Password,
        models::{entity::User, permissions::PERMISSION_GROUPS},
    },
    infrastructure::utility::BcryptPassword,
};
use sqlx::PgPool;

pub const ADMIN_USERNAME: &str = "integration_admin";
pub const ADMIN_PASSWORD: &str = "AdminPass1!";
pub const ADMIN_EMAIL: &str = "integration_admin@example.test";
pub const MEMBER_USERNAME: &str = "integration_member";
pub const MEMBER_PASSWORD: &str = "MemberPass1!";
pub const MEMBER_EMAIL: &str = "integration_member@example.test";

#[derive(Clone, Debug)]
pub struct SeededUser {
    pub user_id: i64,
    pub role_id: i64,
    pub username: String,
    pub password: String,
    pub email: String,
}

pub async fn seed_role(pool: &PgPool, slug: &str, name: &str, is_default: bool) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO roles (slug, name, description, is_default) \
         VALUES ($1, $2, '', $3) RETURNING id",
    )
    .bind(slug)
    .bind(name)
    .bind(is_default)
    .fetch_one(pool)
    .await
    .expect("could not seed role")
}

pub async fn seed_permission(pool: &PgPool, slug: &str) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO permissions (slug, name, description) VALUES ($1, $1, '') \
         ON CONFLICT (slug) DO UPDATE SET name = EXCLUDED.name RETURNING id",
    )
    .bind(slug)
    .fetch_one(pool)
    .await
    .expect("could not seed permission")
}

pub async fn grant_permission(pool: &PgPool, role_id: i64, permission_id: i64) {
    sqlx::query(
        "INSERT INTO role_permission (role_id, permission_id) VALUES ($1, $2) \
         ON CONFLICT (role_id, permission_id) DO NOTHING",
    )
    .bind(role_id)
    .bind(permission_id)
    .execute(pool)
    .await
    .expect("could not grant permission");
}

pub async fn seed_user(pool: &PgPool, role_id: i64, name: &str, is_active: bool) -> i64 {
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO users (role_id, name, bio, is_active) \
         VALUES ($1, $2, 'integration user', $3) RETURNING id",
    )
    .bind(role_id)
    .bind(name)
    .bind(is_active)
    .fetch_one(pool)
    .await
    .expect("could not seed user")
}

pub async fn seed_credentials(
    pool: &PgPool,
    user_id: i64,
    username: &str,
    password: &str,
    email: &str,
    is_verified: bool,
) -> i64 {
    let hash = BcryptPassword::new(4)
        .hash(password)
        .expect("could not hash seed password");
    sqlx::query_scalar::<_, i64>(
        "INSERT INTO base_auths \
         (user_id, username, password_hash, email, is_email_verified) \
         VALUES ($1, $2, $3, $4, $5) RETURNING id",
    )
    .bind(user_id)
    .bind(username)
    .bind(hash)
    .bind(email)
    .bind(is_verified)
    .fetch_one(pool)
    .await
    .expect("could not seed credentials")
}

pub async fn seed_admin(pool: &PgPool) -> SeededUser {
    let role_id = seed_role(pool, "admin", "Administrator", true).await;
    for &(_, _, slugs) in PERMISSION_GROUPS {
        for &slug in slugs {
            let permission_id = seed_permission(pool, slug).await;
            grant_permission(pool, role_id, permission_id).await;
        }
    }
    let user_id = seed_user(pool, role_id, "Ada Admin", true).await;
    seed_credentials(
        pool,
        user_id,
        ADMIN_USERNAME,
        ADMIN_PASSWORD,
        ADMIN_EMAIL,
        true,
    )
    .await;
    SeededUser {
        user_id,
        role_id,
        username: ADMIN_USERNAME.into(),
        password: ADMIN_PASSWORD.into(),
        email: ADMIN_EMAIL.into(),
    }
}

pub async fn seed_member(pool: &PgPool) -> SeededUser {
    let role_id = seed_role(pool, "member", "Member", false).await;
    let user_id = seed_user(pool, role_id, "Mia Member", true).await;
    seed_credentials(
        pool,
        user_id,
        MEMBER_USERNAME,
        MEMBER_PASSWORD,
        MEMBER_EMAIL,
        true,
    )
    .await;
    SeededUser {
        user_id,
        role_id,
        username: MEMBER_USERNAME.into(),
        password: MEMBER_PASSWORD.into(),
        email: MEMBER_EMAIL.into(),
    }
}

pub fn user_model(id: i64, role_id: i64, name: &str) -> User {
    User {
        id,
        role_id,
        name: name.to_owned(),
        bio: "integration user".into(),
        avatar_path: None,
        is_active: true,
        suspended_until: None,
        created_at: chrono::Utc::now(),
        updated_at: None,
        created_by: None,
        updated_by: None,
    }
}

pub fn test_context() -> backend::domain::models::AppContext {
    backend::domain::models::AppContext {
        actor: Some("integration".into()),
        request_id: None,
        trace_id: uuid::Uuid::new_v4(),
        access: None,
        permissions: Vec::new(),
    }
}

pub fn all_permissions() -> Vec<backend::domain::models::Permission> {
    let mut id = 0_i64;
    PERMISSION_GROUPS
        .iter()
        .flat_map(|&(_, _, slugs)| slugs.iter())
        .map(|slug| {
            id += 1;
            backend::domain::models::Permission {
                id,
                slug: (*slug).to_owned(),
                name: (*slug).to_owned(),
                description: String::new(),
                created_at: chrono::Utc::now(),
            }
        })
        .collect()
}

pub fn user_context(
    seeded: &SeededUser,
    role_name: &str,
    permissions: Vec<backend::domain::models::Permission>,
) -> backend::domain::models::AppContext {
    use backend::domain::models::{AccessClaims, AppContext};
    AppContext {
        actor: Some("Ada Admin".into()),
        request_id: None,
        trace_id: uuid::Uuid::new_v4(),
        access: Some(AccessClaims {
            user_id: seeded.user_id,
            role_id: seeded.role_id,
            name: "Ada Admin".into(),
            role_name: role_name.into(),
            username: Some(seeded.username.clone()),
            email: Some(seeded.email.clone()),
        }),
        permissions,
    }
}

pub fn admin_context(seeded: &SeededUser) -> backend::domain::models::AppContext {
    user_context(seeded, "Administrator", all_permissions())
}
