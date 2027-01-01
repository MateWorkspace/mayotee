use std::sync::Arc;

use axum::{
    Json,
    extract::{Query, State, rejection::QueryRejection},
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    middleware::RequestContext,
    request::admin::permission::ListPermissionsQuery,
    response::{
        admin::permission::{
            PermissionGroupListResponse, PermissionListResponse, permission, permission_group,
        },
        error::{ApiError, ErrorResponse},
        page::PageResponse,
    },
};

use super::permission_err::{list_grouped_permissions_error, list_permissions_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_permissions))
        .routes(routes!(list_grouped_permissions))
}

#[utoipa::path(
    get,
    path = "/v1/permissions/grouped",
    tag = "Permissions",
    operation_id = "listGroupedPermissions",
    summary = "List the permission catalog grouped by resource",
    description = "Group labels and order come from the compiled permission registry; \
                   ids come from the database. Requires `permission:list`. Error codes: \
                   PERMISSION_DENIED, PERMISSION_GROUP_LIST_FAILED.",
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "Every permission group", body = PermissionGroupListResponse),
        (status = 403, description = "The caller lacks permission:list", body = ErrorResponse),
        (status = 500, description = "The catalog could not be read", body = ErrorResponse)
    )
)]
async fn list_grouped_permissions(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
) -> Result<Json<PermissionGroupListResponse>, ApiError> {
    let groups = dependencies
        .manage_permission
        .list_grouped_permissions(&context)
        .await
        .map_err(list_grouped_permissions_error)?;

    Ok(Json(PermissionGroupListResponse {
        data: groups.into_iter().map(permission_group).collect(),
    }))
}

#[utoipa::path(
    get,
    path = "/v1/permissions",
    tag = "Permissions",
    operation_id = "listPermissions",
    summary = "List the permission catalog",
    description = "A page of permission records, searched by name. Requires \
                   `permission:list`. Error codes: PERMISSION_DENIED, \
                   PERMISSION_LIST_FAILED.",
    params(ListPermissionsQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of permissions", body = PermissionListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks permission:list", body = ErrorResponse),
        (status = 500, description = "The catalog could not be read", body = ErrorResponse)
    )
)]
async fn list_permissions(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListPermissionsQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let request = request.into_list();
    let page = request.page;

    let permissions = dependencies
        .manage_permission
        .list_permissions(&context, request)
        .await
        .map_err(list_permissions_error)?;

    let permissions_total = permissions.total;

    Ok(Json(PermissionListResponse {
        data: permissions.items.into_iter().map(permission).collect(),
        page: PageResponse::new(page, permissions_total),
    }))
}
