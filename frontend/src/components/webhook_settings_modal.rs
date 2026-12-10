use gloo_net::http::Request;
use web_sys::{HtmlInputElement, HtmlSelectElement};
use yew::prelude::*;

use crate::components::webhook_list::{FaultAction, FaultConfig};

/// Mirrors `MAX_FAULT_DELAY_MS` on the backend.
const MAX_DELAY_MS: u64 = 600_000;

#[derive(Properties, PartialEq)]
pub struct WebhookSettingsModalProps {
    pub is_open: bool,
    pub webhook_id: String,
    pub fault: FaultConfig,
    pub on_close: Callback<()>,
    /// Fired after a successful save so the caller can refetch the webhook.
    pub on_saved: Callback<()>,
}

#[component]
pub fn WebhookSettingsModal(props: &WebhookSettingsModalProps) -> Html {
    let fault = use_state(|| props.fault.clone());
    let error = use_state(|| None::<String>);
    let saving = use_state(|| false);

    // Discard any unsaved edits whenever the modal is reopened.
    {
        let fault = fault.clone();
        let error = error.clone();
        let current = props.fault.clone();
        use_effect_with(
            (props.is_open, props.webhook_id.clone()),
            move |(is_open, _)| {
                if *is_open {
                    fault.set(current.clone());
                    error.set(None);
                }
                || ()
            },
        );
    }

    let on_toggle_enabled = {
        let fault = fault.clone();
        Callback::from(move |e: Event| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let mut next = (*fault).clone();
            next.enabled = input.checked();
            fault.set(next);
        })
    };

    let on_action_change = {
        let fault = fault.clone();
        Callback::from(move |e: Event| {
            let select: HtmlSelectElement = e.target_unchecked_into();
            let mut next = (*fault).clone();
            next.action = FaultAction::from_value(&select.value());
            fault.set(next);
        })
    };

    let on_status_input = {
        let fault = fault.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let mut next = (*fault).clone();
            next.status_code = input.value().parse().unwrap_or(0);
            fault.set(next);
        })
    };

    let on_delay_input = {
        let fault = fault.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let mut next = (*fault).clone();
            next.delay_ms = input.value().parse().unwrap_or(0);
            fault.set(next);
        })
    };

    let on_probability_input = {
        let fault = fault.clone();
        Callback::from(move |e: InputEvent| {
            let input: HtmlInputElement = e.target_unchecked_into();
            let mut next = (*fault).clone();
            next.probability = input.value().parse().unwrap_or(0);
            fault.set(next);
        })
    };

    let on_close_callback = {
        let on_close = props.on_close.clone();
        Callback::from(move |_: MouseEvent| on_close.emit(()))
    };

    let on_submit = {
        let fault = fault.clone();
        let error = error.clone();
        let saving = saving.clone();
        let webhook_id = props.webhook_id.clone();
        let on_close = props.on_close.clone();
        let on_saved = props.on_saved.clone();

        Callback::from(move |e: SubmitEvent| {
            e.prevent_default();

            let config = (*fault).clone();

            // Same bounds the backend enforces, checked here so the user gets
            // the message inline instead of as a 400.
            if config.probability > 100 {
                error.set(Some("Probability must be between 0 and 100.".to_string()));
                return;
            }

            if config.delay_ms > MAX_DELAY_MS {
                error.set(Some(format!("Delay must be at most {} ms.", MAX_DELAY_MS)));
                return;
            }

            if config.action == FaultAction::Status && !(100..=599).contains(&config.status_code) {
                error.set(Some("Status code must be between 100 and 599.".to_string()));
                return;
            }

            let error = error.clone();
            let saving = saving.clone();
            let webhook_id = webhook_id.clone();
            let on_close = on_close.clone();
            let on_saved = on_saved.clone();

            saving.set(true);

            wasm_bindgen_futures::spawn_local(async move {
                let body = serde_json::json!({ "fault": config }).to_string();

                let req = Request::patch(&format!("/api/webhooks/{}", webhook_id))
                    .header("Content-Type", "application/json")
                    .body(body);

                match req {
                    Ok(req) => match req.send().await {
                        Ok(resp) => {
                            if resp.status() == 401 {
                                if let Some(win) = web_sys::window() {
                                    let _ = win.location().set_href("/");
                                }
                            } else if resp.ok() {
                                on_saved.emit(());
                                on_close.emit(());
                            } else {
                                error.set(Some(format!(
                                    "Failed to save settings ({}).",
                                    resp.status()
                                )));
                            }
                        }
                        Err(err) => {
                            web_sys::console::error_1(&err.to_string().into());
                            error.set(Some("Failed to save settings.".to_string()));
                        }
                    },
                    Err(err) => {
                        web_sys::console::error_1(&err.to_string().into());
                        error.set(Some("Failed to save settings.".to_string()));
                    }
                }

                saving.set(false);
            });
        })
    };

    if !props.is_open {
        return html! {};
    }

    let disabled = !fault.enabled;

    html! {
        <div class="modal active" id="settingsModal">
            <div class="modal-content">
                <h2 class="modal-header">{ "Fault Injection" }</h2>
                <p class="form-hint">
                    { "Make this endpoint misbehave so you can test how your sender \
                       handles slow, failing, or dead webhook receivers. Requests are \
                       always recorded, whatever the response." }
                </p>
                <form onsubmit={on_submit}>
                    <div class="form-group">
                        <label class="form-check">
                            <input
                                type="checkbox"
                                checked={fault.enabled}
                                onchange={on_toggle_enabled}
                            />
                            <span>{ "Enable fault injection" }</span>
                        </label>
                    </div>

                    <div class="form-group">
                        <label class="form-label">{ "Behaviour" }</label>
                        <select
                            class="form-select"
                            disabled={disabled}
                            onchange={on_action_change}
                        >
                            <option
                                value="none"
                                selected={fault.action == FaultAction::None}
                            >
                                { "Respond 200 (delay only)" }
                            </option>
                            <option
                                value="status"
                                selected={fault.action == FaultAction::Status}
                            >
                                { "Respond with a status code" }
                            </option>
                            <option
                                value="drop"
                                selected={fault.action == FaultAction::Drop}
                            >
                                { "Drop the connection" }
                            </option>
                        </select>
                    </div>

                    if fault.action == FaultAction::Status {
                        <div class="form-group">
                            <label class="form-label">{ "Status code" }</label>
                            <input
                                type="number"
                                class="form-input"
                                min="100"
                                max="599"
                                disabled={disabled}
                                value={fault.status_code.to_string()}
                                oninput={on_status_input}
                            />
                            <div class="form-hint">
                                { "e.g. 500 for a server error, 429 to test backoff, 404 for a bad route." }
                            </div>
                        </div>
                    }

                    <div class="form-group">
                        <label class="form-label">{ "Response delay (ms)" }</label>
                        <input
                            type="number"
                            class="form-input"
                            min="0"
                            max={MAX_DELAY_MS.to_string()}
                            disabled={disabled}
                            value={fault.delay_ms.to_string()}
                            oninput={on_delay_input}
                        />
                        <div class="form-hint">
                            { "Held open this long before responding — set it above your client's timeout to trigger one." }
                        </div>
                    </div>

                    <div class="form-group">
                        <label class="form-label">{ "Probability (%)" }</label>
                        <input
                            type="number"
                            class="form-input"
                            min="0"
                            max="100"
                            disabled={disabled}
                            value={fault.probability.to_string()}
                            oninput={on_probability_input}
                        />
                        <div class="form-hint">
                            { "Share of incoming requests the fault applies to. The rest get a normal 200, so retries can succeed." }
                        </div>
                    </div>

                    if let Some(message) = (*error).clone() {
                        <div class="form-error">{ message }</div>
                    }

                    <div class="modal-actions">
                        <button
                            type="button"
                            class="btn btn-danger btn-sm"
                            onclick={on_close_callback}
                        >
                            { "Cancel" }
                        </button>
                        <button
                            type="submit"
                            class="btn btn-primary btn-sm"
                            disabled={*saving}
                        >
                            { if *saving { "Saving…" } else { "Save" } }
                        </button>
                    </div>
                </form>
            </div>
        </div>
    }
}
