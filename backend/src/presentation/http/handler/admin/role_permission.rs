use std::sync::Arc;

use axum::{
    Json,
    extract::{
        Path, State,
        rejection::{JsonRejection, PathRejection},
    },
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    middleware::RequestContext,
    request::{
        admin::role_permission::{GrantPermissionRequest, RolePermissionPath},
        path::IdPath,
    },
    response::{
        admin::role_permission::PermissionSlugListResponse,
        error::{ApiError, ErrorResponse},
    },
};

use super::role_permission_err::{
    get_role_permissions_error, grant_permission_error, revoke_permission_error,
};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(get_role_permissions))
        .routes(routes!(grant_permission))
        .routes(routes!(revoke_permission))
}

#[utoipa::path(
    get,
    path = "/v1/roles/{id}/permissions",
    tag = "Roles",
    operation_id = "getRolePermissions",
    summary = "List the permission slugs granted to a role",
    description = "Requires `role:list`. Error codes: PERMISSION_DENIED, \
                   ROLE_PERMISSIONS_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The role's permission slugs", body = PermissionSlugListResponse),
        (status = 403, description = "The caller lacks role:list", body = ErrorResponse),
        (status = 500, description = "The grants could not be read", body = ErrorResponse)
    )
)]
async fn get_role_permissions(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    let slugs = dependencies
        .manage_role_permission
        .get_role_permissions(&context, path.id)
        .await
        .map_err(get_role_permissions_error)?;

    Ok(Json(PermissionSlugListResponse { data: slugs }))
}

#[utoipa::path(
    post,
    path = "/v1/roles/{id}/permissions",
    tag = "Roles",
    operation_id = "grantRolePermission",
    summary = "Grant one permission to a role",
    description = "Requires `role:grant`. Error codes: PERMISSION_DENIED, \
                   PERMISSION_ALREADY_GRANTED, ROLE_NOT_FOUND, PERMISSION_NOT_FOUND, \
                   PERMISSION_GRANT_FAILED.",
    params(IdPath),
    request_body = GrantPermissionRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The grant was added"),
        (status = 403, description = "The caller lacks role:grant", body = ErrorResponse),
        (status = 404, description = "The role or permission does not exist", body = ErrorResponse),
        (status = 409, description = "The permission is already granted", body = ErrorResponse),
        (status = 500, description = "The grant could not be added", body = ErrorResponse)
    )
)]
async fn grant_permission(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<GrantPermissionRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    dependencies
        .manage_role_permission
        .grant_permission(&context, request.into_grant(path.id))
        .await
        .map_err(grant_permission_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/v1/roles/{id}/permissions/{permission_id}",
    tag = "Roles",
    operation_id = "revokeRolePermission",
    summary = "Revoke one permission from a role",
    description = "Requires `role:grant`. Error codes: PERMISSION_DENIED, \
                   PERMISSION_GRANT_NOT_FOUND, PERMISSION_REVOKE_FAILED.",
    params(RolePermissionPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The grant was removed"),
        (status = 403, description = "The caller lacks role:grant", body = ErrorResponse),
        (status = 404, description = "The role, permission, or grant does not exist", body = ErrorResponse),
        (status = 500, description = "The grant could not be removed", body = ErrorResponse)
    )
)]
async fn revoke_permission(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<RolePermissionPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_role_permission
        .revoke_permission(
            &context,
            crate::domain::usecases::admin::role_permission::GrantPermission {
                role_id: path.id,
                permission_id: path.permission_id,
            },
        )
        .await
        .map_err(revoke_permission_error)?;

    Ok(StatusCode::NO_CONTENT)
}
