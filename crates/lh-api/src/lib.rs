//! HTTP/JSON-RPC interface for `livehubd`.
//!
//! Local security model:
//! - loopback-only by default;
//! - bearer token for CLI/tests;
//! - HttpOnly + SameSite=Strict cookie for the same-origin web UI;
//! - cookie-authenticated mutations additionally require
//!   `X-LiveHub-Request: 1` (a custom header cannot be set by a cross-site form).

#![forbid(unsafe_code)]

use age::secrecy::SecretString;
use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use base64::Engine;
use flate2::Compression;
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use futures_util::stream;
use lh_app::{AppError, ItemService, MetadataUpdate};
use lh_blocks::{Block, BlockDocument, BlockKind, InlineMark};
use lh_chrome_bookmarks::{
    ScannedBookmark, scan_default, scan_default_full, scan_root, scan_root_full,
};
use lh_domain::{DomainError, ItemRelation, Lifecycle};
use lh_plugin::PluginRegistry;
use lh_ports::{
    Asset, AuditCheckpoint, AuditEvent, AuditVerification, BookmarkFilter, BookmarkStore,
    ImportReport, ItemStore, Snapshot, StagedBookmarkInput, Stats, StoreError,
};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::io::{Read, Write};
use std::path::PathBuf;
use std::sync::{Arc, RwLock};
use tokio::io::AsyncReadExt;
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
pub struct SessionAuth {
    token: Arc<RwLock<String>>,
    path: Option<PathBuf>,
}

impl SessionAuth {
    pub fn new(token: impl Into<String>) -> Self {
        Self {
            token: Arc::new(RwLock::new(token.into())),
            path: None,
        }
    }

    pub fn with_path(token: impl Into<String>, path: PathBuf) -> Self {
        Self {
            token: Arc::new(RwLock::new(token.into())),
            path: Some(path),
        }
    }

    pub fn token(&self) -> String {
        self.token
            .read()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .clone()
    }

    pub fn rotate(&self) -> Result<String, String> {
        use rand::RngCore;
        let mut bytes = [0u8; 32];
        rand::rng().fill_bytes(&mut bytes);
        let token = bytes
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        if let Some(path) = &self.path {
            write_session_token(path, &token).map_err(|err| err.to_string())?;
        }
        *self
            .token
            .write()
            .unwrap_or_else(|poisoned| poisoned.into_inner()) = token.clone();
        Ok(token)
    }
}

fn write_session_token(path: &std::path::Path, token: &str) -> std::io::Result<()> {
    use std::io::Write as _;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let mut file = options.open(path)?;
    file.write_all(token.as_bytes())?;
    file.write_all(b"\n")?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

pub struct ApiState<S: ItemStore> {
    pub service: Arc<ItemService<S>>,
    pub version: &'static str,
    pub auth: SessionAuth,
    pub plugins: PluginRegistry,
    pub bookmarks: Option<Arc<dyn BookmarkStore>>,
}

impl<S: ItemStore> Clone for ApiState<S> {
    fn clone(&self) -> Self {
        Self {
            service: Arc::clone(&self.service),
            version: self.version,
            auth: self.auth.clone(),
            plugins: self.plugins.clone(),
            bookmarks: self.bookmarks.clone(),
        }
    }
}

impl<S: ItemStore> ApiState<S> {
    pub fn new(service: ItemService<S>, version: &'static str, auth: SessionAuth) -> Self {
        Self {
            service: Arc::new(service),
            version,
            auth,
            plugins: PluginRegistry::empty(),
            bookmarks: None,
        }
    }

    pub fn with_plugins(mut self, plugins: PluginRegistry) -> Self {
        self.plugins = plugins;
        self
    }

    pub fn with_bookmarks(mut self, bookmarks: Arc<dyn BookmarkStore>) -> Self {
        self.bookmarks = Some(bookmarks);
        self
    }
}

pub fn router<S>(state: ApiState<S>, web_dir: PathBuf) -> Router
where
    S: ItemStore + 'static,
{
    let index = web_dir.join("index.html");
    let static_files = ServeDir::new(&web_dir).not_found_service(ServeFile::new(index));

    Router::new()
        .route("/health", get(health))
        .route("/api/session", get(session::<S>))
        .route(
            "/rpc",
            post(rpc::<S>).layer(DefaultBodyLimit::max(16 * 1024 * 1024)),
        )
        .route("/api/export", get(export_snapshot::<S>))
        .route("/api/import", post(import_snapshot::<S>))
        .route("/api/stats", get(stats::<S>))
        .route("/api/audit/verify", get(verify_audit::<S>))
        .route("/api/events/stream", get(events_stream))
        .route(
            "/api/assets",
            get(list_assets::<S>)
                .post(upload_asset::<S>)
                .layer(DefaultBodyLimit::max(16 * 1024 * 1024)),
        )
        .route(
            "/api/assets/bundle",
            get(export_asset_bundle::<S>)
                .post(import_asset_bundle::<S>)
                .layer(DefaultBodyLimit::max(64 * 1024 * 1024)),
        )
        .route("/api/assets/{id}/thumbnail", get(get_asset_thumbnail::<S>))
        .route("/api/assets/{id}", get(get_asset::<S>))
        .route("/api/audit/checkpoint", post(create_checkpoint::<S>))
        .route("/api/audit/checkpoints", get(list_checkpoints::<S>))
        .route("/api/audit/checkpoint/verify", post(verify_checkpoint::<S>))
        .with_state(state.clone())
        .layer(middleware::from_fn_with_state(state, require_auth::<S>))
        .fallback_service(static_files)
}

async fn events_stream()
-> Sse<impl futures_util::Stream<Item = Result<Event, std::convert::Infallible>>> {
    let stream = futures_util::stream::unfold(
        tokio::time::interval(std::time::Duration::from_secs(15)),
        |mut interval| async move {
            interval.tick().await;
            Some((
                Ok::<Event, std::convert::Infallible>(
                    Event::default().event("tick").data("refresh"),
                ),
                interval,
            ))
        },
    );
    Sse::new(stream).keep_alive(KeepAlive::default())
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "livehubd",
    }))
}

async fn session<S>(State(state): State<ApiState<S>>) -> Response
where
    S: ItemStore + 'static,
{
    let cookie = format!(
        "livehub_session={}; Path=/; HttpOnly; SameSite=Strict; Max-Age=604800",
        state.auth.token()
    );
    let mut headers = HeaderMap::new();
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    match HeaderValue::from_str(&cookie) {
        Ok(value) => {
            headers.insert(header::SET_COOKIE, value);
            (headers, Json(json!({ "authenticated": true }))).into_response()
        }
        Err(_) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "error": "failed to create session cookie" })),
        )
            .into_response(),
    }
}

async fn require_auth<S>(State(state): State<ApiState<S>>, request: Request, next: Next) -> Response
where
    S: ItemStore + 'static,
{
    let path = request.uri().path();
    let protected = path == "/rpc" || (path.starts_with("/api/") && path != "/api/session");
    if !protected {
        return next.run(request).await;
    }

    let headers = request.headers();
    let expected = state.auth.token();
    let expected = expected.as_bytes();
    let via_bearer = bearer_token(headers).is_some_and(|token| constant_time_eq(token, expected));
    let via_cookie = cookie_value(headers, "livehub_session")
        .is_some_and(|token| constant_time_eq(token, expected));

    if !via_bearer && !via_cookie {
        return (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "authentication required" })),
        )
            .into_response();
    }

    let is_mutation = matches!(
        request.method(),
        &Method::POST | &Method::PUT | &Method::PATCH | &Method::DELETE
    );
    if via_cookie && !via_bearer && is_mutation {
        let csrf = headers
            .get("x-livehub-request")
            .and_then(|value| value.to_str().ok());
        if csrf != Some("1") {
            return (
                StatusCode::FORBIDDEN,
                Json(json!({ "error": "missing X-LiveHub-Request: 1" })),
            )
                .into_response();
        }
    }

    next.run(request).await
}

fn bearer_token(headers: &HeaderMap) -> Option<&str> {
    headers
        .get(header::AUTHORIZATION)?
        .to_str()
        .ok()?
        .strip_prefix("Bearer ")
}

fn cookie_value<'a>(headers: &'a HeaderMap, name: &str) -> Option<&'a str> {
    headers
        .get_all(header::COOKIE)
        .iter()
        .filter_map(|value| value.to_str().ok())
        .flat_map(|value| value.split(';'))
        .find_map(|part| {
            let mut kv = part.trim().splitn(2, '=');
            match (kv.next(), kv.next()) {
                (Some(key), Some(value)) if key == name => Some(value),
                _ => None,
            }
        })
}

fn constant_time_eq(a: &str, b: &[u8]) -> bool {
    let a = a.as_bytes();
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (left, right) in a.iter().zip(b) {
        diff |= left ^ right;
    }
    diff == 0
}

#[derive(Debug, Deserialize)]
struct RpcRequest {
    #[serde(default)]
    jsonrpc: Option<String>,
    #[serde(default)]
    id: Option<Value>,
    method: String,
    #[serde(default)]
    params: Option<Value>,
}

#[derive(Debug, Serialize)]
struct RpcResponse {
    jsonrpc: &'static str,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<RpcError>,
}

impl RpcResponse {
    fn ok(id: Value, result: Value) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: Some(result),
            error: None,
        }
    }

    fn error(id: Value, error: RpcError) -> Self {
        Self {
            jsonrpc: "2.0",
            id,
            result: None,
            error: Some(error),
        }
    }
}

#[derive(Debug, Serialize)]
struct RpcError {
    code: i64,
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    data: Option<Value>,
}

impl RpcError {
    fn new(code: i64, message: impl Into<String>, data: Option<Value>) -> Self {
        Self {
            code,
            message: message.into(),
            data,
        }
    }

    fn invalid_params(message: impl Into<String>) -> Self {
        Self::new(-32602, message, None)
    }

    fn method_not_found(method: &str) -> Self {
        Self::new(-32601, format!("method not found: {method}"), None)
    }

    fn internal(message: impl Into<String>) -> Self {
        Self::new(-32603, message, None)
    }
}

async fn rpc<S>(
    State(state): State<ApiState<S>>,
    Json(request): Json<RpcRequest>,
) -> Json<RpcResponse>
where
    S: ItemStore + 'static,
{
    if request.jsonrpc.as_deref().is_some_and(|v| v != "2.0") {
        return Json(RpcResponse::error(
            request.id.unwrap_or(Value::Null),
            RpcError::new(-32600, "jsonrpc must be \"2.0\"", None),
        ));
    }

    let id = request.id.unwrap_or(Value::Null);
    match dispatch(&state, &request.method, request.params) {
        Ok(result) => Json(RpcResponse::ok(id, result)),
        Err(error) => Json(RpcResponse::error(id, error)),
    }
}

fn dispatch<S: ItemStore + 'static>(
    state: &ApiState<S>,
    method: &str,
    params: Option<Value>,
) -> Result<Value, RpcError> {
    match method {
        "health" => Ok(json!({
            "status": "ok",
            "service": "livehubd",
            "version": state.version,
        })),
        "bookmarks.runs" => {
            let params: BookmarkRunsParams = parse_params(params)?;
            let store = bookmark_store(state)?;
            let runs = store
                .list_import_runs(params.limit.unwrap_or(50).min(200))
                .map_err(map_store_error)?;
            Ok(json!({ "runs": runs }))
        }
        "bookmarks.list" => {
            let params: BookmarkListParams = parse_params(params)?;
            let store = bookmark_store(state)?;
            let filter = BookmarkFilter {
                source_id: params.source_id,
                folder_path: params.folder_path.unwrap_or_default(),
                domain: params.domain,
                status: params.status,
                duplicate_only: params.duplicate_only,
                query: params.query,
                limit: params.limit.unwrap_or(100).min(500),
                offset: params.offset.unwrap_or(0),
            };
            let result = store
                .query_staged_bookmarks(&filter)
                .map_err(map_store_error)?;
            Ok(json!({ "bookmarks": result.bookmarks, "total": result.total }))
        }
        "bookmarks.facets" => {
            let store = bookmark_store(state)?;
            to_value(store.bookmark_facets().map_err(map_store_error)?)
        }
        "bookmarks.update" => {
            let params: BookmarkUpdateParams = parse_params(params)?;
            let store = bookmark_store(state)?;
            if params.ids.is_empty() {
                return Err(RpcError::invalid_params("ids must not be empty"));
            }
            if params.ids.len() > 1000 {
                return Err(RpcError::invalid_params(
                    "ids must contain at most 1000 entries",
                ));
            }
            if let Some(status) = params.status.as_deref()
                && !matches!(status, "new" | "kept" | "ignored")
            {
                return Err(RpcError::invalid_params(
                    "status must be new, kept, or ignored",
                ));
            }
            let tags = params.tags.map(clean_bookmark_labels).transpose()?;
            let collections = params.collections.map(clean_bookmark_labels).transpose()?;
            let updated = store
                .update_staged_bookmarks(
                    &params.ids,
                    params.status.as_deref(),
                    tags,
                    collections,
                    &now_rfc3339(),
                )
                .map_err(map_store_error)?;
            Ok(json!({ "updated": updated }))
        }
        "bookmarks.promote" => {
            let params: BookmarkPromoteParams = parse_params(params)?;
            let store = bookmark_store(state)?.clone();
            if params.ids.is_empty() {
                return Err(RpcError::invalid_params("ids must not be empty"));
            }
            if params.ids.len() > 200 {
                return Err(RpcError::invalid_params(
                    "ids must contain at most 200 entries",
                ));
            }
            to_value(promote_bookmarks(state, store, &params.ids)?)
        }
        "plugins.list" => to_value(state.plugins.catalog()),
        "plugins.run" => {
            let params: PluginRunParams = parse_params(params)?;
            let (plugin, action) = state
                .plugins
                .find_action(&params.plugin_id, &params.action)
                .ok_or_else(|| {
                    RpcError::new(
                        -32014,
                        format!(
                            "plugin action not found: {}/{}",
                            params.plugin_id, params.action
                        ),
                        Some(json!({ "kind": "plugin", "plugin": params.plugin_id, "action": params.action })),
                    )
                })?;
            match action.handler.as_str() {
                "builtin:chrome-bookmarks.import" => {
                    let root = params
                        .params
                        .get("root")
                        .and_then(Value::as_str)
                        .filter(|value| !value.trim().is_empty());
                    let report = run_bookmark_import(state, root)?;
                    to_value(json!({
                        "plugin_id": plugin.id,
                        "action": action.id,
                        "result": report,
                    }))
                }
                "builtin:chrome-bookmarks.scan" => {
                    let root = params
                        .params
                        .get("root")
                        .and_then(Value::as_str)
                        .filter(|value| !value.trim().is_empty());
                    let report = match root {
                        Some(root) => scan_root(std::path::Path::new(root)),
                        None => scan_default(),
                    }
                    .map_err(|error| {
                        RpcError::new(
                            -32014,
                            error.to_string(),
                            Some(json!({ "kind": "plugin", "plugin": plugin.id, "action": action.id })),
                        )
                    })?;
                    to_value(json!({
                        "plugin_id": plugin.id,
                        "action": action.id,
                        "result": report,
                    }))
                }
                _ => Err(RpcError::new(
                    -32014,
                    format!(
                        "plugin action handler is not available in this host: {}",
                        action.handler
                    ),
                    Some(json!({ "kind": "plugin", "plugin": plugin.id, "action": action.id })),
                )),
            }
        }
        "items.create" => {
            let params: CreateParams = parse_params(params)?;
            let item = state
                .service
                .create_with_blocks(params.title, params.body.unwrap_or_default(), params.blocks)
                .map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.import_bulk" => {
            let params: BulkImportParams = parse_params(params)?;
            if params.items.is_empty() || params.items.len() > 10_000 {
                return Err(RpcError::invalid_params(
                    "items must contain 1..=10000 entries",
                ));
            }
            let imported = state
                .service
                .import_items(
                    params
                        .items
                        .into_iter()
                        .map(|item| (item.title, item.body))
                        .collect(),
                )
                .map_err(map_app_error)?;
            to_value(json!({ "imported": imported }))
        }
        "items.history" => {
            let params: GetParams = parse_params(params)?;
            let versions = state.service.history(&params.id).map_err(map_app_error)?;
            to_value(versions)
        }
        "items.restore_version" => {
            let params: RestoreVersionParams = parse_params(params)?;
            let item = state
                .service
                .restore_version(&params.id, params.version)
                .map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.undo" => {
            let params: GetParams = parse_params(params)?;
            let item = state.service.undo(&params.id).map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.update" => {
            let params: UpdateParams = parse_params(params)?;
            let item = state
                .service
                .update_with_metadata(
                    &params.id,
                    params.title,
                    params.body.unwrap_or_default(),
                    MetadataUpdate {
                        tags: params.tags,
                        collections: params.collections,
                        relations: params.relations,
                        blocks: params.blocks,
                    },
                    params.expected_version,
                )
                .map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.archive" => {
            let params: LifecycleParams = parse_params(params)?;
            let item = state
                .service
                .archive(&params.id, params.expected_version)
                .map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.trash" => {
            let params: LifecycleParams = parse_params(params)?;
            let item = state
                .service
                .trash(&params.id, params.expected_version)
                .map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.restore" => {
            let params: LifecycleParams = parse_params(params)?;
            let item = state
                .service
                .restore(&params.id, params.expected_version)
                .map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "items.list" => {
            let params: ListParams = parse_params(params)?;
            let lifecycle = parse_lifecycle(params.lifecycle)?;
            let items = if let Some(collection_id) = params.collection_id.as_deref() {
                state.service.list_filtered_by_collection_id(
                    lifecycle,
                    params.tag.as_deref(),
                    Some(collection_id),
                    params.sort.as_deref(),
                    params.limit,
                )
            } else {
                state.service.list_filtered(
                    lifecycle,
                    params.tag.as_deref(),
                    params.collection.as_deref(),
                    params.sort.as_deref(),
                    params.limit,
                )
            }
            .map_err(map_app_error)?;
            let values: Result<Vec<Value>, RpcError> = items
                .iter()
                .map(|item| item_json(&state.service, state.bookmarks.as_ref(), item))
                .collect();
            to_value(values?)
        }
        "items.search" => {
            let params: SearchParams = parse_params(params)?;
            let lifecycle = parse_lifecycle(params.lifecycle)?;
            let items = state
                .service
                .search(&params.query, lifecycle, params.limit)
                .map_err(map_app_error)?;
            let values: Result<Vec<Value>, RpcError> = items
                .iter()
                .map(|item| item_json(&state.service, state.bookmarks.as_ref(), item))
                .collect();
            to_value(values?)
        }
        "items.facets" => {
            let params: FacetsParams = parse_params(params)?;
            let lifecycle = parse_lifecycle(params.lifecycle)?;
            let facets = state.service.facets(lifecycle).map_err(map_app_error)?;
            to_value(facets)
        }
        "items.search_page" => {
            let params: SearchPageParams = parse_params(params)?;
            let lifecycle = parse_lifecycle(params.lifecycle)?;
            let page = if let Some(cursor) = params.cursor.as_deref() {
                state
                    .service
                    .search_page_cursor(&params.query, lifecycle, cursor, params.limit)
                    .map_err(map_app_error)?
            } else {
                state
                    .service
                    .search_page_sorted(
                        &params.query,
                        lifecycle,
                        params.offset.unwrap_or(0),
                        params.limit,
                        params.sort.as_deref().unwrap_or("relevance"),
                    )
                    .map_err(map_app_error)?
            };
            let mut value = serde_json::to_value(&page)
                .map_err(|err| RpcError::invalid_params(err.to_string()))?;
            if let Some(items) = value.get_mut("items").and_then(Value::as_array_mut) {
                for entry in items {
                    let Some(id) = entry
                        .get("item")
                        .and_then(|item| item.get("id"))
                        .and_then(Value::as_str)
                    else {
                        continue;
                    };
                    let ids = state.service.collection_ids(id).map_err(map_app_error)?;
                    if let Some(item) = entry.get_mut("item").and_then(Value::as_object_mut) {
                        item.insert("collection_ids".to_owned(), json!(ids));
                    }
                }
            }
            Ok(value)
        }
        "items.get" => {
            let params: GetParams = parse_params(params)?;
            let item = state.service.get(&params.id).map_err(map_app_error)?;
            item_json(&state.service, state.bookmarks.as_ref(), &item)
        }
        "events.list" => {
            let params: LimitParams = parse_params(params)?;
            let events: Vec<AuditEvent> = state
                .service
                .recent_events(params.limit)
                .map_err(map_app_error)?;
            to_value(events)
        }
        "data.stats" => {
            let stats: Stats = state.service.stats().map_err(map_app_error)?;
            to_value(stats)
        }
        "connectors.rss" => {
            let params: RssParams = parse_params(params)?;
            let url = params.url.trim();
            if !(url.starts_with("http://") || url.starts_with("https://")) {
                return Err(RpcError::invalid_params("rss url must be http(s)"));
            }
            let response = ureq::get(url).call().map_err(|err| {
                RpcError::new(
                    -32012,
                    "rss fetch failed",
                    Some(json!({ "detail": err.to_string() })),
                )
            })?;
            let body = response.into_body().read_to_string().map_err(|err| {
                RpcError::new(
                    -32012,
                    "rss read failed",
                    Some(json!({ "detail": err.to_string() })),
                )
            })?;
            Ok(json!({ "entries": parse_rss(&body) }))
        }
        "search.rebuild" => {
            let report = state
                .service
                .rebuild_search_report()
                .map_err(map_app_error)?;
            to_value(report)
        }
        "search.rebuild_async" => {
            let status = state.service.start_rebuild();
            to_value(status)
        }
        "search.rebuild_status" => {
            let status = state.service.rebuild_status();
            to_value(status)
        }
        "search.rebuild_cancel" => {
            let status = state.service.cancel_rebuild();
            to_value(status)
        }
        "audit.verify" => {
            let report: AuditVerification = state.service.verify_audit().map_err(map_app_error)?;
            to_value(report)
        }
        "collections.create" => {
            let params: CollectionParams = parse_params(params)?;
            let collection = state
                .service
                .create_collection(&params.name)
                .map_err(map_app_error)?;
            to_value(collection)
        }
        "collections.list" => {
            let collections = state.service.list_collections().map_err(map_app_error)?;
            to_value(collections)
        }
        "collections.rename" => {
            let params: RenameCollectionParams = parse_params(params)?;
            let collection = state
                .service
                .rename_collection(&params.id, &params.name)
                .map_err(map_app_error)?;
            to_value(collection)
        }
        "collections.delete" => {
            let params: CollectionIdParams = parse_params(params)?;
            state
                .service
                .delete_collection(&params.id)
                .map_err(map_app_error)?;
            to_value(serde_json::json!({ "deleted": true }))
        }
        "relations.backlinks" => {
            let params: BacklinkParams = parse_params(params)?;
            let backlinks = state
                .service
                .backlinks(&params.item_id)
                .map_err(map_app_error)?;
            to_value(backlinks)
        }
        "backups.create" => {
            let params: BackupParams = parse_params(params)?;
            let backup = state
                .service
                .create_backup(params.keep)
                .map_err(map_app_error)?;
            to_value(backup)
        }
        "backups.list" => {
            let backups = state.service.list_backups().map_err(map_app_error)?;
            to_value(backups)
        }
        "backups.inspect" => {
            let params: BackupRestoreParams = parse_params(params)?;
            let manifest = state
                .service
                .inspect_backup(&params.name)
                .map_err(map_app_error)?;
            to_value(manifest)
        }
        "sync.apply" => {
            let params: SyncApplyParams = parse_params(params)?;
            let policy = parse_sync_policy(params.conflict_policy.as_deref());
            let report = state
                .service
                .sync_apply(&params.name, policy)
                .map_err(map_app_error)?;
            to_value(report)
        }
        "auth.rotate" => {
            state.auth.rotate().map_err(|err| {
                RpcError::new(
                    -32010,
                    "failed to rotate session key",
                    Some(json!({ "detail": err })),
                )
            })?;
            Ok(json!({ "rotated": true }))
        }
        "sync.peers.list" => {
            let peers = state.service.list_sync_peers().map_err(map_app_error)?;
            to_value(peers)
        }
        "sync.peers.save" => {
            let params: SyncPeerParams = parse_params(params)?;
            let now = now_rfc3339();
            let peer = lh_ports::SyncPeer {
                id: params.id.unwrap_or_else(|| ulid::Ulid::new().to_string()),
                name: params.name,
                url: params.url,
                token: params.token,
                since_seq: params.since_seq.unwrap_or(0),
                remote_head: params.remote_head.unwrap_or(0),
                enabled: params.enabled.unwrap_or(true),
                last_synced_at: params.last_synced_at,
                last_error: params.last_error,
                created_at: now.clone(),
                updated_at: now,
            };
            state.service.save_sync_peer(&peer).map_err(map_app_error)?;
            to_value(peer)
        }
        "sync.peers.delete" => {
            let params: CollectionIdParams = parse_params(params)?;
            state
                .service
                .delete_sync_peer(&params.id)
                .map_err(map_app_error)?;
            Ok(json!({ "deleted": true }))
        }
        "sync.push_peer" => {
            let params: SyncPushParams = parse_params(params)?;
            let peer = state
                .service
                .get_sync_peer(&params.id)
                .map_err(map_app_error)?
                .ok_or_else(|| RpcError::invalid_params("peer not found"))?;
            let url = peer.url.trim_end_matches('/');
            if !(url.starts_with("http://127.0.0.1:") || url.starts_with("http://localhost:")) {
                return Err(RpcError::invalid_params(
                    "peer url must be loopback http://127.0.0.1 or http://localhost",
                ));
            }
            let pack = state.service.sync_pack(0).map_err(map_app_error)?;
            let response = match ureq::post(&format!("{url}/rpc"))
                .header("Authorization", &format!("Bearer {}", peer.token))
                .header("X-LiveHub-Request", "1")
                .send_json(json!({
                    "jsonrpc": "2.0",
                    "id": "sync-push",
                    "method": "sync.apply_pack",
                    "params": { "pack": pack, "conflict_policy": "fields" }
                })) {
                Ok(response) => response,
                Err(err) => {
                    let _ = state.service.update_sync_peer_progress(
                        &peer.id,
                        peer.since_seq,
                        &now_rfc3339(),
                        Some(&err.to_string()),
                    );
                    return Err(RpcError::new(
                        -32013,
                        "sync push failed",
                        Some(json!({ "detail": err.to_string() })),
                    ));
                }
            };
            let body: Value = response.into_body().read_json().map_err(|err| {
                RpcError::new(
                    -32013,
                    "sync push response invalid",
                    Some(json!({ "detail": err.to_string() })),
                )
            })?;
            let remote_head = ureq::post(&format!("{url}/rpc"))
                .header("Authorization", &format!("Bearer {}", peer.token))
                .header("X-LiveHub-Request", "1")
                .send_json(json!({
                    "jsonrpc": "2.0",
                    "id": "sync-ack",
                    "method": "sync.status",
                    "params": {}
                }))
                .ok()
                .and_then(|response| response.into_body().read_json::<Value>().ok())
                .and_then(|body| {
                    body.get("result")
                        .and_then(|result| result.get("head_seq"))
                        .and_then(Value::as_i64)
                });
            if let Some(remote_head) = remote_head {
                let _ = state
                    .service
                    .update_sync_peer_remote_head(&peer.id, remote_head);
            }
            let _ = state.service.update_sync_peer_progress(
                &peer.id,
                peer.since_seq,
                &now_rfc3339(),
                None,
            );
            body.get("result")
                .cloned()
                .ok_or_else(|| RpcError::new(-32013, "sync push peer returned no result", None))
        }
        "sync.pull" => {
            let params: SyncPullParams = parse_params(params)?;
            let peer = params.peer_url.trim_end_matches('/');
            let allowed =
                peer.starts_with("http://127.0.0.1:") || peer.starts_with("http://localhost:");
            if !allowed {
                return Err(RpcError::invalid_params(
                    "peer_url must be loopback http://127.0.0.1 or http://localhost",
                ));
            }
            let response = match ureq::post(&format!("{peer}/rpc"))
                .header("Authorization", &format!("Bearer {}", params.token))
                .header("X-LiveHub-Request", "1")
                .send_json(json!({
                    "jsonrpc": "2.0",
                    "id": "sync-pull",
                    "method": "sync.pack",
                    "params": { "since": params.since.unwrap_or(0) }
                })) {
                Ok(response) => response,
                Err(err) => {
                    if let Some(peer_id) = params.peer_id.as_deref() {
                        let _ = state.service.update_sync_peer_progress(
                            peer_id,
                            params.since.unwrap_or(0),
                            &now_rfc3339(),
                            Some(&err.to_string()),
                        );
                    }
                    return Err(RpcError::new(
                        -32011,
                        "sync pull failed",
                        Some(json!({ "detail": err.to_string() })),
                    ));
                }
            };
            let body: Value = response.into_body().read_json().map_err(|err| {
                RpcError::new(
                    -32011,
                    "sync pull response invalid",
                    Some(json!({ "detail": err.to_string() })),
                )
            })?;
            let result = body
                .get("result")
                .cloned()
                .ok_or_else(|| RpcError::new(-32011, "sync pull peer returned no result", None))?;
            let pack: lh_ports::SyncPack = serde_json::from_value(result).map_err(|err| {
                RpcError::new(
                    -32011,
                    "sync pull pack invalid",
                    Some(json!({ "detail": err.to_string() })),
                )
            })?;
            let snapshot = lh_ports::Snapshot {
                schema_version: lh_ports::SNAPSHOT_SCHEMA_VERSION,
                exported_at: "remote".to_owned(),
                items: pack.items,
                events: pack.events,
                assets: Vec::new(),
                bookmarks: Default::default(),
            };
            let policy = parse_sync_policy(params.conflict_policy.as_deref());
            let report = state
                .service
                .sync_apply_snapshot(&snapshot, policy)
                .map_err(map_app_error)?;
            if let Some(peer_id) = params.peer_id.as_deref() {
                let _ = state.service.update_sync_peer_progress(
                    peer_id,
                    pack.to_seq,
                    &now_rfc3339(),
                    None,
                );
            }
            to_value(report)
        }
        "sync.pack" => {
            let params: SyncPackParams = parse_params(params)?;
            let pack = state
                .service
                .sync_pack(params.since.unwrap_or(0))
                .map_err(map_app_error)?;
            to_value(pack)
        }
        "sync.apply_pack" => {
            let params: SyncApplyPackParams = parse_params(params)?;
            let policy = parse_sync_policy(params.conflict_policy.as_deref());
            let snapshot = lh_ports::Snapshot {
                schema_version: lh_ports::SNAPSHOT_SCHEMA_VERSION,
                exported_at: "remote".to_owned(),
                items: params.pack.items,
                events: params.pack.events,
                assets: Vec::new(),
                bookmarks: Default::default(),
            };
            let report = state
                .service
                .sync_apply_snapshot_choices(
                    &snapshot,
                    policy,
                    params.field_choices.as_deref().unwrap_or(&[]),
                )
                .map_err(map_app_error)?;
            to_value(report)
        }
        "sync.status" => {
            let status = state.service.sync_status().map_err(map_app_error)?;
            to_value(status)
        }
        "sync.apply_snapshot" => {
            let params: SyncSnapshotParams = parse_params(params)?;
            let policy = parse_sync_policy(params.conflict_policy.as_deref());
            let report = state
                .service
                .sync_apply_snapshot(&params.snapshot, policy)
                .map_err(map_app_error)?;
            to_value(report)
        }
        "sync.plan" => {
            let params: BackupRestoreParams = parse_params(params)?;
            let plan = state
                .service
                .sync_plan(&params.name)
                .map_err(map_app_error)?;
            to_value(plan)
        }
        "backups.restore" => {
            let params: BackupRestoreParams = parse_params(params)?;
            let report = state
                .service
                .restore_backup(
                    &params.name,
                    params.replace,
                    params.merge,
                    params.overwrite_conflicts,
                    params.plan_token.as_deref(),
                )
                .map_err(map_app_error)?;
            to_value(report)
        }
        "diagnostics.get" => {
            let diagnostics = state.service.diagnostics().map_err(map_app_error)?;
            to_value(diagnostics)
        }
        "views.list" => {
            let views = state.service.list_views().map_err(map_app_error)?;
            to_value(views)
        }
        "views.create" => {
            let params: ViewParams = parse_params(params)?;
            let lifecycle = parse_lifecycle(params.lifecycle)?;
            let view = state
                .service
                .create_view(
                    &params.name,
                    &params.query,
                    lifecycle,
                    params.tag,
                    params.collection,
                    params.sort.as_deref().unwrap_or("updated"),
                    params.layout.as_deref(),
                    params.columns.as_deref(),
                )
                .map_err(map_app_error)?;
            to_value(view)
        }
        "views.delete" => {
            let params: CollectionIdParams = parse_params(params)?;
            state
                .service
                .delete_view(&params.id)
                .map_err(map_app_error)?;
            to_value(serde_json::json!({ "deleted": true }))
        }
        "assets.upload" => {
            let params: AssetUploadParams = parse_params(params)?;
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(params.data)
                .map_err(|_| RpcError::invalid_params("invalid base64 asset data"))?;
            let asset = state
                .service
                .upload_asset(&params.name, &params.mime, &bytes)
                .map_err(map_app_error)?;
            to_value(asset_json(&asset))
        }
        "assets.gc" => {
            let removed = state.service.gc_assets().map_err(map_app_error)?;
            to_value(json!({ "removed": removed }))
        }
        "assets.list" => {
            let params: LimitParams = parse_params(params)?;
            let assets = state
                .service
                .list_assets(params.limit)
                .map_err(map_app_error)?;
            to_value(
                assets
                    .into_iter()
                    .map(|asset| asset_json(&asset))
                    .collect::<Vec<_>>(),
            )
        }
        "audit.checkpoint" => {
            let params: CheckpointParams = parse_params(params)?;
            let checkpoint = state
                .service
                .create_checkpoint(params.note)
                .map_err(map_app_error)?;
            to_value(checkpoint)
        }
        "audit.checkpoints" => {
            let params: LimitParams = parse_params(params)?;
            let checkpoints = state
                .service
                .list_checkpoints(params.limit)
                .map_err(map_app_error)?;
            to_value(checkpoints)
        }
        "audit.verify_checkpoint" => {
            let checkpoint: AuditCheckpoint = parse_params(params)?;
            let verification = state
                .service
                .verify_checkpoint(&checkpoint)
                .map_err(map_app_error)?;
            to_value(verification)
        }
        "data.export" => {
            let snapshot = state.service.export().map_err(map_app_error)?;
            to_value(snapshot)
        }
        "data.import" => {
            let snapshot: Snapshot = parse_params(params)?;
            let report: ImportReport = state.service.import(&snapshot).map_err(map_app_error)?;
            to_value(report)
        }
        _ => Err(RpcError::method_not_found(method)),
    }
}

fn clean_bookmark_labels(values: Vec<String>) -> Result<Vec<String>, RpcError> {
    let mut labels = Vec::new();
    for value in values {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        if value.chars().count() > 64 {
            return Err(RpcError::invalid_params("label is too long"));
        }
        if !labels.iter().any(|label| label == value) {
            labels.push(value.to_owned());
        }
    }
    if labels.len() > 50 {
        return Err(RpcError::invalid_params("too many labels"));
    }
    Ok(labels)
}

fn promote_bookmarks<S: ItemStore + 'static>(
    state: &ApiState<S>,
    store: Arc<dyn BookmarkStore>,
    ids: &[String],
) -> Result<Value, RpcError> {
    let mut promoted = Vec::new();
    let mut skipped = Vec::new();
    for id in ids {
        let Some(entry) = store.get_staged_bookmark(id).map_err(map_store_error)? else {
            skipped.push(json!({ "id": id, "reason": "not_found" }));
            continue;
        };
        if entry.item_id.is_some() {
            skipped.push(json!({ "id": id, "reason": "already_promoted" }));
            continue;
        }
        let url = entry.url_raw.trim().to_owned();
        let title = if entry.title.trim().is_empty() {
            if entry.domain.trim().is_empty() {
                url.clone()
            } else {
                entry.domain.clone()
            }
        } else {
            entry.title.trim().to_owned()
        };
        let blocks = if url.starts_with("http://") || url.starts_with("https://") {
            BlockDocument::new(vec![
                Block::new(BlockKind::Paragraph, url.clone()).with_mark(InlineMark::link(
                    0,
                    url.chars().count(),
                    url.clone(),
                )),
            ])
        } else {
            BlockDocument::empty()
        };
        let created = state
            .service
            .create_with_blocks(title.clone(), url.clone(), Some(blocks.clone()))
            .map_err(map_app_error)?;
        let item = if !entry.target_tags.is_empty() || !entry.target_collections.is_empty() {
            state
                .service
                .update_with_metadata(
                    &created.id,
                    title,
                    created.body.clone(),
                    MetadataUpdate {
                        tags: Some(entry.target_tags.clone()),
                        collections: Some(entry.target_collections.clone()),
                        relations: None,
                        blocks: Some(blocks),
                    },
                    created.version,
                )
                .map_err(map_app_error)?
        } else {
            created
        };
        if store
            .mark_bookmark_promoted(&entry.id, &item.id, &now_rfc3339())
            .map_err(map_store_error)?
            .is_none()
        {
            skipped
                .push(json!({ "id": id, "reason": "not_found_after_create", "item_id": item.id }));
            continue;
        }
        promoted.push(json!({
            "bookmark_id": entry.id,
            "item_id": item.id,
            "title": item.title,
        }));
    }
    Ok(json!({ "promoted": promoted, "skipped": skipped }))
}

fn bookmark_store<S: ItemStore>(state: &ApiState<S>) -> Result<&Arc<dyn BookmarkStore>, RpcError> {
    state.bookmarks.as_ref().ok_or_else(|| {
        RpcError::new(
            -32014,
            "bookmark staging store is not configured",
            Some(json!({ "kind": "plugin" })),
        )
    })
}

fn map_store_error(error: StoreError) -> RpcError {
    RpcError::new(
        -32002,
        error.to_string(),
        Some(json!({ "kind": "storage", "detail": error.to_string() })),
    )
}

fn bookmark_url_key(url: &str) -> String {
    url.trim()
        .split('#')
        .next()
        .unwrap_or(url)
        .trim_end_matches('/')
        .to_owned()
}

fn run_bookmark_import<S: ItemStore>(
    state: &ApiState<S>,
    root: Option<&str>,
) -> Result<Value, RpcError> {
    let store = bookmark_store(state)?;
    let output = match root {
        Some(root) => scan_root_full(std::path::Path::new(root)),
        None => scan_default_full(),
    }
    .map_err(|error| RpcError::new(-32014, error.to_string(), Some(json!({ "kind": "plugin" }))))?;
    let now = now_rfc3339();
    let mut grouped: std::collections::BTreeMap<String, (Option<String>, Vec<ScannedBookmark>)> =
        std::collections::BTreeMap::new();
    for entry in output.entries {
        grouped
            .entry(entry.profile.clone())
            .or_insert_with(|| (entry.profile_name.clone(), Vec::new()))
            .1
            .push(entry);
    }
    let mut profiles = Vec::new();
    let mut total_inserted = 0usize;
    let mut total_updated = 0usize;
    let mut total_skipped = 0usize;
    for (profile, (profile_name, entries)) in grouped {
        let source = store
            .ensure_import_source(
                "chrome-json",
                &profile,
                &profile,
                profile_name.as_deref(),
                &now,
            )
            .map_err(map_store_error)?;
        let run = store
            .start_import_run(&source.id, entries.len(), &now)
            .map_err(map_store_error)?;
        let inputs = entries
            .iter()
            .map(|entry| StagedBookmarkInput {
                external_id: entry.external_id.clone(),
                root: entry.root.clone(),
                folder_path: entry.folder_path.clone(),
                title: entry.title.clone(),
                url: entry.url.clone(),
                url_key: bookmark_url_key(&entry.url),
                domain: entry.domain.clone(),
                date_added: entry.date_added.clone(),
                date_last_used: entry.date_last_used.clone(),
            })
            .collect::<Vec<_>>();
        let batch = match store.import_bookmark_batch(&run.id, &inputs, &now) {
            Ok(batch) => batch,
            Err(error) => {
                let _ = store.finish_import_run(&run.id, "failed", Some(&error.to_string()), &now);
                return Err(map_store_error(error));
            }
        };
        let finished = store
            .finish_import_run(&run.id, "completed", None, &now)
            .map_err(map_store_error)?;
        total_inserted += batch.inserted;
        total_updated += batch.updated;
        total_skipped += batch.skipped;
        profiles.push(json!({
            "profile": profile,
            "display_name": profile_name,
            "source_id": source.id,
            "run_id": finished.id,
            "total": entries.len(),
            "inserted": batch.inserted,
            "updated": batch.updated,
            "skipped": batch.skipped,
        }));
    }
    Ok(json!({
        "root": output.report.root,
        "profiles": profiles,
        "total": total_inserted + total_updated + total_skipped,
        "inserted": total_inserted,
        "updated": total_updated,
        "skipped": total_skipped,
        "warnings": output.report.warnings,
    }))
}

fn parse_params<T: DeserializeOwned>(params: Option<Value>) -> Result<T, RpcError> {
    let value = params.unwrap_or_else(|| json!({}));
    serde_json::from_value(value).map_err(|err| RpcError::invalid_params(err.to_string()))
}

fn parse_lifecycle(value: Option<String>) -> Result<Option<Lifecycle>, RpcError> {
    match value.as_deref() {
        None => Ok(Some(Lifecycle::Active)),
        Some("all") => Ok(None),
        Some(other) => other
            .parse::<Lifecycle>()
            .map(Some)
            .map_err(|err| RpcError::invalid_params(err.to_string())),
    }
}

fn to_value<T: Serialize>(value: T) -> Result<Value, RpcError> {
    serde_json::to_value(value).map_err(|err| RpcError::internal(err.to_string()))
}

fn map_app_error(error: AppError) -> RpcError {
    match error {
        AppError::Domain(DomainError::NotFound(id)) => {
            RpcError::new(-32004, format!("item not found: {id}"), None)
        }
        AppError::Domain(DomainError::VersionConflict { expected, actual }) => RpcError::new(
            -32005,
            format!("version conflict: expected {expected}, actual {actual}"),
            Some(json!({ "kind": "version_conflict", "expected": expected, "actual": actual })),
        ),
        AppError::Domain(DomainError::InvalidTransition { from, action }) => RpcError::new(
            -32006,
            format!("cannot {action} an item in {from} state"),
            Some(json!({ "kind": "invalid_transition", "from": from.as_str(), "action": action })),
        ),
        AppError::Domain(err) => RpcError::new(
            -32001,
            err.to_string(),
            Some(json!({ "kind": "validation" })),
        ),
        AppError::Store(err) => RpcError::new(
            -32002,
            err.to_string(),
            Some(json!({ "kind": "storage", "detail": err.to_string() })),
        ),
        AppError::Search(err) => RpcError::new(
            -32003,
            err.to_string(),
            Some(json!({ "kind": "search", "detail": err.to_string() })),
        ),
        AppError::NotFound(id) => RpcError::new(-32004, format!("item not found: {id}"), None),
        AppError::EmptyQuery => RpcError::invalid_params("query must not be empty"),
        AppError::InvalidCollection => RpcError::invalid_params("invalid collection name"),
        AppError::CollectionExists(name) => RpcError::new(
            -32010,
            format!("collection already exists: {name}"),
            Some(json!({ "kind": "collection_exists", "name": name })),
        ),
        AppError::InvalidAsset => RpcError::invalid_params("invalid asset"),
        AppError::InvalidView => RpcError::invalid_params("invalid saved view"),
        AppError::NoHistory => RpcError::invalid_params("item has no previous version"),
        AppError::EncryptionFailed => RpcError::invalid_params("bundle encryption failed"),
        AppError::StaleManifest => RpcError::new(
            -32009,
            "restore preview is stale; inspect the backup again",
            Some(json!({ "kind": "stale_manifest" })),
        ),
        AppError::EmptyDecision => RpcError::internal("domain decision produced no events"),
        AppError::InvalidCursor => RpcError::invalid_params("invalid search cursor"),
        AppError::StaleCursor => RpcError::new(
            -32008,
            "search index changed; cursor is stale",
            Some(json!({ "kind": "stale_cursor" })),
        ),
    }
}

#[derive(Debug, Deserialize)]
struct BookmarkRunsParams {
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct BookmarkListParams {
    source_id: Option<String>,
    folder_path: Option<Vec<String>>,
    domain: Option<String>,
    status: Option<String>,
    #[serde(default)]
    duplicate_only: bool,
    query: Option<String>,
    limit: Option<usize>,
    offset: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct BookmarkUpdateParams {
    ids: Vec<String>,
    status: Option<String>,
    tags: Option<Vec<String>>,
    collections: Option<Vec<String>>,
}

#[derive(Debug, Deserialize)]
struct BookmarkPromoteParams {
    ids: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct PluginRunParams {
    plugin_id: String,
    action: String,
    #[serde(default)]
    params: Value,
}

#[derive(Debug, Deserialize)]
struct CreateParams {
    title: String,
    body: Option<String>,
    blocks: Option<BlockDocument>,
}

#[derive(Debug, Deserialize)]
struct UpdateParams {
    id: String,
    title: String,
    body: Option<String>,
    tags: Option<Vec<String>>,
    collections: Option<Vec<String>>,
    relations: Option<Vec<ItemRelation>>,
    blocks: Option<BlockDocument>,
    expected_version: u64,
}

#[derive(Debug, Deserialize)]
struct LifecycleParams {
    id: String,
    expected_version: u64,
}

#[derive(Debug, Default, Deserialize)]
struct LimitParams {
    limit: Option<usize>,
}

#[derive(Debug, Default, Deserialize)]
struct ListParams {
    lifecycle: Option<String>,
    tag: Option<String>,
    collection: Option<String>,
    collection_id: Option<String>,
    sort: Option<String>,
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct SearchParams {
    query: String,
    lifecycle: Option<String>,
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct FacetsParams {
    lifecycle: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SearchPageParams {
    query: String,
    lifecycle: Option<String>,
    cursor: Option<String>,
    offset: Option<usize>,
    limit: Option<usize>,
    sort: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GetParams {
    id: String,
}

#[derive(Debug, Deserialize)]
struct RestoreVersionParams {
    id: String,
    version: u64,
}

#[derive(Debug, Default, Deserialize)]
struct CheckpointParams {
    note: Option<String>,
}

#[derive(Debug, Deserialize)]
struct CollectionParams {
    name: String,
}

#[derive(Debug, Default, Deserialize)]
struct BackupParams {
    keep: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct SyncApplyParams {
    name: String,
    conflict_policy: Option<String>,
}

fn parse_sync_policy(policy: Option<&str>) -> lh_ports::SyncConflictPolicy {
    match policy {
        Some("theirs") => lh_ports::SyncConflictPolicy::Theirs,
        Some("fields") | Some("merge") => lh_ports::SyncConflictPolicy::Fields,
        Some("lww") => lh_ports::SyncConflictPolicy::Lww,
        Some("field_lww") => lh_ports::SyncConflictPolicy::FieldLww,
        _ => lh_ports::SyncConflictPolicy::Skip,
    }
}

#[derive(Debug, Deserialize)]
struct RssParams {
    url: String,
}

fn parse_rss(xml: &str) -> Vec<serde_json::Value> {
    let mut entries = Vec::new();
    for item in xml.split("<item").skip(1).take(50) {
        let title = xml_tag(item, "title").unwrap_or_else(|| "Untitled".to_owned());
        let link = xml_tag(item, "link").unwrap_or_default();
        let description = xml_tag(item, "description").unwrap_or_default();
        let body = if description.is_empty() {
            link.clone()
        } else {
            format!("{description}\n\n{link}")
        };
        entries.push(json!({ "title": title, "body": body }));
    }
    entries
}

fn xml_tag(fragment: &str, tag: &str) -> Option<String> {
    let start = fragment.find(&format!("<{tag}>"))? + tag.len() + 2;
    let end = fragment[start..].find(&format!("</{tag}>"))? + start;
    Some(
        fragment[start..end]
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">")
            .replace("&quot;", "\"")
            .replace("&apos;", "'")
            .trim()
            .to_owned(),
    )
}

#[derive(Debug, Deserialize)]
struct SyncPeerParams {
    id: Option<String>,
    name: String,
    url: String,
    token: String,
    since_seq: Option<i64>,
    remote_head: Option<i64>,
    enabled: Option<bool>,
    last_synced_at: Option<String>,
    last_error: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SyncPushParams {
    id: String,
}

#[derive(Debug, Deserialize)]
struct SyncPullParams {
    peer_url: String,
    token: String,
    since: Option<i64>,
    conflict_policy: Option<String>,
    peer_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SyncPackParams {
    since: Option<i64>,
}

#[derive(Debug, Deserialize)]
struct SyncApplyPackParams {
    pack: lh_ports::SyncPack,
    conflict_policy: Option<String>,
    field_choices: Option<Vec<lh_ports::SyncFieldChoice>>,
}

#[derive(Debug, Deserialize)]
struct SyncSnapshotParams {
    snapshot: lh_ports::Snapshot,
    conflict_policy: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BackupRestoreParams {
    name: String,
    #[serde(default)]
    replace: bool,
    #[serde(default)]
    merge: bool,
    #[serde(default)]
    overwrite_conflicts: bool,
    plan_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct BulkImportParams {
    items: Vec<BulkItem>,
}

#[derive(Debug, Deserialize)]
struct BulkItem {
    title: String,
    body: String,
}

#[derive(Debug, Deserialize)]
struct ViewParams {
    name: String,
    #[serde(default)]
    query: String,
    lifecycle: Option<String>,
    tag: Option<String>,
    collection: Option<String>,
    sort: Option<String>,
    layout: Option<String>,
    columns: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AssetUploadParams {
    name: String,
    #[serde(default)]
    mime: String,
    data: String,
}

#[derive(Debug, Deserialize)]
struct RenameCollectionParams {
    id: String,
    name: String,
}

#[derive(Debug, Deserialize)]
struct CollectionIdParams {
    id: String,
}

#[derive(Debug, Deserialize)]
struct BacklinkParams {
    item_id: String,
}

async fn export_snapshot<S>(State(state): State<ApiState<S>>) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.export() {
        Ok(snapshot) => match serde_json::to_vec_pretty(&snapshot) {
            Ok(body) => {
                let mut headers = HeaderMap::new();
                headers.insert(
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("application/json; charset=utf-8"),
                );
                headers.insert(
                    header::CONTENT_DISPOSITION,
                    HeaderValue::from_static("attachment; filename=\"livehub-snapshot.json\""),
                );
                (headers, body).into_response()
            }
            Err(err) => api_error(AppError::Store(StoreError::Serialization(err.to_string()))),
        },
        Err(err) => api_error(err),
    }
}

async fn import_snapshot<S>(
    State(state): State<ApiState<S>>,
    Json(snapshot): Json<Snapshot>,
) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.import(&snapshot) {
        Ok(report) => Json(report).into_response(),
        Err(err) => api_error(err),
    }
}

async fn stats<S>(State(state): State<ApiState<S>>) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.stats() {
        Ok(stats) => Json(stats).into_response(),
        Err(err) => api_error(err),
    }
}

async fn verify_audit<S>(State(state): State<ApiState<S>>) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.verify_audit() {
        Ok(report) => Json(report).into_response(),
        Err(err) => api_error(err),
    }
}

fn item_json<S: ItemStore + 'static>(
    service: &lh_app::ItemService<S>,
    bookmarks: Option<&Arc<dyn BookmarkStore>>,
    item: &lh_domain::Item,
) -> Result<Value, RpcError> {
    let mut value =
        serde_json::to_value(item).map_err(|err| RpcError::invalid_params(err.to_string()))?;
    let ids = service.collection_ids(&item.id).map_err(map_app_error)?;
    if let Some(object) = value.as_object_mut() {
        object.insert("collection_ids".to_owned(), json!(ids));
        if let Some(store) = bookmarks
            && let Ok(Some(source)) = store.bookmark_for_item(&item.id)
        {
            object.insert(
                "bookmark_source".to_owned(),
                json!({
                    "bookmark_id": source.id,
                    "source_id": source.source_id,
                    "url": source.url_raw,
                    "folder_path": source.folder_path,
                    "root": source.root,
                }),
            );
        }
    }
    Ok(value)
}

fn asset_json(asset: &Asset) -> Value {
    json!({
        "id": asset.id,
        "name": asset.name,
        "mime": asset.mime,
        "size": asset.size,
        "created_at": asset.created_at,
        "url": format!("/api/assets/{}", asset.id),
        "thumbnail_url": format!("/api/assets/{}/thumbnail", asset.id),
    })
}

async fn upload_asset<S>(
    State(state): State<ApiState<S>>,
    Json(params): Json<AssetUploadParams>,
) -> Response
where
    S: ItemStore + 'static,
{
    let bytes = match base64::engine::general_purpose::STANDARD.decode(params.data) {
        Ok(bytes) => bytes,
        Err(_) => return api_error(AppError::InvalidAsset),
    };
    match state
        .service
        .upload_asset(&params.name, &params.mime, &bytes)
    {
        Ok(asset) => Json(asset_json(&asset)).into_response(),
        Err(err) => api_error(err),
    }
}

async fn list_assets<S>(State(state): State<ApiState<S>>) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.list_assets(Some(100)) {
        Ok(assets) => Json(
            assets
                .into_iter()
                .map(|asset| asset_json(&asset))
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(err) => api_error(err),
    }
}

async fn export_asset_bundle<S>(
    State(state): State<ApiState<S>>,
    Query(query): Query<BundleQuery>,
    headers: HeaderMap,
) -> Response
where
    S: ItemStore + 'static,
{
    let assets = match state.service.list_assets(Some(100_000)) {
        Ok(assets) => assets,
        Err(err) => return api_error(err),
    };
    let mut files: Vec<(String, Vec<u8>)> = Vec::with_capacity(assets.len() + 1);
    let mut manifest = Vec::new();
    for asset in &assets {
        match state.service.get_asset(&asset.id) {
            Ok((_, bytes)) => {
                manifest.push(json!({
                    "id": asset.id,
                    "name": asset.name,
                    "mime": asset.mime,
                    "size": asset.size,
                    "created_at": asset.created_at,
                }));
                files.push((format!("assets/{}", asset.id), bytes));
            }
            Err(err) => return api_error(err),
        }
    }
    let manifest = serde_json::to_vec_pretty(&json!({
        "schema_version": 1,
        "assets": manifest,
    }))
    .unwrap_or_default();
    files.push(("manifest.json".to_owned(), manifest));

    if query.disk == Some(1) {
        return disk_bundle_response(files).await;
    }

    let bytes = build_tar(&files);
    let (mut content_type, mut filename, mut body) = if query.gzip == Some(1) {
        let mut encoder = GzEncoder::new(Vec::new(), Compression::default());
        if encoder.write_all(&bytes).is_err() {
            return api_error(AppError::InvalidAsset);
        }
        let compressed = match encoder.finish() {
            Ok(bytes) => bytes,
            Err(_) => return api_error(AppError::InvalidAsset),
        };
        ("application/gzip", "livehub-assets.tar.gz", compressed)
    } else {
        ("application/x-tar", "livehub-assets.tar", bytes)
    };
    if query.encrypt == Some(1) {
        let Some(passphrase) = headers
            .get("x-livehub-passphrase")
            .and_then(|value| value.to_str().ok())
        else {
            return api_error(AppError::EncryptionFailed);
        };
        let encryptor =
            age::Encryptor::with_user_passphrase(SecretString::from(passphrase.to_owned()));
        let mut encrypted = Vec::new();
        let Ok(mut writer) = encryptor.wrap_output(&mut encrypted) else {
            return api_error(AppError::EncryptionFailed);
        };
        if writer.write_all(&body).is_err() || writer.finish().is_err() {
            return api_error(AppError::EncryptionFailed);
        }
        content_type = "application/age";
        filename = "livehub-assets.tar.age";
        body = encrypted;
    }
    let headers = [
        (header::CONTENT_TYPE, HeaderValue::from_static(content_type)),
        (
            header::CONTENT_DISPOSITION,
            HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
                .unwrap_or_else(|_| HeaderValue::from_static("attachment")),
        ),
    ];
    if query.stream == Some(1) {
        let chunks: Vec<Result<Bytes, std::convert::Infallible>> = body
            .chunks(64 * 1024)
            .map(|chunk| Ok(Bytes::copy_from_slice(chunk)))
            .collect();
        (headers, Body::from_stream(stream::iter(chunks))).into_response()
    } else {
        (headers, Bytes::from(body)).into_response()
    }
}

async fn import_asset_bundle<S>(
    State(state): State<ApiState<S>>,
    headers: HeaderMap,
    body: Bytes,
) -> Response
where
    S: ItemStore + 'static,
{
    let decrypted = if body.starts_with(b"age-encryption.org") {
        let Some(passphrase) = headers
            .get("x-livehub-passphrase")
            .and_then(|value| value.to_str().ok())
        else {
            return api_error(AppError::EncryptionFailed);
        };
        let Ok(decryptor) = age::Decryptor::new(&body[..]) else {
            return api_error(AppError::EncryptionFailed);
        };
        let identity = age::scrypt::Identity::new(SecretString::from(passphrase.to_owned()));
        let Ok(mut reader) = decryptor.decrypt(std::iter::once(&identity as _)) else {
            return api_error(AppError::EncryptionFailed);
        };
        let mut out = Vec::new();
        if reader.read_to_end(&mut out).is_err() {
            return api_error(AppError::EncryptionFailed);
        }
        out
    } else {
        body.to_vec()
    };
    let raw = if decrypted.starts_with(&[0x1f, 0x8b]) {
        let mut decoder = GzDecoder::new(&decrypted[..]);
        let mut out = Vec::new();
        if decoder.read_to_end(&mut out).is_err() {
            return api_error(AppError::InvalidAsset);
        }
        out
    } else {
        decrypted
    };
    let files = match parse_tar(&raw) {
        Ok(files) => files,
        Err(_) => return api_error(AppError::InvalidAsset),
    };
    let manifest: serde_json::Value = files
        .iter()
        .find(|(name, _)| name == "manifest.json")
        .and_then(|(_, bytes)| serde_json::from_slice(bytes).ok())
        .unwrap_or_else(|| json!({ "assets": [] }));
    let assets = manifest
        .get("assets")
        .and_then(|value| value.as_array())
        .cloned()
        .unwrap_or_default();
    let mut imported = 0usize;
    for (name, data) in &files {
        let Some(id) = name.strip_prefix("assets/") else {
            continue;
        };
        let meta = assets
            .iter()
            .find(|asset| asset.get("id").and_then(|value| value.as_str()) == Some(id));
        let asset_name = meta
            .and_then(|asset| asset.get("name"))
            .and_then(|value| value.as_str())
            .unwrap_or(id);
        let mime = meta
            .and_then(|asset| asset.get("mime"))
            .and_then(|value| value.as_str())
            .unwrap_or("application/octet-stream");
        match state.service.upload_asset(asset_name, mime, data) {
            Ok(asset) if asset.id == id => imported += 1,
            _ => return api_error(AppError::InvalidAsset),
        }
    }
    Json(json!({ "imported": imported })).into_response()
}

fn parse_tar(bytes: &[u8]) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut files = Vec::new();
    let mut offset = 0usize;
    while offset + 512 <= bytes.len() {
        let header = &bytes[offset..offset + 512];
        if header.iter().all(|byte| *byte == 0) {
            break;
        }
        let name_end = header[..100]
            .iter()
            .position(|byte| *byte == 0)
            .unwrap_or(100);
        let name = String::from_utf8_lossy(&header[..name_end]).to_string();
        let size_text = String::from_utf8_lossy(&header[124..136]);
        let size = usize::from_str_radix(size_text.trim_matches(char::from(0)).trim(), 8)
            .map_err(|_| "invalid tar size".to_owned())?;
        offset += 512;
        if offset + size > bytes.len() {
            return Err("truncated tar".to_owned());
        }
        files.push((name, bytes[offset..offset + size].to_vec()));
        offset += size;
        offset += (512 - (size % 512)) % 512;
    }
    Ok(files)
}

#[derive(Debug, Default, Deserialize)]
struct BundleQuery {
    gzip: Option<u8>,
    stream: Option<u8>,
    encrypt: Option<u8>,
    disk: Option<u8>,
}

async fn disk_bundle_response(files: Vec<(String, Vec<u8>)>) -> Response {
    let temp = match tempfile::NamedTempFile::new() {
        Ok(temp) => temp,
        Err(_) => return api_error(AppError::InvalidAsset),
    };
    {
        let mut writer = std::io::BufWriter::new(temp.as_file());
        for (name, data) in &files {
            if write_tar_entry(&mut writer, name, data).is_err() {
                return api_error(AppError::InvalidAsset);
            }
        }
        if writer.write_all(&[0u8; 1024]).is_err() || writer.flush().is_err() {
            return api_error(AppError::InvalidAsset);
        }
    }
    let (_kept, path) = match temp.keep() {
        Ok(pair) => pair,
        Err(_) => return api_error(AppError::InvalidAsset),
    };
    let file = match tokio::fs::File::open(&path).await {
        Ok(file) => file,
        Err(_) => return api_error(AppError::InvalidAsset),
    };
    let stream = stream::unfold((file, path, false), |(mut file, path, done)| async move {
        if done {
            let _ = std::fs::remove_file(&path);
            return None;
        }
        let mut buffer = vec![0u8; 64 * 1024];
        match file.read(&mut buffer).await {
            Ok(0) => {
                let _ = std::fs::remove_file(&path);
                None
            }
            Ok(read) => {
                buffer.truncate(read);
                Some((
                    Ok::<Bytes, std::io::Error>(Bytes::from(buffer)),
                    (file, path, false),
                ))
            }
            Err(err) => {
                let _ = std::fs::remove_file(&path);
                Some((Err(err), (file, path, true)))
            }
        }
    });
    (
        [
            (
                header::CONTENT_TYPE,
                HeaderValue::from_static("application/x-tar"),
            ),
            (
                header::CONTENT_DISPOSITION,
                HeaderValue::from_static("attachment; filename=\"livehub-assets.tar\""),
            ),
        ],
        Body::from_stream(stream),
    )
        .into_response()
}

fn write_tar_entry<W: Write>(writer: &mut W, name: &str, data: &[u8]) -> std::io::Result<()> {
    let mut header = [0u8; 512];
    let name_bytes = name.as_bytes();
    let copy = name_bytes.len().min(100);
    header[..copy].copy_from_slice(&name_bytes[..copy]);
    header[100..108].copy_from_slice(b"0000644\0");
    header[108..116].copy_from_slice(b"0000000\0");
    header[116..124].copy_from_slice(b"0000000\0");
    header[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
    header[136..148].copy_from_slice(b"00000000000\0");
    header[148..156].copy_from_slice(b"        ");
    header[156] = b'0';
    header[257..263].copy_from_slice(b"ustar\0");
    header[263..265].copy_from_slice(b"00");
    header[265..269].copy_from_slice(b"user");
    header[297..302].copy_from_slice(b"group");
    let checksum: u32 = header.iter().map(|byte| *byte as u32).sum();
    header[148..156].copy_from_slice(format!("{checksum:06o}\0 ").as_bytes());
    writer.write_all(&header)?;
    writer.write_all(data)?;
    let padding = (512 - (data.len() % 512)) % 512;
    writer.write_all(&vec![0u8; padding])
}

fn build_tar(files: &[(String, Vec<u8>)]) -> Vec<u8> {
    let mut out = Vec::new();
    for (name, data) in files {
        let mut header = [0u8; 512];
        let name_bytes = name.as_bytes();
        let copy = name_bytes.len().min(100);
        header[..copy].copy_from_slice(&name_bytes[..copy]);
        header[100..108].copy_from_slice(b"0000644\0");
        header[108..116].copy_from_slice(b"0000000\0");
        header[116..124].copy_from_slice(b"0000000\0");
        header[124..136].copy_from_slice(format!("{:011o}\0", data.len()).as_bytes());
        header[136..148].copy_from_slice(b"00000000000\0");
        header[148..156].copy_from_slice(b"        ");
        header[156] = b'0';
        header[257..263].copy_from_slice(b"ustar\0");
        header[263..265].copy_from_slice(b"00");
        header[265..269].copy_from_slice(b"user");
        header[297..302].copy_from_slice(b"group");
        let checksum: u32 = header.iter().map(|byte| *byte as u32).sum();
        header[148..156].copy_from_slice(format!("{checksum:06o}\0 ").as_bytes());
        out.extend_from_slice(&header);
        out.extend_from_slice(data);
        let padding = (512 - (data.len() % 512)) % 512;
        out.extend(std::iter::repeat_n(0u8, padding));
    }
    out.extend(std::iter::repeat_n(0u8, 1024));
    out
}

async fn get_asset_thumbnail<S>(
    State(state): State<ApiState<S>>,
    Path(id): Path<String>,
) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.asset_thumbnail(&id) {
        Ok(Some(bytes)) => (
            [(header::CONTENT_TYPE, HeaderValue::from_static("image/jpeg"))],
            Bytes::from(bytes),
        )
            .into_response(),
        Ok(None) => {
            // Some image formats are displayable by the browser but not
            // decodable by the thumbnail backend (for example, GIF without
            // the optional decoder). Serve the original image instead of a
            // broken thumbnail, with its real MIME type.
            match state.service.get_asset(&id) {
                Ok((asset, bytes)) if asset.mime.starts_with("image/") => {
                    let mime = HeaderValue::from_str(&asset.mime)
                        .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
                    ([(header::CONTENT_TYPE, mime)], Bytes::from(bytes)).into_response()
                }
                _ => (StatusCode::NOT_FOUND, "thumbnail not found").into_response(),
            }
        }
        Err(err) => api_error(err),
    }
}

async fn get_asset<S>(State(state): State<ApiState<S>>, Path(id): Path<String>) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.get_asset(&id) {
        Ok((asset, bytes)) => {
            let mime = HeaderValue::from_str(&asset.mime)
                .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
            ([(header::CONTENT_TYPE, mime)], Bytes::from(bytes)).into_response()
        }
        Err(err) => api_error(err),
    }
}

async fn create_checkpoint<S>(
    State(state): State<ApiState<S>>,
    Json(params): Json<CheckpointParams>,
) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.create_checkpoint(params.note) {
        Ok(checkpoint) => Json(checkpoint).into_response(),
        Err(err) => api_error(err),
    }
}

async fn list_checkpoints<S>(State(state): State<ApiState<S>>) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.list_checkpoints(Some(50)) {
        Ok(checkpoints) => Json(checkpoints).into_response(),
        Err(err) => api_error(err),
    }
}

async fn verify_checkpoint<S>(
    State(state): State<ApiState<S>>,
    Json(checkpoint): Json<AuditCheckpoint>,
) -> Response
where
    S: ItemStore + 'static,
{
    match state.service.verify_checkpoint(&checkpoint) {
        Ok(verification) => Json(verification).into_response(),
        Err(err) => api_error(err),
    }
}

fn now_rfc3339() -> String {
    time::OffsetDateTime::now_utc()
        .format(&time::format_description::well_known::Rfc3339)
        .unwrap_or_else(|_| "1970-01-01T00:00:00Z".to_owned())
}

fn api_error(error: AppError) -> Response {
    let status = match &error {
        AppError::NotFound(_) | AppError::Domain(DomainError::NotFound(_)) => StatusCode::NOT_FOUND,
        AppError::Store(StoreError::NotEmpty) | AppError::CollectionExists(_) => {
            StatusCode::CONFLICT
        }
        AppError::Domain(DomainError::VersionConflict { .. })
        | AppError::Domain(DomainError::InvalidTransition { .. }) => StatusCode::CONFLICT,
        AppError::Domain(_)
        | AppError::EmptyQuery
        | AppError::EmptyDecision
        | AppError::InvalidCollection
        | AppError::InvalidAsset
        | AppError::InvalidView
        | AppError::NoHistory
        | AppError::StaleManifest
        | AppError::EncryptionFailed
        | AppError::InvalidCursor => StatusCode::BAD_REQUEST,
        AppError::StaleCursor => StatusCode::CONFLICT,
        AppError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
        AppError::Search(_) => StatusCode::SERVICE_UNAVAILABLE,
    };
    (status, Json(json!({ "error": error.to_string() }))).into_response()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_session_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::COOKIE,
            HeaderValue::from_static("theme=dark; livehub_session=secret-token; other=1"),
        );
        assert_eq!(
            cookie_value(&headers, "livehub_session"),
            Some("secret-token")
        );
        assert_eq!(cookie_value(&headers, "missing"), None);
    }

    #[test]
    fn parses_bearer_token() {
        let mut headers = HeaderMap::new();
        headers.insert(
            header::AUTHORIZATION,
            HeaderValue::from_static("Bearer abc123"),
        );
        assert_eq!(bearer_token(&headers), Some("abc123"));
    }

    #[test]
    fn constant_time_comparison_checks_length_and_content() {
        assert!(constant_time_eq("abc", b"abc"));
        assert!(!constant_time_eq("abc", b"abd"));
        assert!(!constant_time_eq("abc", b"ab"));
    }

    #[test]
    fn lifecycle_filter_defaults_to_active() {
        assert_eq!(
            parse_lifecycle(None).expect("default"),
            Some(Lifecycle::Active)
        );
        assert_eq!(parse_lifecycle(Some("all".into())).expect("all"), None);
        assert_eq!(
            parse_lifecycle(Some("archived".into())).expect("archived"),
            Some(Lifecycle::Archived)
        );
        assert!(parse_lifecycle(Some("deleted".into())).is_err());
    }
}
