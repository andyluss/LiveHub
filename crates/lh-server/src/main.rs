use anyhow::{Context, Result, bail};
use lh_api::{ApiState, SessionAuth, router};
use lh_app::ItemService;
use lh_index_tantivy::TantivyIndex;
use lh_store_sqlite::SqliteStore;
use rand::RngCore;
use std::fs;
use std::io::Write;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

const VERSION: &str = env!("CARGO_PKG_VERSION");
const TOKEN_FILE: &str = "session-token";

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

    if !addr.ip().is_loopback() {
        tracing::warn!(
            %addr,
            "LIVEHUB_ADDR is not loopback; P1 local auth is not a substitute for TLS/reverse-proxy hardening"
        );
    }

    let db_path = vault.join("livehub.sqlite");
    let store = SqliteStore::open(&db_path)
        .with_context(|| format!("failed to open vault database at {}", db_path.display()))?;
    let search_path = vault.join("search");
    let search = TantivyIndex::open(&search_path)
        .with_context(|| format!("failed to open search index at {}", search_path.display()))?;
    let token = load_or_create_token(&vault)?;
    let scheduler_token = token.clone();
    let bookmark_store: Arc<dyn lh_ports::BookmarkStore> = Arc::new(store.clone());
    let service = ItemService::with_search(store, Arc::new(search));
    if let Some(interval) = backup_interval_secs() {
        let backup_service = service.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(std::time::Duration::from_secs(interval));
                match backup_service.create_backup(Some(10)) {
                    Ok(backup) => tracing::info!(name = %backup.name, "scheduled backup created"),
                    Err(error) => tracing::warn!(%error, "scheduled backup failed"),
                }
            }
        });
        tracing::info!(interval, "scheduled backups enabled");
    }
    let rebuild_search =
        std::env::var("LIVEHUB_REBUILD_SEARCH").is_ok() || service.search_is_empty()?;
    if rebuild_search {
        tracing::info!("rebuilding search index from SQLite");
        service.rebuild_search()?;
    }
    let plugins_dir = env_path("LIVEHUB_PLUGINS_DIR", "extensions");
    let plugins = lh_plugin::PluginRegistry::load_dir(&plugins_dir);
    for error in plugins.errors() {
        tracing::warn!(plugin = %error.plugin, error = %error.error, "plugin load failed");
    }
    tracing::info!(
        dir = %plugins_dir.display(),
        count = plugins.plugins().len(),
        "declarative plugins loaded"
    );
    let app = router(
        ApiState::new(
            service,
            VERSION,
            SessionAuth::with_path(token, vault.join(TOKEN_FILE)),
        )
        .with_plugins(plugins)
        .with_bookmarks(bookmark_store),
        web_dir.clone(),
    );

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
        search = %search_path.display(),
        token_file = %vault.join(TOKEN_FILE).display(),
        version = VERSION,
        "LiveHub daemon started; use the session token for CLI/API clients"
    );

    if let Some(interval) = sync_interval_secs() {
        spawn_sync_scheduler(addr, scheduler_token, interval);
        tracing::info!(interval, "peer sync scheduler enabled");
    }

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
        .context("server error")?;

    Ok(())
}

fn sync_interval_secs() -> Option<u64> {
    let value = std::env::var("LIVEHUB_SYNC_INTERVAL_SECS").ok()?;
    let seconds = value.parse::<u64>().ok()?;
    (seconds > 0).then_some(seconds)
}

fn spawn_sync_scheduler(addr: SocketAddr, token: String, interval: u64) {
    std::thread::spawn(move || {
        loop {
            std::thread::sleep(std::time::Duration::from_secs(interval));
            let peers = match rpc_call(addr, &token, "sync.peers.list", serde_json::json!({})) {
                Ok(peers) => peers,
                Err(error) => {
                    tracing::warn!(%error, "scheduler could not list peers");
                    continue;
                }
            };
            let Some(peers) = peers.as_array() else {
                continue;
            };
            for peer in peers {
                if peer.get("enabled").and_then(|value| value.as_bool()) != Some(true) {
                    continue;
                }
                let (Some(id), Some(url), Some(peer_token)) = (
                    peer.get("id").and_then(|value| value.as_str()),
                    peer.get("url").and_then(|value| value.as_str()),
                    peer.get("token").and_then(|value| value.as_str()),
                ) else {
                    continue;
                };
                let since = peer
                    .get("since_seq")
                    .and_then(|value| value.as_i64())
                    .unwrap_or(0);
                match rpc_call(
                    addr,
                    &token,
                    "sync.pull",
                    serde_json::json!({
                        "peer_url": url,
                        "token": peer_token,
                        "since": since,
                        "conflict_policy": "fields",
                        "peer_id": id
                    }),
                ) {
                    Ok(report) => tracing::info!(peer = %id, %report, "peer pull"),
                    Err(error) => tracing::warn!(peer = %id, %error, "peer pull failed"),
                }
                match rpc_call(
                    addr,
                    &token,
                    "sync.push_peer",
                    serde_json::json!({ "id": id }),
                ) {
                    Ok(report) => tracing::info!(peer = %id, %report, "peer push"),
                    Err(error) => tracing::warn!(peer = %id, %error, "peer push failed"),
                }
            }
        }
    });
}

fn rpc_call(
    addr: SocketAddr,
    token: &str,
    method: &str,
    params: serde_json::Value,
) -> Result<serde_json::Value, String> {
    let response = ureq::post(&format!("http://{addr}/rpc"))
        .header("Authorization", &format!("Bearer {token}"))
        .header("X-LiveHub-Request", "1")
        .send_json(serde_json::json!({
            "jsonrpc": "2.0",
            "id": method,
            "method": method,
            "params": params
        }))
        .map_err(|error| error.to_string())?;
    let body: serde_json::Value = response
        .into_body()
        .read_json()
        .map_err(|error| error.to_string())?;
    body.get("result")
        .cloned()
        .ok_or_else(|| "no result".to_owned())
}

fn backup_interval_secs() -> Option<u64> {
    let value = std::env::var("LIVEHUB_BACKUP_INTERVAL_SECS").ok()?;
    let seconds = value.parse::<u64>().ok()?;
    (seconds > 0).then_some(seconds)
}

fn env_path(key: &str, fallback: &str) -> PathBuf {
    std::env::var(key)
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from(fallback))
}

fn load_or_create_token(vault: &Path) -> Result<String> {
    if let Ok(token) = std::env::var("LIVEHUB_TOKEN") {
        if token.len() < 32 {
            bail!("LIVEHUB_TOKEN must be at least 32 characters");
        }
        return Ok(token);
    }

    let path = vault.join(TOKEN_FILE);
    if let Ok(existing) = fs::read_to_string(&path) {
        let existing = existing.trim();
        if existing.len() >= 32 {
            return Ok(existing.to_owned());
        }
    }

    let mut bytes = [0u8; 32];
    rand::rng().fill_bytes(&mut bytes);
    let token = bytes
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>();
    write_token(&path, &token)?;
    Ok(token)
}

fn write_token(path: &Path, token: &str) -> Result<()> {
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);

    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }

    let mut file = options
        .open(path)
        .with_context(|| format!("failed to write session token at {}", path.display()))?;
    file.write_all(token.as_bytes())?;
    file.write_all(b"\n")?;

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o600))?;
    }

    Ok(())
}

async fn shutdown_signal() {
    if let Err(err) = tokio::signal::ctrl_c().await {
        tracing::warn!(%err, "failed to install Ctrl-C handler");
    }
    tracing::info!("shutting down");
}
