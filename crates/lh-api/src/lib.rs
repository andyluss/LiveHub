//! HTTP/JSON-RPC interface for `livehubd`.
//!
//! P0 is intentionally loopback-only and unauthenticated. Authentication,
//! session cookies, and CSRF protection are P1 work; do not expose this
//! daemon to a network interface yet.

#![forbid(unsafe_code)]

use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router, extract::State};
use lh_app::{AppError, ItemService};
use lh_ports::{AuditEvent, ImportReport, ItemStore, Snapshot, Stats, StoreError};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::{Value, json};
use std::path::PathBuf;
use std::sync::Arc;
use tower_http::services::{ServeDir, ServeFile};

pub struct ApiState<S: ItemStore> {
    pub service: Arc<ItemService<S>>,
    pub version: &'static str,
}

impl<S: ItemStore> Clone for ApiState<S> {
    fn clone(&self) -> Self {
        Self {
            service: Arc::clone(&self.service),
            version: self.version,
        }
    }
}

impl<S: ItemStore> ApiState<S> {
    pub fn new(service: ItemService<S>, version: &'static str) -> Self {
        Self {
            service: Arc::new(service),
            version,
        }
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
        .route("/rpc", post(rpc::<S>))
        .route("/api/export", get(export_snapshot::<S>))
        .route("/api/import", post(import_snapshot::<S>))
        .route("/api/stats", get(stats::<S>))
        .with_state(state)
        .fallback_service(static_files)
}

async fn health() -> Json<Value> {
    Json(json!({
        "status": "ok",
        "service": "livehubd",
    }))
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

fn dispatch<S: ItemStore>(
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
        "items.create" => {
            let params: CreateParams = parse_params(params)?;
            let item = state
                .service
                .create(params.title, params.body.unwrap_or_default())
                .map_err(map_app_error)?;
            to_value(item)
        }
        "items.list" => {
            let params: LimitParams = parse_params(params)?;
            let items = state.service.list(params.limit).map_err(map_app_error)?;
            to_value(items)
        }
        "items.search" => {
            let params: SearchParams = parse_params(params)?;
            let items = state
                .service
                .search(&params.query, params.limit)
                .map_err(map_app_error)?;
            to_value(items)
        }
        "items.get" => {
            let params: GetParams = parse_params(params)?;
            let item = state.service.get(&params.id).map_err(map_app_error)?;
            to_value(item)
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

fn parse_params<T: DeserializeOwned>(params: Option<Value>) -> Result<T, RpcError> {
    let value = params.unwrap_or_else(|| json!({}));
    serde_json::from_value(value).map_err(|err| RpcError::invalid_params(err.to_string()))
}

fn to_value<T: Serialize>(value: T) -> Result<Value, RpcError> {
    serde_json::to_value(value).map_err(|err| RpcError::internal(err.to_string()))
}

fn map_app_error(error: AppError) -> RpcError {
    match error {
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
        AppError::NotFound(id) => RpcError::new(-32004, format!("item not found: {id}"), None),
        AppError::EmptyQuery => RpcError::invalid_params("query must not be empty"),
        AppError::EmptyDecision => RpcError::internal("domain decision produced no events"),
    }
}

#[derive(Debug, Deserialize)]
struct CreateParams {
    title: String,
    body: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
struct LimitParams {
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct SearchParams {
    query: String,
    limit: Option<usize>,
}

#[derive(Debug, Deserialize)]
struct GetParams {
    id: String,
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

fn api_error(error: AppError) -> Response {
    let status = match &error {
        AppError::NotFound(_) => StatusCode::NOT_FOUND,
        AppError::Store(StoreError::NotEmpty) => StatusCode::CONFLICT,
        AppError::Domain(_) | AppError::EmptyQuery | AppError::EmptyDecision => {
            StatusCode::BAD_REQUEST
        }
        AppError::Store(_) => StatusCode::INTERNAL_SERVER_ERROR,
    };
    (status, Json(json!({ "error": error.to_string() }))).into_response()
}
