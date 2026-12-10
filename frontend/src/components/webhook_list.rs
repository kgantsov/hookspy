use chrono::TimeZone;
use chrono_humanize::HumanTime;
use serde::{Deserialize, Serialize};
use yew::prelude::*;
use yew_router::prelude::Link;

use crate::hooks::use_clock_tick;
use crate::routes::Route;

/// What the endpoint does to a request the fault applies to. Mirrors
/// `model::webhook::FaultAction` on the backend.
#[derive(Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FaultAction {
    #[default]
    None,
    Status,
    Drop,
}

impl FaultAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            FaultAction::None => "none",
            FaultAction::Status => "status",
            FaultAction::Drop => "drop",
        }
    }

    pub fn from_value(value: &str) -> Self {
        match value {
            "status" => FaultAction::Status,
            "drop" => FaultAction::Drop,
            _ => FaultAction::None,
        }
    }
}

/// Mirrors `model::webhook::FaultConfig` on the backend.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct FaultConfig {
    pub enabled: bool,
    pub probability: u8,
    pub delay_ms: u64,
    pub action: FaultAction,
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

impl FaultConfig {
    /// Compact description for the badge shown next to the webhook name.
    pub fn summary_label(&self) -> String {
        let mut parts = Vec::new();

        match self.action {
            FaultAction::None => {}
            FaultAction::Status => parts.push(self.status_code.to_string()),
            FaultAction::Drop => parts.push("drop".to_string()),
        }

        if self.delay_ms > 0 {
            if self.delay_ms.is_multiple_of(1000) {
                parts.push(format!("{}s delay", self.delay_ms / 1000));
            } else {
                parts.push(format!("{}ms delay", self.delay_ms));
            }
        }

        if parts.is_empty() {
            parts.push("no-op".to_string());
        }

        if self.probability < 100 {
            parts.push(format!("{}%", self.probability));
        }

        parts.join(" · ")
    }
}

#[derive(Clone, PartialEq, Deserialize)]
pub struct Webhook {
    pub id: String,
    pub name: String,
    pub url: String,
    pub created_at: String,
    pub has_unread: bool,
    #[serde(default)]
    pub fault: FaultConfig,
}

#[derive(Properties, PartialEq)]
pub struct WebhookListProps {
    pub webhooks: Vec<Webhook>,
    pub on_click: Callback<Webhook>,
    pub on_delete: Callback<Webhook>,
    pub selected_webhook_id: Option<String>,
}

#[component]
pub fn WebhookList(
    WebhookListProps {
        webhooks,
        on_click,
        on_delete,
        selected_webhook_id,
    }: &WebhookListProps,
) -> Html {
    // Tick every 30 s so relative timestamps ("created 5 minutes ago") stay
    // fresh without making any HTTP requests.
    let _tick = use_clock_tick(30_000);
    let on_select = |webhook: &Webhook| {
        let on_click = on_click.clone();
        let webhook = webhook.clone();
        Callback::from(move |_: MouseEvent| on_click.emit(webhook.clone()))
    };

    let on_delete_callback = |webhook: &Webhook| {
        let on_delete = on_delete.clone();
        let webhook = webhook.clone();
        Callback::from(move |_: MouseEvent| on_delete.emit(webhook.clone()))
    };

    html! {
        <div class="webhook-list">
            { for webhooks.iter().map(|webhook| {
                let is_active = selected_webhook_id.as_deref() == Some(webhook.id.as_str());
                let item_class = if is_active {
                    "webhook-item active"
                } else if webhook.has_unread {
                    "webhook-item unread"
                } else {
                    "webhook-item"
                };

                html! {
                    <Link<Route> to={Route::Webhook { webhook_id: webhook.id.clone() }}>
                        <div key={webhook.id.clone()} class={item_class} onclick={on_select(webhook)}>
                            <div class="webhook-info">
                                <div class="webhook-name">
                                    {webhook.name.clone()}
                                    {
                                        if webhook.has_unread && !is_active {
                                            html! { <span class="unread-dot" title="Unread requests"></span> }
                                        } else {
                                            html! {}
                                        }
                                    }
                                </div>
                                <div class="webhook-id">{webhook.id.clone()}</div>
                                <div class="webhook-created-at">
                                    {
                                        match chrono::DateTime::parse_from_rfc3339(&webhook.created_at) {
                                            Ok(dt) => {
                                                let offset_minutes = js_sys::Date::new_0().get_timezone_offset() as i32;
                                                let offset = chrono::FixedOffset::west_opt(offset_minutes * 60).unwrap();
                                                let local_dt = offset.from_utc_datetime(&dt.naive_utc());
                                                let tooltip = local_dt.format("%Y-%m-%d %H:%M:%S%.3f").to_string();
                                                let label = format!("Created {}", HumanTime::from(dt));
                                                html! { <span title={tooltip}>{ label }</span> }
                                            },
                                            Err(_) => html! { <span>{ format!("Created {}", webhook.created_at) }</span> },
                                        }
                                    }
                                </div>
                            </div>
                            <div class="webhook-actions">
                                <button
                                    class="icon-btn danger"
                                    onclick={on_delete_callback(webhook)}
                                >
                                    <svg width="14" height="14" viewBox="0 0 24 24" fill="none" xmlns="http://www.w3.org/2000/svg" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
                                        <polyline points="3 6 5 6 21 6"/>
                                        <path d="M19 6l-1 14a2 2 0 0 1-2 2H8a2 2 0 0 1-2-2L5 6"/>
                                        <path d="M10 11v6"/>
                                        <path d="M14 11v6"/>
                                        <path d="M9 6V4a1 1 0 0 1 1-1h4a1 1 0 0 1 1 1v2"/>
                                    </svg>
                                </button>
                            </div>
                        </div>
                    </Link<Route>>
                }
            })}
        </div>
    }
}
