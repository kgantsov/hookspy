use gloo_timers::future::TimeoutFuture;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_futures::spawn_local;
use web_sys::window;
use yew::prelude::*;

use crate::components::tooltip::Tooltip;
use crate::components::{
    toast::Toast, webhook_list::Webhook, webhook_request_list::WebhookRequestList,
    webhook_settings_modal::WebhookSettingsModal,
};

#[derive(Properties, PartialEq)]
pub struct WebhookDetailsProps {
    pub webhook: Webhook,
    /// Fired after the webhook's settings change so the page can refetch it.
    pub on_updated: Callback<()>,
}

#[component]
pub fn WebhookDetails(
    WebhookDetailsProps {
        webhook,
        on_updated,
    }: &WebhookDetailsProps,
) -> Html {
    let url = webhook.url.clone();
    let url_to_copy = url.clone();

    let show_toast = use_state(|| false);
    let settings_open = use_state(|| false);

    let onclick = {
        let show_toast = show_toast.clone();
        Callback::from(move |_| {
            let text = url_to_copy.clone();
            let show_toast = show_toast.clone();
            spawn_local(async move {
                if let Some(window) = window() {
                    let navigator = window.navigator();
                    let clipboard = navigator.clipboard();

                    let promise = clipboard.write_text(&text);
                    match JsFuture::from(promise).await {
                        Ok(_) => {
                            web_sys::console::log_1(&"Copied!".into());
                            show_toast.set(true);
                            TimeoutFuture::new(2_000).await;
                            show_toast.set(false);
                        }
                        Err(err) => {
                            web_sys::console::log_1(&format!("Copy failed: {:?}", err).into());
                        }
                    }
                }
            });
        })
    };

    let on_open_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_: MouseEvent| settings_open.set(true))
    };

    let on_close_settings = {
        let settings_open = settings_open.clone();
        Callback::from(move |_: ()| settings_open.set(false))
    };

    html! {
        <>
            <div class="content-header" key={webhook.id.clone()}>
                <div style="width: 100%">
                    <div class="content-title-row">
                        <h1 class="content-title">{ &webhook.name.clone() }</h1>
                        if webhook.fault.enabled {
                            <Tooltip text="Fault injection is active on this endpoint">
                                <span class="fault-badge fault-badge-active">
                                    { "⚡ " }{ webhook.fault.summary_label() }
                                </span>
                            </Tooltip>
                        }
                    </div>
                    <div
                        class="endpoint-display"
                        style="margin-top: 1rem"
                    >
                        <div class="endpoint-url">
                            {url}
                        </div>
                        <button class="copy-btn" onclick={onclick}>{ "Copy URL" }</button>
                        <Tooltip text="Fault injection settings">
                            <button
                                class="copy-btn"
                                onclick={on_open_settings}
                                aria-label="Fault injection settings"
                            >
                                { "⚡ Faults" }
                            </button>
                        </Tooltip>
                    </div>
                </div>
            </div>

            <WebhookRequestList webhook_id={webhook.id.clone()} />

            <WebhookSettingsModal
                is_open={*settings_open}
                webhook_id={webhook.id.clone()}
                fault={webhook.fault.clone()}
                on_close={on_close_settings}
                on_saved={on_updated.clone()}
            />

            <Toast message="Copied to clipboard!" visible={*show_toast} />
        </>
    }
}
