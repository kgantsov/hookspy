use axum::{
    body::{Body, Bytes},
    extract::{ConnectInfo, Path, Query, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Json, Response},
};
use std::net::SocketAddr;
use std::time::{Duration, Instant};

use tracing::error;

use crate::dao::webhook::WebhookDao;
use crate::fault;
#[allow(unused_imports)]
use crate::handlers::error::{ApiError, ErrorBody};
use crate::model::webhook::{FaultAction, FaultConfig, Webhook};
use crate::schema::webhook::{CreateWebhookRequest, UpdateWebhookRequest, WebhookRequest};
use crate::{app::AppState, auth::jwt::AuthUser};

/// Create a new webhook endpoint
#[utoipa::path(
    post,
    path = "/api/webhooks",
    request_body = CreateWebhookRequest,
    responses(
        (status = 200, description = "Webhook created successfully", body = Webhook),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn create_webhook(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreateWebhookRequest>,
) -> Result<Json<Webhook>, ApiError> {
    let db_guard = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    let webhook = webhook_dao
        .create_webhook(db_guard.clone(), &user.sub, &payload.name)
        .await
        .map_err(|err| {
            error!("Failed to insert webhook: {}", err);
            ApiError::InternalServerError("failed to create webhook".to_string())
        })?;

    Ok(Json(webhook))
}

/// Get a webhook by ID
#[utoipa::path(
    get,
    path = "/api/webhooks/{webhook_id}",
    params(
        ("webhook_id" = String, Path, description = "Unique webhook identifier"),
    ),
    responses(
        (status = 200, description = "Webhook found", body = Webhook),
        (status = 404, description = "Webhook not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn get_webhook(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(webhook_id): Path<String>,
) -> Result<Json<Webhook>, ApiError> {
    let db = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    let webhook = webhook_dao
        .get_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to query webhook: {} {}", webhook_id, err);
            ApiError::InternalServerError("failed to get a webhook".to_string())
        })?;

    Ok(Json(webhook))
}

/// List all webhooks for the authenticated user
#[utoipa::path(
    get,
    path = "/api/webhooks",
    responses(
        (status = 200, description = "List of webhooks", body = Vec<Webhook>),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn list_webhooks(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<Webhook>>, ApiError> {
    let db = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    let webhooks = webhook_dao
        .get_webhooks(db.clone(), user.sub.as_str())
        .await
        .map_err(|err| {
            error!("Failed to get webhooks: {}", err);
            ApiError::InternalServerError("failed to fetch webhooks".to_string())
        })?;

    Ok(Json(webhooks))
}

/// Delete a webhook by ID
#[utoipa::path(
    delete,
    path = "/api/webhooks/{webhook_id}",
    params(
        ("webhook_id" = String, Path, description = "Unique webhook identifier"),
    ),
    responses(
        (status = 200, description = "Webhook deleted successfully"),
        (status = 404, description = "Webhook not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn delete_webhook(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(webhook_id): Path<String>,
) -> Result<(), ApiError> {
    let db = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    let _webhook = webhook_dao
        .get_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to get webhook: {} {}", webhook_id, err);
            ApiError::NotFound("webhook not found".to_string())
        })?;

    webhook_dao
        .delete_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to delete webhook: {} {}", webhook_id, err);
            ApiError::InternalServerError("failed to delete webhook".to_string())
        })?;

    Ok(())
}

/// Update a webhook
///
/// Renames the webhook and/or replaces its fault injection settings. Omitted
/// fields are left untouched.
#[utoipa::path(
    patch,
    path = "/api/webhooks/{webhook_id}",
    params(
        ("webhook_id" = String, Path, description = "Unique webhook identifier"),
    ),
    request_body = UpdateWebhookRequest,
    responses(
        (status = 200, description = "Webhook updated successfully", body = Webhook),
        (status = 400, description = "Invalid fault configuration", body = ErrorBody),
        (status = 404, description = "Webhook not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn update_webhook(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(webhook_id): Path<String>,
    Json(payload): Json<UpdateWebhookRequest>,
) -> Result<Json<Webhook>, ApiError> {
    if let Some(name) = payload.name.as_ref() {
        if name.trim().is_empty() {
            return Err(ApiError::BadRequest("name must not be empty".to_string()));
        }
    }

    if let Some(fault) = payload.fault.as_ref() {
        fault.validate().map_err(ApiError::BadRequest)?;
    }

    let db = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    webhook_dao
        .get_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to get webhook: {} {}", webhook_id, err);
            ApiError::NotFound("webhook not found".to_string())
        })?;

    if let Some(name) = payload.name.as_ref() {
        webhook_dao
            .update_webhook_name(db.clone(), user.sub.as_str(), webhook_id.as_str(), name)
            .await
            .map_err(|err| {
                error!("Failed to update webhook name: {} {}", webhook_id, err);
                ApiError::InternalServerError("failed to update webhook".to_string())
            })?;
    }

    if let Some(fault) = payload.fault.as_ref() {
        webhook_dao
            .update_fault_config(db.clone(), user.sub.as_str(), webhook_id.as_str(), fault)
            .await
            .map_err(|err| {
                error!("Failed to update fault config: {} {}", webhook_id, err);
                ApiError::InternalServerError("failed to update webhook".to_string())
            })?;
    }

    let webhook = webhook_dao
        .get_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to get webhook: {} {}", webhook_id, err);
            ApiError::InternalServerError("failed to update webhook".to_string())
        })?;

    Ok(Json(webhook))
}

/// Hands hyper a body that fails on its first poll. The connection is torn
/// down without a complete response, so the caller sees a transport error
/// (reset / incomplete message) rather than an HTTP status.
fn drop_connection_response() -> Response {
    let stream = futures_util::stream::once(async {
        Err::<Bytes, std::io::Error>(std::io::Error::other("fault injection: connection dropped"))
    });

    Response::new(Body::from_stream(stream))
}

/// Responds with the configured status code. Statuses that must not carry a
/// body are sent without one.
fn fault_status_response(status: StatusCode, webhook_request: &WebhookRequest) -> Response {
    if status.is_informational()
        || status == StatusCode::NO_CONTENT
        || status == StatusCode::NOT_MODIFIED
    {
        return status.into_response();
    }

    (status, Json(webhook_request)).into_response()
}

/// Receive an incoming webhook request
///
/// This is the public endpoint that external services post their webhook payloads to.
/// No authentication is required.
///
/// The request is always recorded. If the webhook has fault injection enabled and
/// the roll succeeds, the response is then delayed, given a custom status code, or
/// replaced by a dropped connection.
#[utoipa::path(
    post,
    path = "/api/webhooks/{webhook_id}",
    params(
        ("webhook_id" = String, Path, description = "Unique webhook identifier"),
    ),
    request_body(
        content = String,
        description = "Raw webhook payload (any content type)",
        content_type = "text/plain"
    ),
    responses(
        (status = 200, description = "Webhook request recorded", body = WebhookRequest),
        (status = "4XX", description = "Status injected by the webhook's fault configuration"),
        (status = "5XX", description = "Status injected by the webhook's fault configuration"),
        (status = 404, description = "Webhook not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    tag = "webhooks"
)]
pub async fn receive_webhook(
    State(state): State<AppState>,
    Path(webhook_id): Path<String>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
    body: String,
) -> Result<Response, ApiError> {
    let start = Instant::now();

    // Prefer X-Forwarded-For (set by proxies) over the direct socket address
    let caller_ip = headers
        .get("x-forwarded-for")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.split(',').next().unwrap_or(s).trim().to_string())
        .unwrap_or_else(|| addr.ip().to_string());

    // Convert HeaderMap to a serializable HashMap
    let headers_map: std::collections::HashMap<String, String> = headers
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
        .collect();
    let headers_json = serde_json::to_string(&headers_map).unwrap_or_else(|_| "{}".to_string());

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    // duration_us measures our own processing, so it is taken before any
    // injected delay is applied.
    let duration_us = start.elapsed().as_micros() as u64;

    // The db and notification mutexes are global, so record and notify inside a
    // scope and release both before delaying — otherwise an injected delay would
    // stall every other request too.
    let (webhook_request, fault) = {
        let db = state.db.lock().await;

        let fault = webhook_dao
            .get_fault_config(db.clone(), webhook_id.as_str())
            .await
            .map_err(|err| {
                error!("Failed to load webhook {}: {}", webhook_id, err);
                ApiError::NotFound("webhook not found".to_string())
            })?;

        let fault: Option<FaultConfig> = if fault::should_apply(&fault) {
            Some(fault)
        } else {
            None
        };

        let webhook_request = webhook_dao
            .create_webhook_request(
                db.clone(),
                webhook_id.clone(),
                headers_json.clone(),
                body.clone(),
                Some(caller_ip),
                Some(duration_us),
                fault.as_ref().map(|f| f.applied_label()),
            )
            .await
            .map_err(|err| {
                error!("Failed to insert webhook request {}", err);
                ApiError::InternalServerError("failed to save a webhook request".to_string())
            })?;

        let user_id = webhook_dao
            .get_webhook_user_id(db.clone(), webhook_id.as_str())
            .await
            .ok();

        let mut notification = state.notification.lock().await;

        let result_json = serde_json::to_string(&webhook_request).map_err(|err| {
            error!("Failed to serialize webhook request {}", err);
            ApiError::InternalServerError("failed to save a webhook request".to_string())
        })?;

        // Notify before delaying, so the UI shows the request live while the
        // caller is still waiting.
        notification.notify(webhook_id.clone(), result_json).await;

        if let Some(uid) = user_id {
            notification.notify_user(&uid, &webhook_id).await;
        }

        (webhook_request, fault)
    };

    let Some(fault) = fault else {
        return Ok(Json(webhook_request).into_response());
    };

    if fault.delay_ms > 0 {
        tokio::time::sleep(Duration::from_millis(fault.delay_ms)).await;
    }

    match fault.action {
        FaultAction::None => Ok(Json(webhook_request).into_response()),
        FaultAction::Drop => Ok(drop_connection_response()),
        FaultAction::Status => {
            let status = StatusCode::from_u16(fault.status_code)
                .unwrap_or(StatusCode::INTERNAL_SERVER_ERROR);

            Ok(fault_status_response(status, &webhook_request))
        }
    }
}

#[derive(serde::Deserialize)]
pub struct PaginationParams {
    pub size: Option<u64>,
    pub page: Option<u64>,
}

/// List all requests received by a webhook
#[utoipa::path(
    get,
    path = "/api/webhooks/{webhook_id}/requests",
    params(
        ("webhook_id" = String, Path, description = "Unique webhook identifier"),
        ("size" = Option<u64>, Query, description = "Number of requests per page (default 100, max 1000)"),
        ("page" = Option<u64>, Query, description = "Page number for pagination (default 1)"),
    ),
    responses(
        (status = 200, description = "List of recorded webhook requests", body = Vec<WebhookRequest>),
        (status = 404, description = "Webhook not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn get_webhook_requests(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(webhook_id): Path<String>,
    Query(params): Query<PaginationParams>,
) -> Result<Json<Vec<WebhookRequest>>, ApiError> {
    let page_size = params.size.unwrap_or(100).min(1000);
    let page_number = params.page.unwrap_or(1).max(1);
    let offset = (page_number - 1) * page_size;

    let db = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    let _webhook = webhook_dao
        .get_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to query webhook: {} {}", webhook_id, err);
            ApiError::InternalServerError("failed to get a webhook".to_string())
        })?;

    let requests = webhook_dao
        .get_webhook_requests(db.clone(), webhook_id.as_str(), offset, page_size)
        .await
        .map_err(|err| {
            error!("Failed to fetch webhook requests {}", err);
            ApiError::InternalServerError("failed to fetch webhook requests".to_string())
        })?;

    if let Err(err) = webhook_dao
        .mark_as_seen(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
    {
        error!("Failed to mark webhook as seen: {} {}", webhook_id, err);
    }

    Ok(Json(requests))
}

/// Delete all requests received by a webhook
#[utoipa::path(
    delete,
    path = "/api/webhooks/{webhook_id}/requests",
    params(
        ("webhook_id" = String, Path, description = "Unique webhook identifier"),
    ),
    responses(
        (status = 200, description = "All webhook requests deleted successfully"),
        (status = 404, description = "Webhook not found", body = ErrorBody),
        (status = 500, description = "Internal server error", body = ErrorBody),
    ),
    security(("cookie_auth" = [])),
    tag = "webhooks"
)]
pub async fn delete_webhook_requests(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(webhook_id): Path<String>,
) -> Result<(), ApiError> {
    let db = state.db.lock().await;

    let webhook_dao = WebhookDao {
        domain: state.domain.clone(),
    };

    let _webhook = webhook_dao
        .get_webhook(db.clone(), user.sub.as_str(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to get webhook: {} {}", webhook_id, err);
            ApiError::NotFound("webhook not found".to_string())
        })?;

    webhook_dao
        .delete_webhook_requests(db.clone(), webhook_id.as_str())
        .await
        .map_err(|err| {
            error!("Failed to delete webhook requests: {} {}", webhook_id, err);
            ApiError::InternalServerError("failed to delete webhook requests".to_string())
        })?;

    // Let every other session viewing this webhook know the list changed so it re-fetches.
    let mut notification = state.notification.lock().await;
    notification
        .notify(webhook_id.clone(), "requests_cleared".to_string())
        .await;

    Ok(())
}
