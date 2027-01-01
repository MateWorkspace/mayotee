use backend::domain::{
    contracts::utility::Token,
    models::{AccessClaims, RefreshClaims, TokenError},
};
use backend::infrastructure::utility::JwtToken;
use jsonwebtoken::{EncodingKey, Header, encode};
use serde::Serialize;
use std::time::Duration;

fn adapter(secret: &str, access: Duration, refresh: Duration) -> JwtToken {
    JwtToken::new(secret.into(), access, refresh)
}

#[test]
fn access_and_refresh_tokens_round_trip_and_do_not_cross_validate() {
    let token = adapter("secret", Duration::from_secs(60), Duration::from_secs(120));
    let claims = AccessClaims {
        user_id: 1,
        role_id: 2,
        name: "Ada".into(),
        role_name: "Admin".into(),
        username: Some("ada".into()),
        email: None,
    };
    let access = token.generate_access(&claims).unwrap();
    assert_eq!(token.validate_access(&access).unwrap(), claims);
    assert_eq!(token.validate_refresh(&access), Err(TokenError::Invalid));
    let refresh = token
        .generate_refresh(&RefreshClaims {
            user_id: 1,
            role_id: 2,
        })
        .unwrap();
    assert_eq!(token.validate_refresh(&refresh).unwrap().user_id, 1);
    assert_eq!(token.validate_access(&refresh), Err(TokenError::Invalid));
    assert_eq!(
        adapter("other", Duration::from_secs(60), Duration::from_secs(120))
            .validate_access(&access),
        Err(TokenError::Invalid)
    );
}

#[test]
fn invalid_ids_empty_secret_and_zero_lifetimes_are_rejected() {
    let token = adapter("secret", Duration::from_secs(60), Duration::from_secs(120));
    let bad = AccessClaims {
        user_id: 0,
        role_id: 2,
        name: "Ada".into(),
        role_name: "Admin".into(),
        username: None,
        email: None,
    };
    assert_eq!(token.generate_access(&bad), Err(TokenError::BadArgs));
    assert_eq!(
        token.generate_refresh(&RefreshClaims {
            user_id: 1,
            role_id: 0
        }),
        Err(TokenError::BadArgs)
    );
    assert_eq!(
        adapter("secret", Duration::from_secs(1), Duration::ZERO).generate_refresh(
            &RefreshClaims {
                user_id: 1,
                role_id: 2
            }
        ),
        Err(TokenError::Failed)
    );
    assert_eq!(
        adapter("", Duration::from_secs(1), Duration::from_secs(1)).generate_access(
            &AccessClaims {
                user_id: 1,
                role_id: 2,
                name: "Ada".into(),
                role_name: "Admin".into(),
                username: None,
                email: None
            }
        ),
        Err(TokenError::Failed)
    );
}

#[derive(Serialize)]
struct ExpiredPayload {
    user_id: i64,
    role_id: i64,
    name: String,
    role_name: String,
    username: Option<String>,
    email: Option<String>,
    token_type: String,
    sub: String,
    iat: u64,
    nbf: u64,
    exp: u64,
}

#[test]
fn an_expired_access_token_is_classified_separately() {
    let token = adapter("secret", Duration::from_secs(60), Duration::from_secs(120));
    let payload = ExpiredPayload {
        user_id: 1,
        role_id: 2,
        name: "Ada".into(),
        role_name: "Admin".into(),
        username: None,
        email: None,
        token_type: "access".into(),
        sub: "1".into(),
        iat: 1,
        nbf: 1,
        exp: 2,
    };
    let expired = encode(
        &Header::new(jsonwebtoken::Algorithm::HS256),
        &payload,
        &EncodingKey::from_secret(b"secret"),
    )
    .unwrap();
    assert_eq!(token.validate_access(&expired), Err(TokenError::Expired));
}
