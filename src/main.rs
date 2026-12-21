mod auth;
mod draw;
mod error;
mod routes;
mod state;

use std::net::SocketAddr;
use std::path::PathBuf;
use std::str::FromStr;

use axum::routing::{delete, get, post, put};
use axum::Router;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::state::AppState;

fn env_or(key: &str, default: &str) -> String {
    std::env::var(key).unwrap_or_else(|_| default.to_string())
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "amigo_secreto=info,tower_http=warn".into()),
        )
        .init();

    let db_path = env_or("DATABASE_PATH", "data/amigo.db");
    if let Some(parent) = PathBuf::from(&db_path).parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }

    let options = SqliteConnectOptions::from_str(&format!("sqlite://{db_path}"))?
        .create_if_missing(true)
        .foreign_keys(true)
        .busy_timeout(std::time::Duration::from_secs(5));

    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;
    tracing::info!("database ready at {db_path}");

    let state = AppState {
        pool,
        secure_cookies: env_or("SECURE_COOKIES", "false") == "true",
    };

    let api = Router::new()
        .route("/register", post(routes::auth::register))
        .route("/login", post(routes::auth::login))
        .route("/logout", post(routes::auth::logout))
        .route("/me", get(routes::me::me))
        .route("/me/wish", put(routes::me::set_wish))
        .route("/me/ready", post(routes::me::set_ready))
        .route("/me/assignment", get(routes::me::assignment))
        .route("/admin/status", get(routes::admin::status))
        .route("/admin/registration", post(routes::admin::set_registration))
        .route("/admin/participants/{id}", delete(routes::admin::remove_participant))
        .route("/admin/draw", post(routes::admin::draw))
        .route("/admin/reset", post(routes::admin::reset));

    // The SvelteKit build is served as a SPA: unknown paths fall back to
    // index.html so client-side routing works on a hard refresh.
    let static_dir = env_or("STATIC_DIR", "web/build");
    let index = PathBuf::from(&static_dir).join("index.html");
    let files = ServeDir::new(&static_dir).fallback(ServeFile::new(index));

    let app = Router::new()
        .nest("/api", api)
        .fallback_service(files)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let port: u16 = env_or("PORT", "8080").parse()?;
    let addr = SocketAddr::from(([0, 0, 0, 0], port));
    let listener = tokio::net::TcpListener::bind(addr).await?;
    tracing::info!("listening on http://{addr}");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await?;
    Ok(())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        tokio::signal::ctrl_c().await.expect("ctrl-c handler");
    };
    #[cfg(unix)]
    let terminate = async {
        tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
            .expect("sigterm handler")
            .recv()
            .await;
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    tracing::info!("shutting down");
}
