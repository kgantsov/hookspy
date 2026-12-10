use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::model::webhook::FaultConfig;

#[derive(Serialize, Deserialize, ToSchema)]
pub struct CreateWebhookRequest {
    pub name: String,
}

/// Partial update of a webhook. Omitted fields are left untouched.
#[derive(Serialize, Deserialize, ToSchema)]
pub struct UpdateWebhookRequest {
    pub name: Option<String>,
    pub fault: Option<FaultConfig>,
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct WebhookRequest {
    pub id: String,
    pub webhook_id: String,
    pub method: String,
    pub headers: String,
    pub body: String,
    pub received_at: String,
    pub caller_ip: Option<String>,
    pub duration_us: Option<u64>,
    /// Set when fault injection altered the response to this request.
    pub fault_applied: Option<String>,
}
