use std::sync::Arc;

use axum::{
    Json,
    extract::{
        Path, Query, State,
        rejection::{JsonRejection, PathRejection, QueryRejection},
    },
    http::StatusCode,
    response::IntoResponse,
};
use utoipa_axum::{router::OpenApiRouter, routes};

use crate::presentation::http::{
    Dependencies,
    middleware::RequestContext,
    request::{
        admin::role::{CreateRoleRequest, ListRolesQuery, UpdateRoleRequest},
        path::IdPath,
    },
    response::{
        admin::role::{RoleListResponse, RoleResponse, role as role_response},
        error::{ApiError, ErrorResponse},
        page::PageResponse,
    },
};

use super::role_err::{create_role_error, delete_role_error, list_roles_error, update_role_error};

pub(crate) fn routes() -> OpenApiRouter<Arc<Dependencies>> {
    OpenApiRouter::new()
        .routes(routes!(list_roles))
        .routes(routes!(create_role))
        .routes(routes!(update_role))
        .routes(routes!(delete_role))
}

#[utoipa::path(
    post,
    path = "/v1/roles",
    tag = "Roles",
    operation_id = "createRole",
    summary = "Create a role",
    description = "Requires `role:create`. Error codes: PERMISSION_DENIED, \
                   ROLE_SLUG_TOO_SHORT, ROLE_SLUG_TOO_LONG, ROLE_SLUG_INVALID, \
                   ROLE_NAME_TOO_SHORT, ROLE_NAME_TOO_LONG, ROLE_DESCRIPTION_TOO_LONG, \
                   ROLE_SLUG_TAKEN, ROLE_CONFLICT, ROLE_CREATE_FAILED.",
    request_body = CreateRoleRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 201, description = "The created role", body = RoleResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks role:create", body = ErrorResponse),
        (status = 409, description = "The slug is taken or another role conflict occurred", body = ErrorResponse),
        (status = 500, description = "The role could not be created", body = ErrorResponse)
    )
)]
async fn create_role(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    payload: Result<Json<CreateRoleRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Json(request) = payload?;

    let role = dependencies
        .manage_role
        .create_role(&context, request.into())
        .await
        .map_err(create_role_error)?;

    Ok((StatusCode::CREATED, Json(role_response(role))))
}

#[utoipa::path(
    patch,
    path = "/v1/roles/{id}",
    tag = "Roles",
    operation_id = "updateRole",
    summary = "Update a role's name, description, or default flag",
    description = "Requires `role:update`. Error codes: PERMISSION_DENIED, \
                   ROLE_NAME_TOO_SHORT, ROLE_NAME_TOO_LONG, ROLE_DESCRIPTION_TOO_LONG, \
                   ROLE_NOT_FOUND, ROLE_CONFLICT, ROLE_UPDATE_FAILED.",
    params(IdPath),
    request_body = UpdateRoleRequest,
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "The updated role", body = RoleResponse),
        (status = 400, description = "A field is invalid", body = ErrorResponse),
        (status = 403, description = "The caller lacks role:update", body = ErrorResponse),
        (status = 404, description = "The role does not exist", body = ErrorResponse),
        (status = 409, description = "The update conflicts with another role", body = ErrorResponse),
        (status = 500, description = "The role could not be updated", body = ErrorResponse)
    )
)]
async fn update_role(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
    payload: Result<Json<UpdateRoleRequest>, JsonRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;
    let Json(request) = payload?;

    let role = dependencies
        .manage_role
        .update_role(&context, request.into_update(path.id))
        .await
        .map_err(update_role_error)?;

    Ok(Json(role_response(role)))
}

#[utoipa::path(
    delete,
    path = "/v1/roles/{id}",
    tag = "Roles",
    operation_id = "deleteRole",
    summary = "Delete a role",
    description = "Requires `role:delete`. A role still assigned to users is refused. \
                   Error codes: PERMISSION_DENIED, ROLE_NOT_FOUND, ROLE_IN_USE, \
                   ROLE_DELETE_FAILED.",
    params(IdPath),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 204, description = "The role was deleted"),
        (status = 403, description = "The caller lacks role:delete", body = ErrorResponse),
        (status = 404, description = "The role does not exist", body = ErrorResponse),
        (status = 409, description = "The role is still in use", body = ErrorResponse),
        (status = 500, description = "The role could not be deleted", body = ErrorResponse)
    )
)]
async fn delete_role(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    path: Result<Path<IdPath>, PathRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Path(path) = path?;

    dependencies
        .manage_role
        .delete_role(&context, path.id)
        .await
        .map_err(delete_role_error)?;

    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/v1/roles",
    tag = "Roles",
    operation_id = "listRoles",
    summary = "List roles",
    description = "Requires `role:list`. Error codes: PERMISSION_DENIED, \
                   ROLE_LIST_FAILED.",
    params(ListRolesQuery),
    security(("bearer" = []), ("apiKey" = [])),
    responses(
        (status = 200, description = "A page of roles", body = RoleListResponse),
        (status = 400, description = "Invalid query parameters", body = ErrorResponse),
        (status = 403, description = "The caller lacks role:list", body = ErrorResponse),
        (status = 500, description = "The roles could not be read", body = ErrorResponse)
    )
)]
async fn list_roles(
    State(dependencies): State<Arc<Dependencies>>,
    RequestContext(context): RequestContext,
    query: Result<Query<ListRolesQuery>, QueryRejection>,
) -> Result<impl IntoResponse, ApiError> {
    let Query(request) = query?;
    let request = request.into_list();
    let page = request.page;

    let roles = dependencies
        .manage_role
        .list_roles(&context, request)
        .await
        .map_err(list_roles_error)?;

    let roles_total = roles.total;

    Ok(Json(RoleListResponse {
        data: roles.items.into_iter().map(role_response).collect(),
        page: PageResponse::new(page, roles_total),
    }))
}
