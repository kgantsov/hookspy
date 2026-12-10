use axum::{
    http::{header, StatusCode, Uri},
    response::IntoResponse,
    routing::{delete, get, patch, post},
    Router,
};
use clap::Parser;
use rust_embed::RustEmbed;
use std::sync::Arc;
use std::{net::SocketAddr, time::Duration};
use tokio::sync::Mutex;
use tracing::{info, Level};
use turso::Builder;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

use hookspy::handlers::webhook::{
    create_webhook, delete_webhook, delete_webhook_requests, get_webhook, get_webhook_requests,
    list_webhooks, receive_webhook, update_webhook,
};
use hookspy::model::db::init_db;
use hookspy::notification::notification::Notification;
use hookspy::sweeper::run_sweeper;
use hookspy::{
    app::AppState,
    handlers::ws::{user_notifications_ws, webhook_notifications_ws},
};
use hookspy::{
    config::init_config,
    handlers::auth::{callback, login, logout},
};

#[derive(RustEmbed)]
#[folder = "../frontend/dist"]
struct Assets;

async fn static_handler(uri: Uri) -> impl IntoResponse {
    let mut path = uri.path().trim_start_matches('/').to_string();

    if path.is_empty() {
        path = "index.html".to_string();
    }

    match Assets::get(path.as_str()) {
        Some(content) => {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            ([(header::CONTENT_TYPE, mime.as_ref())], content.data).into_response()
        }
        None => {
            if let Some(index) = Assets::get("index.html") {
                return ([(header::CONTENT_TYPE, "text/html")], index.data).into_response();
            }
            (StatusCode::NOT_FOUND, "404 Not Found").into_response()
        }
    }
}

#[derive(OpenApi)]
#[openapi(
    paths(
        hookspy::handlers::admin::get_stats,
        hookspy::handlers::webhook::create_webhook,
        hookspy::handlers::webhook::list_webhooks,
        hookspy::handlers::webhook::get_webhook,
        hookspy::handlers::webhook::delete_webhook,
        hookspy::handlers::webhook::update_webhook,
        hookspy::handlers::webhook::delete_webhook_requests,
        hookspy::handlers::webhook::receive_webhook,
        hookspy::handlers::webhook::get_webhook_requests,
        hookspy::handlers::auth::login,
        hookspy::handlers::auth::callback,
    ),
    components(
        schemas(
            hookspy::model::stats::Stats,
            hookspy::model::stats::UserWebhookStats,
            hookspy::model::webhook::Webhook,
            hookspy::model::webhook::FaultConfig,
            hookspy::model::webhook::FaultAction,
            hookspy::schema::webhook::CreateWebhookRequest,
            hookspy::schema::webhook::UpdateWebhookRequest,
            hookspy::schema::webhook::WebhookRequest,
            hookspy::model::user::User,
            hookspy::handlers::error::ErrorBody,
        )
    ),
    modifiers(&SecurityAddon),
    tags(
        (name = "admin", description = "Administrative endpoints for monitoring and statistics"),
        (name = "auth", description = "Authentication via Google OAuth2"),
        (name = "webhooks", description = "Webhook management and inspection"),
    ),
    info(
        title = "Hookspy API",
        description = "API for Hookspy — a webhook testing and inspection tool",
        version = "0.1.0",
        license(name = "MIT"),
    )
)]
struct ApiDoc;

struct SecurityAddon;

impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut utoipa::openapi::OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "cookie_auth",
                utoipa::openapi::security::SecurityScheme::ApiKey(
                    utoipa::openapi::security::ApiKey::Cookie(
                        utoipa::openapi::security::ApiKeyValue::new("auth_token"),
                    ),
                ),
            );
        }
    }
}

#[derive(Parser, Debug)]
#[command(
    author = "Kostiantyn Hantsov",
    version,
    about = "Hookspy - Webhook testing tool"
)]
struct Args {
    #[arg(
        short,
        long,
        value_name = "ADDRESS",
        help = "Address to listen on",
        default_value = "0.0.0.0:3000"
    )]
    address: String,

    #[arg(
        short,
        long,
        value_name = "DOMAIN",
        help = "Domain of the webhook server",
        default_value = "http://0.0.0.0:3000"
    )]
    domain: String,

    #[arg(
        short = 'p',
        long,
        value_name = "DATABASE_PATH",
        help = "Path to the database file",
        default_value = "hookspy.db"
    )]
    database_path: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_max_level(Level::DEBUG)
        .init();

    let args = Args::parse();

    let db = Builder::new_local(&args.database_path)
        .build()
        .await?
        .connect()?;

    init_db(&db).await?;

    let config = init_config();

    let state = AppState {
        db: Arc::new(Mutex::new(db)),
        notification: Arc::new(Mutex::new(Notification::new())),
        domain: args.domain,
        config: config.clone(),
    };

    let api_routes = Router::new()
        .route("/admin/stats", get(hookspy::handlers::admin::get_stats))
        .route("/health", get(|| async { "OK" }))
        .route("/webhooks", post(create_webhook))
        .route("/webhooks", get(list_webhooks))
        .route("/webhooks/:webhook_id/requests", get(get_webhook_requests))
        .route("/webhooks/:webhook_id", get(get_webhook))
        .route("/webhooks/:webhook_id", post(receive_webhook))
        .route("/webhooks/:webhook_id", delete(delete_webhook))
        .route("/webhooks/:webhook_id", patch(update_webhook))
        .route(
            "/webhooks/:webhook_id/requests",
            delete(delete_webhook_requests),
        )
        .route("/auth/callback", get(callback))
        .route("/auth/login", get(login))
        .route("/auth/logout", post(logout));

    let ws_routes = Router::new()
        .route(
            "/webhooks/:webhook_id/notifications",
            get(webhook_notifications_ws),
        )
        .route("/user/notifications", get(user_notifications_ws));

    let app = Router::new()
        .merge(SwaggerUi::new("/docs").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .nest("/api", api_routes)
        .nest("/ws", ws_routes)
        .with_state(state.clone())
        .fallback(static_handler);

    let listener = tokio::net::TcpListener::bind(&args.address).await?;
    info!("Server running on http://{}", args.address);
    info!("Swagger UI available at http://{}/docs", args.address);

    tokio::spawn(run_sweeper(
        state,
        Duration::from_secs(config.sweep_interval_seconds),
    ));

    axum::serve(
        listener,
        app.into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await?;

    Ok(())
}
