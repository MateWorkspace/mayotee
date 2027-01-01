use axum::http::{Method, StatusCode};

use crate::support::{http, runtime};

#[tokio::test]
async fn real_wiring_serves_the_openapi_document_without_connecting_optional_services() {
    let context = runtime::begin().await;
    assert!(context.env().s3_uri.is_empty());
    assert!(context.env().smtp_relays.is_empty());
    let response = http::send(&context.router, Method::GET, "/v1/openapi.json", &[], None).await;
    assert_eq!(response.status, StatusCode::OK);
    assert!(response.body["paths"].as_object().unwrap().len() >= 20);
    assert!(response.body["paths"]["/v1/auth/sign-in"].is_object());
}
