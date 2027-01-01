use axum::{
    Router,
    body::{Body, to_bytes},
    http::{HeaderMap, Method, Request, StatusCode, header::CONTENT_TYPE},
};
use serde_json::Value;
use tower::ServiceExt;

pub struct HttpResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    pub body: Value,
}

pub async fn send(
    router: &Router,
    method: Method,
    uri: &str,
    headers: &[(&str, &str)],
    body: Option<Value>,
) -> HttpResponse {
    let mut builder = Request::builder().method(method).uri(uri);
    if body.is_some() {
        builder = builder.header(CONTENT_TYPE, "application/json");
    }
    for (name, value) in headers {
        builder = builder.header(*name, *value);
    }
    let body = match body {
        Some(value) => Body::from(serde_json::to_vec(&value).unwrap()),
        None => Body::empty(),
    };
    let response = router
        .clone()
        .oneshot(builder.body(body).unwrap())
        .await
        .expect("router request failed");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = to_bytes(response.into_body(), 2 * 1024 * 1024)
        .await
        .expect("could not read response body");
    let body = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    HttpResponse {
        status,
        headers,
        body,
    }
}

#[derive(Clone, Debug)]
pub struct AuthSession {
    pub access_token: String,
    pub refresh_token: String,
    pub user_id: i64,
}

pub async fn sign_in(router: &Router, username: &str, password: &str) -> AuthSession {
    let response = send(
        router,
        Method::POST,
        "/v1/auth/sign-in",
        &[],
        Some(serde_json::json!({ "username": username, "password": password })),
    )
    .await;
    assert_eq!(
        response.status,
        StatusCode::OK,
        "sign-in failed: {}",
        response.body
    );
    AuthSession {
        access_token: response.body["access_token"]
            .as_str()
            .expect("sign-in response should contain access_token")
            .to_owned(),
        refresh_token: response.body["refresh_token"]
            .as_str()
            .expect("sign-in response should contain refresh_token")
            .to_owned(),
        user_id: response.body["user"]["id"]
            .as_i64()
            .expect("sign-in response should contain user id"),
    }
}

pub fn bearer(token: &str) -> String {
    format!("Bearer {token}")
}
