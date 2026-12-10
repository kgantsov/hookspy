use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

/// What the ingest endpoint does when a fault is triggered.
#[derive(Serialize, Deserialize, ToSchema, Clone, Copy, PartialEq, Eq, Debug, Default)]
#[serde(rename_all = "snake_case")]
pub enum FaultAction {
    /// Respond normally (200). Combined with a delay this emulates a slow but
    /// healthy server.
    #[default]
    None,
    /// Respond with `status_code` instead of 200.
    Status,
    /// Close the connection without completing a response, so the caller sees a
    /// transport error rather than an HTTP status.
    Drop,
}

/// Per-webhook fault injection settings, used to emulate a misbehaving webhook
/// receiver (slow, erroring, or dead).
#[derive(Serialize, Deserialize, ToSchema, Clone, PartialEq, Debug)]
pub struct FaultConfig {
    pub enabled: bool,
    /// Percentage of incoming requests the fault is applied to (0-100).
    pub probability: u8,
    /// How long to hold the request before responding, in milliseconds.
    pub delay_ms: u64,
    pub action: FaultAction,
    /// Status code used when `action` is `status`.
    pub status_code: u16,
}

impl Default for FaultConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            probability: 100,
            delay_ms: 0,
            action: FaultAction::None,
            status_code: 500,
        }
    }
}

/// Upper bound on an injected delay, to stop a webhook from pinning a
/// connection open indefinitely.
pub const MAX_FAULT_DELAY_MS: u64 = 600_000;

impl FaultConfig {
    pub fn action_as_str(&self) -> &'static str {
        match self.action {
            FaultAction::None => "none",
            FaultAction::Status => "status",
            FaultAction::Drop => "drop",
        }
    }

    pub fn action_from_str(value: &str) -> FaultAction {
        match value {
            "status" => FaultAction::Status,
            "drop" => FaultAction::Drop,
            _ => FaultAction::None,
        }
    }

    /// Rejects settings that are out of range, so bad input fails at the API
    /// boundary instead of at request time.
    pub fn validate(&self) -> Result<(), String> {
        if self.probability > 100 {
            return Err("probability must be between 0 and 100".to_string());
        }

        if self.delay_ms > MAX_FAULT_DELAY_MS {
            return Err(format!(
                "delay_ms must be at most {} ms",
                MAX_FAULT_DELAY_MS
            ));
        }

        if self.action == FaultAction::Status && !(100..=599).contains(&self.status_code) {
            return Err("status_code must be between 100 and 599".to_string());
        }

        Ok(())
    }

    /// Short human readable label stored alongside a request so the UI can show
    /// what was done to it.
    pub fn applied_label(&self) -> String {
        let mut parts = Vec::new();

        if self.delay_ms > 0 {
            parts.push(format!("delayed {}ms", self.delay_ms));
        }

        match self.action {
            FaultAction::None => {}
            FaultAction::Status => parts.push(format!("status {}", self.status_code)),
            FaultAction::Drop => parts.push("connection dropped".to_string()),
        }

        if parts.is_empty() {
            "no-op".to_string()
        } else {
            parts.join(" + ")
        }
    }
}

#[derive(Serialize, Deserialize, ToSchema)]
pub struct Webhook {
    pub id: String,
    pub name: String,
    pub url: String,
    pub created_at: String,
    pub last_seen_at: Option<String>,
    pub has_unread: bool,
    pub fault: FaultConfig,
}
