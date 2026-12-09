use anyhow::{Context, Result};
use lh_api::{ApiState, router};
use lh_app::ItemService;
use lh_store_sqlite::SqliteStore;
use std::net::SocketAddr;
use std::path::PathBuf;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let vault = env_path("LIVEHUB_VAULT", "vault");
    let web_dir = env_path("LIVEHUB_WEB_DIR", "apps/web/dist");
    let addr: SocketAddr = std::env::var("LIVEHUB_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:8787".to_owned())
        .parse()
        .context("LIVEHUB_ADDR must be a socket address, e.g. 127.0.0.1:8787")?;

    let db_path = vault.join("livehub.sqlite");
    let store = SqliteStore::open(&db_path)
        .with_context(|| format!("failed to open vault database at {}", db_path.display()))?;
    let service = ItemService::new(store);
    let app = router(ApiState::new(service, VERSION), web_dir.clone());

    if !web_dir.join("index.html").is_file() {
        tracing::warn!(
            web_dir = %web_dir.display(),
            "web build not found; API is available but the UI will 404. Run `pnpm --dir apps/web build`."
        );
    }

    let listener = TcpListener::bind(addr)
        .await
        .with_context(|| format!("failed to bind {addr}"))?;
    tracing::info!(
        url = %format!("http://{addr}"),
        vault = %vault.display(),
        version = VERSION,
        "LiveHub daemon started"
    );

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server error")?;

    Ok(())
}

fn env_path(key: &str, fallback: &str) -> PathBuf {
    std::env::var(key)
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(fallback))
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::warn!(%err, "failed to install Ctrl-C handler");
    }
    tracing::info!("shutting down");
}
