mod client;
mod output;

use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs;
use std::io::{Read, Write};
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use base64::Engine as _;
use serde_json::{Map, Value, json};

use client::Client;

const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Default)]
struct Global {
    url: Option<String>,
    vault: Option<String>,
    token: Option<String>,
    token_file: Option<String>,
    json: bool,
    quiet: bool,
    version: bool,
}

#[derive(Default)]
struct Options {
    values: BTreeMap<String, Vec<String>>,
    flags: BTreeSet<String>,
    positionals: Vec<String>,
}

impl Options {
    fn one(&self, key: &str) -> Option<&str> {
        self.values
            .get(key)
            .and_then(|values| values.last())
            .map(String::as_str)
    }

    fn many(&self, key: &str) -> Vec<String> {
        self.values.get(key).cloned().unwrap_or_default()
    }

    fn flag(&self, key: &str) -> bool {
        self.flags.contains(key)
    }

    fn has(&self, key: &str) -> bool {
        self.values.contains_key(key)
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error:#}");
        std::process::exit(1);
    }
}

fn run() -> Result<()> {
    let (global, args) = split_global(env::args().skip(1).collect::<Vec<_>>())?;
    if global.version {
        println!("livehub {VERSION}");
        return Ok(());
    }
    if args.is_empty() || args[0] == "--help" || args[0] == "-h" {
        print_help();
        return Ok(());
    }
    let command = args[0].clone();
    let rest = &args[1..];
    if command == "help" {
        if let Some(topic) = rest.first() {
            print_command_help(topic);
        } else {
            print_help();
        }
        return Ok(());
    }
    if command == "version" {
        println!("livehub {VERSION}");
        return Ok(());
    }

    let client = build_client(&global)?;
    match command.as_str() {
        "health" => cmd_health(rest, &global, &client),
        "stats" => cmd_simple(rest, &global, &client, "data.stats", &[], "stats"),
        "diagnostics" => cmd_diagnostics(rest, &global, &client),
        "list" => cmd_list(rest, &global, &client),
        "search" => cmd_search(rest, &global, &client),
        "get" => cmd_get(rest, &global, &client),
        "create" => cmd_create(rest, &global, &client),
        "update" => cmd_update(rest, &global, &client),
        "archive" => cmd_lifecycle(rest, &global, &client, "archive"),
        "trash" => cmd_lifecycle(rest, &global, &client, "trash"),
        "restore" => cmd_lifecycle(rest, &global, &client, "restore"),
        "history" => cmd_history(rest, &global, &client),
        "undo" => cmd_undo(rest, &global, &client),
        "restore-version" => cmd_restore_version(rest, &global, &client),
        "collections" => cmd_collections(rest, &global, &client),
        "views" => cmd_views(rest, &global, &client),
        "assets" => cmd_assets(rest, &global, &client),
        "audit" => cmd_audit(rest, &global, &client),
        "backups" => cmd_backups(rest, &global, &client),
        "export" => cmd_export(rest, &global, &client),
        "import" => cmd_import(rest, &global, &client),
        "request" => cmd_request(rest, &global, &client),
        "plugins" => cmd_plugins(rest, &global, &client),
        "bookmarks" => cmd_bookmarks(rest, &global, &client),
        "sync" => cmd_sync(rest, &global, &client),
        "rss" => cmd_rss(rest, &global, &client),
        "reindex" => cmd_reindex(rest, &global, &client),
        "reindex-status" => cmd_simple(
            rest,
            &global,
            &client,
            "search.rebuild_status",
            &[],
            "reindex-status",
        ),
        "reindex-cancel" => cmd_simple(
            rest,
            &global,
            &client,
            "search.rebuild_cancel",
            &[],
            "reindex-cancel",
        ),
        _ => bail!("unknown command `{command}`\n\nRun `livehub help` for usage."),
    }
}

fn build_client(global: &Global) -> Result<Client> {
    let base = global
        .url
        .clone()
        .or_else(|| {
            env::var("LIVEHUB_URL")
                .ok()
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| "http://127.0.0.1:8787".to_owned());
    let base = normalize_base(&base);
    let token = load_token(global)?;
    Ok(Client::new(base, token))
}

fn normalize_base(base: &str) -> String {
    let trimmed = base.trim().trim_end_matches('/');
    if trimmed.contains("://") {
        trimmed.to_owned()
    } else {
        format!("http://{trimmed}")
    }
}

fn load_token(global: &Global) -> Result<Option<String>> {
    if let Some(token) = &global.token {
        if token.trim().is_empty() {
            bail!("--token must not be empty");
        }
        return Ok(Some(token.trim().to_owned()));
    }
    if let Some(path) = &global.token_file {
        return read_token_file(Path::new(path)).map(Some);
    }
    if let Ok(token) = env::var("LIVEHUB_TOKEN") {
        if !token.trim().is_empty() {
            return Ok(Some(token.trim().to_owned()));
        }
    }
    let vault = global
        .vault
        .clone()
        .or_else(|| {
            env::var("LIVEHUB_VAULT")
                .ok()
                .filter(|value| !value.is_empty())
        })
        .unwrap_or_else(|| "vault".to_owned());
    let path = Path::new(&vault).join("session-token");
    if path.exists() {
        read_token_file(&path).map(Some)
    } else {
        Ok(None)
    }
}

fn read_token_file(path: &Path) -> Result<String> {
    let token = fs::read_to_string(path)
        .with_context(|| format!("failed to read token file {}", path.display()))?;
    let token = token.trim().to_owned();
    if token.is_empty() {
        bail!("token file is empty: {}", path.display());
    }
    Ok(token)
}

fn split_global(args: Vec<String>) -> Result<(Global, Vec<String>)> {
    let mut global = Global::default();
    let mut rest = Vec::new();
    let mut index = 0;
    let mut command_seen = false;

    while index < args.len() {
        let arg = &args[index];
        if arg == "--" {
            rest.extend(args[index..].iter().cloned());
            break;
        }
        if !arg.starts_with('-') || arg == "-" {
            command_seen = true;
            rest.push(arg.clone());
            index += 1;
            continue;
        }
        if arg == "--version" || arg == "-V" {
            if command_seen {
                rest.push(arg.clone());
            } else {
                global.version = true;
            }
            index += 1;
            continue;
        }
        if arg == "--json" {
            global.json = true;
            index += 1;
            continue;
        }
        if arg == "--quiet" || arg == "-q" {
            global.quiet = true;
            index += 1;
            continue;
        }
        if arg == "--help" || arg == "-h" {
            rest.push(arg.clone());
            index += 1;
            continue;
        }
        let (name, inline) = if let Some(rest) = arg.strip_prefix("--") {
            match rest.split_once('=') {
                Some((key, value)) => (Some(key), Some(value)),
                None => (Some(rest), None),
            }
        } else {
            (None, None)
        };
        if let Some(key) = name {
            let target = match key {
                "url" => Some(&mut global.url),
                "vault" => Some(&mut global.vault),
                "token" => Some(&mut global.token),
                "token-file" => Some(&mut global.token_file),
                _ => None,
            };
            if let Some(target) = target {
                let value = if let Some(value) = inline {
                    value.to_owned()
                } else {
                    index += 1;
                    let Some(value) = args.get(index) else {
                        bail!("--{key} requires a value");
                    };
                    value.clone()
                };
                *target = Some(value);
                index += 1;
                continue;
            }
        }
        rest.push(arg.clone());
        index += 1;
    }
    Ok((global, rest))
}

fn parse_args(args: &[String], value_flags: &[&str], bool_flags: &[&str]) -> Result<Options> {
    let mut options = Options::default();
    let mut positional_only = false;
    let mut index = 0;

    while index < args.len() {
        let arg = &args[index];
        if arg == "--" {
            positional_only = true;
            index += 1;
            continue;
        }
        if !positional_only && arg == "-h" {
            options.flags.insert("help".to_owned());
            index += 1;
            continue;
        }
        if !positional_only && arg.starts_with("--") {
            let (name, inline) = if let Some(rest) = arg.strip_prefix("--") {
                match rest.split_once('=') {
                    Some((key, value)) => (key.to_owned(), Some(value.to_owned())),
                    None => (rest.to_owned(), None),
                }
            } else {
                (arg.clone(), None)
            };

            if name == "help" || bool_flags.contains(&name.as_str()) {
                if inline.is_some() {
                    bail!("--{name} does not take a value");
                }
                options.flags.insert(name);
                index += 1;
                continue;
            }
            if value_flags.contains(&name.as_str()) {
                let value = if let Some(value) = inline {
                    value
                } else {
                    index += 1;
                    let Some(value) = args.get(index) else {
                        bail!("--{name} requires a value");
                    };
                    value.clone()
                };
                options.values.entry(name).or_default().push(value);
                index += 1;
                continue;
            }
            bail!("unknown option `{arg}`");
        }
        options.positionals.push(arg.clone());
        index += 1;
    }
    Ok(options)
}

fn ensure_help(args: &[String], topic: &str) -> Result<Options> {
    let options = parse_args(args, &[], &[])?;
    if options.flag("help") {
        print_command_help(topic);
    }
    Ok(options)
}

fn ensure_no_positionals(options: &Options, command: &str) -> Result<()> {
    if options.positionals.is_empty() {
        Ok(())
    } else {
        bail!(
            "unexpected argument `{}` for {command}",
            options.positionals[0]
        )
    }
}

fn json_object(pairs: &[(&str, Value)]) -> Value {
    let mut object = Map::new();
    for (key, value) in pairs {
        if !value.is_null() {
            object.insert((*key).to_owned(), value.clone());
        }
    }
    Value::Object(object)
}

fn value_from_option(options: &Options, key: &str) -> Value {
    options
        .one(key)
        .map(|value| Value::String(value.to_owned()))
        .unwrap_or(Value::Null)
}

fn parse_u64(options: &Options, key: &str) -> Result<Option<u64>> {
    match options.one(key) {
        Some(value) => {
            Ok(Some(value.parse::<u64>().with_context(|| {
                format!("--{key} must be a non-negative integer")
            })?))
        }
        None => Ok(None),
    }
}

fn labels(values: Vec<String>) -> Vec<String> {
    let mut result = Vec::new();
    for value in values {
        for part in value.split(',') {
            let part = part.trim();
            if !part.is_empty() && !result.iter().any(|existing| existing == part) {
                result.push(part.to_owned());
            }
        }
    }
    result
}

fn read_stdin() -> Result<String> {
    let mut input = String::new();
    std::io::stdin()
        .read_to_string(&mut input)
        .context("failed to read stdin")?;
    Ok(input)
}

fn read_body(options: &Options) -> Result<Option<String>> {
    let body = options.one("body").map(str::to_owned);
    let file = options.one("body-file").map(str::to_owned);
    let stdin = options.flag("stdin");
    let selected = usize::from(body.is_some()) + usize::from(file.is_some()) + usize::from(stdin);
    if selected > 1 {
        bail!("use only one of --body, --body-file, or --stdin");
    }
    if stdin {
        return Ok(Some(read_stdin()?));
    }
    if let Some(file) = file {
        if file == "-" {
            return Ok(Some(read_stdin()?));
        }
        return Ok(Some(
            fs::read_to_string(&file).with_context(|| format!("failed to read {file}"))?,
        ));
    }
    if let Some(body) = body {
        if body == "-" {
            return Ok(Some(read_stdin()?));
        }
        return Ok(Some(body));
    }
    Ok(None)
}

fn resolve_item(client: &Client, raw_id: &str) -> Result<Value> {
    let id = raw_id.trim();
    if id.is_empty() {
        bail!("item id is required");
    }
    let exact = client.rpc("items.get", json!({ "id": id }));
    if let Ok(item) = exact {
        return Ok(item);
    }
    let items = client.rpc("items.list", json!({ "lifecycle": "all", "limit": 200 }))?;
    let Some(items) = items.as_array() else {
        bail!("items.list returned a non-array result");
    };
    let mut matches = items
        .iter()
        .filter(|item| {
            item.get("id")
                .and_then(Value::as_str)
                .is_some_and(|candidate| candidate.starts_with(id))
        })
        .cloned()
        .collect::<Vec<_>>();
    matches.sort_by(|a, b| {
        a.get("id")
            .and_then(Value::as_str)
            .cmp(&b.get("id").and_then(Value::as_str))
    });
    match matches.len() {
        0 => bail!("item not found: {id}"),
        1 => {
            let resolved = matches.remove(0);
            let resolved_id = resolved
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("resolved item has no id"))?;
            client.rpc("items.get", json!({ "id": resolved_id }))
        }
        _ => bail!("item id prefix is ambiguous: {id}"),
    }
}

fn command_options(
    args: &[String],
    value_flags: &[&str],
    bool_flags: &[&str],
    topic: &str,
) -> Result<Options> {
    let options = parse_args(args, value_flags, bool_flags)?;
    if options.flag("help") {
        print_command_help(topic);
    }
    Ok(options)
}

fn print_help() {
    println!(
        "\
LiveHub CLI {VERSION}

用法：
  livehub [全局选项] <命令> [参数]

全局选项：
  --url <URL>            daemon 地址（环境变量 LIVEHUB_URL；默认 http://127.0.0.1:8787）
  --vault <PATH>         vault 目录（环境变量 LIVEHUB_VAULT；默认 vault）
  --token <TOKEN>        直接指定 Bearer token
  --token-file <PATH>    从文件读取 Bearer token
  --json                 输出原始 JSON
  --quiet, -q            精简输出（ID/状态）
  --version, -V          显示 CLI 版本
  -h, --help             帮助

常用命令：
  health, stats, diagnostics
  list, search, get, create, update, archive, trash, restore
  history, undo, restore-version
  collections list|create|rename|delete
  views list|create|delete
  assets list|upload|download|gc
  audit verify|checkpoint|list
  backups list|create|inspect
  export, import, request
  plugins list|run
  bookmarks scan
  bookmarks import
  bookmarks runs
  bookmarks list
  bookmarks update
  bookmarks promote
  sync status|pack|peers|push|pull|apply-pack
  rss, reindex, reindex-status, reindex-cancel
  help <命令>

示例：
  livehub list --tag rust --limit 10
  livehub search 'tag:rust AND 中文'
  livehub get <id>
  livehub create '标题' --body '正文' --tag rust
  livehub update <id> --tag rust --collection reading
  livehub request items.list '<params-json>'

默认 token 从 vault/session-token 读取；健康检查不需要 token。
"
    );
}

fn print_command_help(topic: &str) {
    let text = match topic {
        "list" => {
            "livehub list [--lifecycle active|archived|trashed|all] [--tag TAG] [--collection NAME] [--collection-id ID] [--sort SORT] [--limit N]"
        }
        "search" => {
            "livehub search <query> [--lifecycle active|archived|trashed|all] [--cursor CURSOR] [--offset N] [--sort SORT] [--limit N]"
        }
        "get" => "livehub get <id-or-prefix>",
        "create" => {
            "livehub create [title] [--title TITLE] [--body TEXT|--body-file FILE|--stdin] [--tag TAG]... [--collection NAME]..."
        }
        "update" => {
            "livehub update <id-or-prefix> [--title TITLE] [--body TEXT|--body-file FILE|--stdin] [--tag TAG]... [--collection NAME]... [--version/--expected-version N]"
        }
        "archive" | "trash" | "restore" => {
            "livehub {topic} <id-or-prefix> [--version/--expected-version N]"
        }
        "history" => "livehub history <id-or-prefix>",
        "undo" => "livehub undo <id-or-prefix>",
        "restore-version" => "livehub restore-version <id-or-prefix> <version>",
        "collections" => "livehub collections list|create <name>|rename <id> <name>|delete <id>",
        "views" => {
            "livehub views list|create --name NAME [--query TEXT] [--lifecycle ...] [--tag TAG] [--collection NAME] [--sort SORT] [--layout LAYOUT] [--columns JSON]|delete <id>"
        }
        "assets" => "livehub assets list|upload <file> [--name NAME]|download <id> <file>|gc",
        "audit" => "livehub audit verify|checkpoint [--note NOTE]|list",
        "backups" => "livehub backups list|create [--keep N]|inspect <name>",
        "export" => "livehub export <file|->",
        "import" => "livehub import <file|->",
        "request" => "livehub request <method> [params-json|@file|-]",
        "sync" => {
            "livehub sync status|pack [--since N]|peers|push <id>|pull <url> <token> [--since N] [--policy POLICY]|apply-pack <file> [--policy POLICY]"
        }
        "rss" => "livehub rss <url>",
        "plugins" => "livehub plugins list|run <plugin> <action> [params-json]",
        "bookmarks" => {
            "livehub bookmarks scan|import [--root PATH] | runs [--limit N] | list [--source ID] [--limit N]"
        }
        _ => "未知命令。运行 `livehub help` 查看命令列表。",
    };
    println!("{text}");
    std::process::exit(0);
}

fn cmd_health(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = ensure_help(args, "health")?;
    ensure_no_positionals(&options, "health")?;
    let value = client.health()?;
    if global.json {
        return output::print_json(&value);
    }
    println!(
        "status: {}",
        value.get("status").and_then(Value::as_str).unwrap_or("ok")
    );
    println!(
        "service: {}",
        value
            .get("service")
            .and_then(Value::as_str)
            .unwrap_or("livehubd")
    );
    if let Some(version) = value.get("version").and_then(Value::as_str) {
        println!("version: {version}");
    }
    Ok(())
}

fn cmd_simple(
    args: &[String],
    global: &Global,
    client: &Client,
    method: &str,
    params: &[(&str, Value)],
    topic: &str,
) -> Result<()> {
    let options = ensure_help(args, topic)?;
    ensure_no_positionals(&options, topic)?;
    let value = client.rpc(method, json_object(params))?;
    if global.json {
        return output::print_json(&value);
    }
    match method {
        "data.stats" => {
            println!(
                "items: {}",
                value.get("items").and_then(Value::as_u64).unwrap_or(0)
            );
            println!(
                "events: {}",
                value.get("events").and_then(Value::as_u64).unwrap_or(0)
            );
        }
        _ => output::print_json(&value)?,
    }
    Ok(())
}

fn cmd_diagnostics(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = ensure_help(args, "diagnostics")?;
    ensure_no_positionals(&options, "diagnostics")?;
    let value = client.rpc("diagnostics.get", json!({}))?;
    if global.json {
        return output::print_json(&value);
    }
    for (key, value) in value.as_object().into_iter().flatten() {
        println!("{key}: {value}");
    }
    Ok(())
}

fn cmd_list(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(
        args,
        &[
            "lifecycle",
            "tag",
            "collection",
            "collection-id",
            "sort",
            "limit",
        ],
        &[],
        "list",
    )?;
    ensure_no_positionals(&options, "list")?;
    let mut params = Map::new();
    if let Some(value) = options.one("lifecycle") {
        params.insert("lifecycle".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = options.one("tag") {
        params.insert("tag".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = options.one("collection") {
        params.insert("collection".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = options.one("collection-id") {
        params.insert("collection_id".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = options.one("sort") {
        params.insert("sort".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(limit) = parse_u64(&options, "limit")? {
        params.insert("limit".to_owned(), json!(limit));
    }
    let value = client.rpc("items.list", Value::Object(params))?;
    output::print_list(&value, global.quiet, global.json)
}

fn cmd_search(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(
        args,
        &["lifecycle", "cursor", "offset", "sort", "limit"],
        &[],
        "search",
    )?;
    let query = options.positionals.join(" ");
    if query.trim().is_empty() {
        bail!("search requires a query");
    }
    if options.has("cursor") && options.has("offset") {
        bail!("--cursor and --offset cannot be combined");
    }
    let mut params = Map::new();
    params.insert("query".to_owned(), Value::String(query));
    if let Some(value) = options.one("lifecycle") {
        params.insert("lifecycle".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = options.one("cursor") {
        params.insert("cursor".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = parse_u64(&options, "offset")? {
        params.insert("offset".to_owned(), json!(value));
    }
    if let Some(value) = options.one("sort") {
        params.insert("sort".to_owned(), Value::String(value.to_owned()));
    }
    if let Some(value) = parse_u64(&options, "limit")? {
        params.insert("limit".to_owned(), json!(value));
    }
    let value = client.rpc("items.search_page", Value::Object(params))?;
    output::print_search(&value, global.quiet, global.json)
}

fn cmd_get(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "get")?;
    ensure_one_positional(&options, "get")?;
    let item = resolve_item(client, &options.positionals[0])?;
    if global.quiet {
        println!("{}", item.get("id").and_then(Value::as_str).unwrap_or(""));
        return Ok(());
    }
    output::print_item(&item, global.json)
}

fn ensure_one_positional(options: &Options, command: &str) -> Result<()> {
    if options.positionals.len() != 1 {
        bail!("{command} requires exactly one positional argument");
    }
    Ok(())
}

fn cmd_create(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(
        args,
        &["title", "body", "body-file", "tag", "collection"],
        &["stdin"],
        "create",
    )?;
    let title = if let Some(title) = options.one("title") {
        if !options.positionals.is_empty() {
            bail!("use either positional title or --title, not both");
        }
        title.to_owned()
    } else if options.positionals.len() == 1 {
        options.positionals[0].clone()
    } else if options.positionals.is_empty() {
        bail!("create requires a title");
    } else {
        bail!("create accepts one title; use --title for a title containing options");
    };
    let body = read_body(&options)?.unwrap_or_default();
    let item = client.rpc("items.create", json!({ "title": title, "body": body }))?;
    let tags = labels(options.many("tag"));
    let collections = labels(options.many("collection"));
    let item = if tags.is_empty() && collections.is_empty() {
        item
    } else {
        let id = item.get("id").and_then(Value::as_str).unwrap_or("");
        let version = item.get("version").and_then(Value::as_u64).unwrap_or(0);
        client.rpc(
            "items.update",
            json!({
                "id": id,
                "title": title,
                "body": body,
                "tags": tags,
                "collections": collections,
                "expected_version": version,
            }),
        )?
    };
    if global.quiet {
        println!("{}", item.get("id").and_then(Value::as_str).unwrap_or(""));
        return Ok(());
    }
    output::print_item(&item, global.json)
}

fn cmd_update(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(
        args,
        &[
            "title",
            "body",
            "body-file",
            "tag",
            "collection",
            "version",
            "expected-version",
        ],
        &["stdin"],
        "update",
    )?;
    ensure_one_positional(&options, "update")?;
    if options.has("version") && options.has("expected-version") {
        bail!("use only one of --version or --expected-version");
    }
    let current = resolve_item(client, &options.positionals[0])?;
    let current_title = current
        .get("title")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let current_body = current
        .get("body")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_owned();
    let current_version = current.get("version").and_then(Value::as_u64).unwrap_or(0);
    let current_id = current
        .get("id")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("item has no id"))?
        .to_owned();
    let current_tags = current
        .get("tags")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();
    let current_collections = current
        .get("collections")
        .and_then(Value::as_array)
        .map(|values| {
            values
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let title = options
        .one("title")
        .map(str::to_owned)
        .unwrap_or(current_title);
    let new_body = read_body(&options)?;
    let body_changed = new_body.is_some();
    let body = new_body.unwrap_or(current_body);
    let tags = if options.has("tag") {
        labels(options.many("tag"))
    } else {
        current_tags
    };
    let collections = if options.has("collection") {
        labels(options.many("collection"))
    } else {
        current_collections
    };
    let version = if let Some(version) = parse_u64(&options, "version")? {
        version
    } else if let Some(version) = parse_u64(&options, "expected-version")? {
        version
    } else {
        current_version
    };

    let mut params = Map::new();
    params.insert("id".to_owned(), Value::String(current_id));
    params.insert("title".to_owned(), Value::String(title));
    params.insert("body".to_owned(), Value::String(body));
    params.insert("tags".to_owned(), json!(tags));
    params.insert("collections".to_owned(), json!(collections));
    params.insert("expected_version".to_owned(), json!(version));
    if !body_changed {
        if let Some(blocks) = current.get("blocks") {
            if !blocks.is_null() {
                params.insert("blocks".to_owned(), blocks.clone());
            }
        }
    }
    let item = client.rpc("items.update", Value::Object(params))?;
    if global.quiet {
        println!("{}", item.get("id").and_then(Value::as_str).unwrap_or(""));
        return Ok(());
    }
    output::print_item(&item, global.json)
}

fn cmd_lifecycle(args: &[String], global: &Global, client: &Client, action: &str) -> Result<()> {
    let options = command_options(args, &["version", "expected-version"], &[], action)?;
    ensure_one_positional(&options, action)?;
    if options.has("version") && options.has("expected-version") {
        bail!("use only one of --version or --expected-version");
    }
    let current = resolve_item(client, &options.positionals[0])?;
    let item = client.rpc(
        &format!("items.{action}"),
        json!({
            "id": current.get("id").and_then(Value::as_str).unwrap_or(""),
            "expected_version": current.get("version").and_then(Value::as_u64).unwrap_or(0),
        }),
    )?;
    if global.quiet {
        println!("{}", item.get("id").and_then(Value::as_str).unwrap_or(""));
        return Ok(());
    }
    output::print_item(&item, global.json)
}

fn cmd_history(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "history")?;
    ensure_one_positional(&options, "history")?;
    let item = resolve_item(client, &options.positionals[0])?;
    let history = client.rpc(
        "items.history",
        json!({ "id": item.get("id").and_then(Value::as_str).unwrap_or("") }),
    )?;
    output::print_history(&history, global.json)
}

fn cmd_undo(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "undo")?;
    ensure_one_positional(&options, "undo")?;
    let item = resolve_item(client, &options.positionals[0])?;
    let item = client.rpc(
        "items.undo",
        json!({ "id": item.get("id").and_then(Value::as_str).unwrap_or("") }),
    )?;
    if global.quiet {
        println!("{}", item.get("id").and_then(Value::as_str).unwrap_or(""));
        return Ok(());
    }
    output::print_item(&item, global.json)
}

fn cmd_restore_version(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "restore-version")?;
    if options.positionals.len() != 2 {
        bail!("restore-version requires <id-or-prefix> <version>");
    }
    let item = resolve_item(client, &options.positionals[0])?;
    let version = options.positionals[1]
        .parse::<u64>()
        .context("version must be a non-negative integer")?;
    let item = client.rpc(
        "items.restore_version",
        json!({
            "id": item.get("id").and_then(Value::as_str).unwrap_or(""),
            "version": version,
        }),
    )?;
    if global.quiet {
        println!("{}", item.get("id").and_then(Value::as_str).unwrap_or(""));
        return Ok(());
    }
    output::print_item(&item, global.json)
}

fn cmd_collections(args: &[String], global: &Global, client: &Client) -> Result<()> {
    if args
        .first()
        .is_some_and(|value| value == "--help" || value == "-h")
    {
        print_command_help("collections");
    }
    let Some(sub) = args.first() else {
        print_command_help("collections");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "list" => {
            let options = ensure_help(rest, "collections")?;
            ensure_no_positionals(&options, "collections list")?;
            let value = client.rpc("collections.list", json!({}))?;
            output::print_collections(&value, global.json)
        }
        "create" => {
            let options = command_options(rest, &["name"], &[], "collections")?;
            let name = options
                .one("name")
                .map(str::to_owned)
                .or_else(|| options.positionals.first().cloned())
                .ok_or_else(|| anyhow!("collections create requires a name"))?;
            let value = client.rpc("collections.create", json!({ "name": name }))?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "{} ({})",
                    value.get("name").and_then(Value::as_str).unwrap_or(""),
                    value.get("id").and_then(Value::as_str).unwrap_or("")
                );
                Ok(())
            }
        }
        "rename" => {
            let options = command_options(rest, &["name"], &[], "collections")?;
            if options.positionals.len() != 2 {
                bail!("collections rename requires <id> <name>");
            }
            let value = client.rpc(
                "collections.rename",
                json!({ "id": options.positionals[0], "name": options.positionals[1] }),
            )?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "{} ({})",
                    value.get("name").and_then(Value::as_str).unwrap_or(""),
                    value.get("id").and_then(Value::as_str).unwrap_or("")
                );
                Ok(())
            }
        }
        "delete" => {
            let options = ensure_help(rest, "collections")?;
            ensure_one_positional(&options, "collections delete")?;
            let value = client.rpc(
                "collections.delete",
                json!({ "id": options.positionals[0] }),
            )?;
            if global.json {
                output::print_json(&value)
            } else {
                println!("deleted");
                Ok(())
            }
        }
        other => bail!("unknown collections command `{other}`"),
    }
}

fn cmd_views(args: &[String], global: &Global, client: &Client) -> Result<()> {
    if args
        .first()
        .is_some_and(|value| value == "--help" || value == "-h")
    {
        print_command_help("views");
    }
    let Some(sub) = args.first() else {
        print_command_help("views");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "list" => {
            let options = ensure_help(rest, "views")?;
            ensure_no_positionals(&options, "views list")?;
            let value = client.rpc("views.list", json!({}))?;
            output::print_views(&value, global.json)
        }
        "create" => {
            let options = command_options(
                rest,
                &[
                    "name",
                    "query",
                    "lifecycle",
                    "tag",
                    "collection",
                    "sort",
                    "layout",
                    "columns",
                ],
                &[],
                "views",
            )?;
            let name = options
                .one("name")
                .ok_or_else(|| anyhow!("views create requires --name"))?
                .to_owned();
            let query = options.one("query").unwrap_or("").to_owned();
            let value = client.rpc(
                "views.create",
                json!({
                    "name": name,
                    "query": query,
                    "lifecycle": value_from_option(&options, "lifecycle"),
                    "tag": value_from_option(&options, "tag"),
                    "collection": value_from_option(&options, "collection"),
                    "sort": value_from_option(&options, "sort"),
                    "layout": value_from_option(&options, "layout"),
                    "columns": value_from_option(&options, "columns"),
                }),
            )?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "{} ({})",
                    value.get("name").and_then(Value::as_str).unwrap_or(""),
                    value.get("id").and_then(Value::as_str).unwrap_or("")
                );
                Ok(())
            }
        }
        "delete" => {
            let options = ensure_help(rest, "views")?;
            ensure_one_positional(&options, "views delete")?;
            let value = client.rpc("views.delete", json!({ "id": options.positionals[0] }))?;
            if global.json {
                output::print_json(&value)
            } else {
                println!("deleted");
                Ok(())
            }
        }
        other => bail!("unknown views command `{other}`"),
    }
}

fn cmd_assets(args: &[String], global: &Global, client: &Client) -> Result<()> {
    if args
        .first()
        .is_some_and(|value| value == "--help" || value == "-h")
    {
        print_command_help("assets");
    }
    let Some(sub) = args.first() else {
        print_command_help("assets");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "list" => {
            let options = command_options(rest, &["limit"], &[], "assets")?;
            ensure_no_positionals(&options, "assets list")?;
            let mut params = Map::new();
            if let Some(limit) = parse_u64(&options, "limit")? {
                params.insert("limit".to_owned(), json!(limit));
            }
            let value = client.rpc("assets.list", Value::Object(params))?;
            output::print_assets(&value, global.json)
        }
        "upload" => {
            let options = command_options(rest, &["name"], &[], "assets")?;
            ensure_one_positional(&options, "assets upload")?;
            let path = Path::new(&options.positionals[0]);
            let bytes = fs::read(path)
                .with_context(|| format!("failed to read asset {}", path.display()))?;
            let name = options
                .one("name")
                .map(str::to_owned)
                .or_else(|| {
                    path.file_name()
                        .and_then(|value| value.to_str())
                        .map(str::to_owned)
                })
                .ok_or_else(|| anyhow!("asset name is required"))?;
            let data = base64::engine::general_purpose::STANDARD.encode(&bytes);
            let value = client.rpc(
                "assets.upload",
                json!({ "name": name, "mime": mime_for_path(path), "data": data }),
            )?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "{} {}",
                    value.get("id").and_then(Value::as_str).unwrap_or(""),
                    value.get("url").and_then(Value::as_str).unwrap_or("")
                );
                Ok(())
            }
        }
        "download" => {
            let options = command_options(rest, &["output"], &[], "assets")?;
            if options.positionals.len() != 2 {
                bail!("assets download requires <id> <file>");
            }
            let id = &options.positionals[0];
            let target = Path::new(&options.positionals[1]);
            let bytes = client.get_bytes(&format!("/api/assets/{id}"))?;
            fs::write(target, &bytes)
                .with_context(|| format!("failed to write {}", target.display()))?;
            if global.json {
                output::print_json(&json!({ "id": id, "path": target, "bytes": bytes.len() }))
            } else {
                println!("downloaded {} bytes to {}", bytes.len(), target.display());
                Ok(())
            }
        }
        "gc" => {
            let options = ensure_help(rest, "assets")?;
            ensure_no_positionals(&options, "assets gc")?;
            let value = client.rpc("assets.gc", json!({}))?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "removed {} unreferenced assets",
                    value.get("removed").and_then(Value::as_u64).unwrap_or(0)
                );
                Ok(())
            }
        }
        other => bail!("unknown assets command `{other}`"),
    }
}

fn cmd_audit(args: &[String], global: &Global, client: &Client) -> Result<()> {
    if args
        .first()
        .is_some_and(|value| value == "--help" || value == "-h")
    {
        print_command_help("audit");
    }
    let Some(sub) = args.first() else {
        print_command_help("audit");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "verify" => {
            let options = ensure_help(rest, "audit")?;
            ensure_no_positionals(&options, "audit verify")?;
            let value = client.rpc("audit.verify", json!({}))?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "valid: {}",
                    value.get("valid").and_then(Value::as_bool).unwrap_or(false)
                );
                println!(
                    "checked: {}",
                    value.get("checked").and_then(Value::as_u64).unwrap_or(0)
                );
                println!(
                    "head: {} {}",
                    value.get("head_seq").and_then(Value::as_u64).unwrap_or(0),
                    value
                        .get("head_hash")
                        .and_then(Value::as_str)
                        .unwrap_or("-")
                );
                Ok(())
            }
        }
        "checkpoint" => {
            let options = command_options(rest, &["note"], &[], "audit")?;
            ensure_no_positionals(&options, "audit checkpoint")?;
            let mut params = Map::new();
            if let Some(note) = options.one("note") {
                params.insert("note".to_owned(), Value::String(note.to_owned()));
            }
            let value = client.rpc("audit.checkpoint", Value::Object(params))?;
            output::print_json(&value)
        }
        "list" => {
            let options = command_options(rest, &["limit"], &[], "audit")?;
            ensure_no_positionals(&options, "audit list")?;
            let mut params = Map::new();
            if let Some(limit) = parse_u64(&options, "limit")? {
                params.insert("limit".to_owned(), json!(limit));
            }
            let value = client.rpc("audit.checkpoints", Value::Object(params))?;
            output::print_json(&value)
        }
        other => bail!("unknown audit command `{other}`"),
    }
}

fn cmd_backups(args: &[String], _global: &Global, client: &Client) -> Result<()> {
    if args
        .first()
        .is_some_and(|value| value == "--help" || value == "-h")
    {
        print_command_help("backups");
    }
    let Some(sub) = args.first() else {
        print_command_help("backups");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "list" => {
            let options = ensure_help(rest, "backups")?;
            ensure_no_positionals(&options, "backups list")?;
            let value = client.rpc("backups.list", json!({}))?;
            output::print_json(&value)
        }
        "create" => {
            let options = command_options(rest, &["keep"], &[], "backups")?;
            ensure_no_positionals(&options, "backups create")?;
            let mut params = Map::new();
            if let Some(keep) = parse_u64(&options, "keep")? {
                params.insert("keep".to_owned(), json!(keep));
            }
            let value = client.rpc("backups.create", Value::Object(params))?;
            output::print_json(&value)
        }
        "inspect" => {
            let options = ensure_help(rest, "backups")?;
            ensure_one_positional(&options, "backups inspect")?;
            let value = client.rpc("backups.inspect", json!({ "name": options.positionals[0] }))?;
            output::print_json(&value)
        }
        other => bail!("unknown backups command `{other}`"),
    }
}

fn cmd_export(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "export")?;
    ensure_one_positional(&options, "export")?;
    let target = &options.positionals[0];
    let bytes = client.get_bytes("/api/export")?;
    if target == "-" {
        std::io::stdout().write_all(&bytes)?;
        return Ok(());
    }
    fs::write(target, &bytes).with_context(|| format!("failed to write {target}"))?;
    if global.json {
        output::print_json(&json!({ "path": target, "bytes": bytes.len() }))
    } else {
        println!("exported {} bytes to {target}", bytes.len());
        Ok(())
    }
}

fn cmd_import(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "import")?;
    ensure_one_positional(&options, "import")?;
    let path = &options.positionals[0];
    let text = if path == "-" {
        read_stdin()?
    } else {
        fs::read_to_string(path).with_context(|| format!("failed to read {path}"))?
    };
    let snapshot: Value = serde_json::from_str(&text).context("import file is not valid JSON")?;
    let value = client.rpc("data.import", snapshot)?;
    if global.json {
        output::print_json(&value)
    } else {
        println!(
            "imported {} items / {} events",
            value.get("items").and_then(Value::as_u64).unwrap_or(0),
            value.get("events").and_then(Value::as_u64).unwrap_or(0)
        );
        Ok(())
    }
}

fn cmd_request(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &["params"], &[], "request")?;
    let method = options
        .positionals
        .first()
        .cloned()
        .ok_or_else(|| anyhow!("request requires a method"))?;
    let raw = if options.positionals.len() > 1 {
        options.positionals[1..].join(" ")
    } else if let Some(params) = options.one("params") {
        params.to_owned()
    } else {
        "{}".to_owned()
    };
    let text = if raw == "-" {
        read_stdin()?
    } else if let Some(path) = raw.strip_prefix('@') {
        fs::read_to_string(path).with_context(|| format!("failed to read {path}"))?
    } else {
        raw
    };
    let params: Value = serde_json::from_str(&text).context("params must be valid JSON")?;
    let result = client.rpc(&method, params)?;
    output::print_json(&result)?;
    let _ = global;
    Ok(())
}

fn cmd_sync(args: &[String], global: &Global, client: &Client) -> Result<()> {
    if args
        .first()
        .is_some_and(|value| value == "--help" || value == "-h")
    {
        print_command_help("sync");
    }
    let Some(sub) = args.first() else {
        print_command_help("sync");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "status" => {
            let options = ensure_help(rest, "sync")?;
            ensure_no_positionals(&options, "sync status")?;
            let value = client.rpc("sync.status", json!({}))?;
            if global.json {
                output::print_json(&value)
            } else {
                println!("{}", serde_json::to_string_pretty(&value)?);
                Ok(())
            }
        }
        "pack" => {
            let options = command_options(rest, &["since"], &[], "sync")?;
            ensure_no_positionals(&options, "sync pack")?;
            let mut params = Map::new();
            if let Some(since) = parse_u64(&options, "since")? {
                params.insert("since".to_owned(), json!(since));
            }
            let value = client.rpc("sync.pack", Value::Object(params))?;
            output::print_json(&value)
        }
        "peers" => {
            let options = ensure_help(rest, "sync")?;
            ensure_no_positionals(&options, "sync peers")?;
            let value = client.rpc("sync.peers.list", json!({}))?;
            output::print_json(&value)
        }
        "push" => {
            let options = ensure_help(rest, "sync")?;
            ensure_one_positional(&options, "sync push")?;
            let value = client.rpc("sync.push_peer", json!({ "id": options.positionals[0] }))?;
            output::print_json(&value)
        }
        "pull" => {
            let options = command_options(rest, &["since", "policy", "peer-id"], &[], "sync")?;
            if options.positionals.len() != 2 {
                bail!("sync pull requires <url> <token>");
            }
            let mut params = json!({
                "peer_url": options.positionals[0],
                "token": options.positionals[1],
            });
            if let Some(since) = parse_u64(&options, "since")? {
                params["since"] = json!(since);
            }
            if let Some(policy) = options.one("policy") {
                params["conflict_policy"] = json!(policy);
            }
            if let Some(peer_id) = options.one("peer-id") {
                params["peer_id"] = json!(peer_id);
            }
            let value = client.rpc("sync.pull", params)?;
            output::print_json(&value)
        }
        "apply-pack" => {
            let options = command_options(rest, &["policy"], &[], "sync")?;
            ensure_one_positional(&options, "sync apply-pack")?;
            let text = fs::read_to_string(&options.positionals[0])
                .with_context(|| format!("failed to read {}", options.positionals[0]))?;
            let pack: Value = serde_json::from_str(&text).context("pack file is not valid JSON")?;
            let mut params = json!({ "pack": pack });
            if let Some(policy) = options.one("policy") {
                params["conflict_policy"] = json!(policy);
            }
            let value = client.rpc("sync.apply_pack", params)?;
            output::print_json(&value)
        }
        other => bail!("unknown sync command `{other}`"),
    }
}

fn cmd_rss(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "rss")?;
    ensure_one_positional(&options, "rss")?;
    let value = client.rpc("connectors.rss", json!({ "url": options.positionals[0] }))?;
    if global.json {
        output::print_json(&value)
    } else {
        let entries = value
            .get("entries")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        for entry in entries {
            println!(
                "{}\n  {}",
                entry.get("title").and_then(Value::as_str).unwrap_or(""),
                entry.get("body").and_then(Value::as_str).unwrap_or("")
            );
        }
        Ok(())
    }
}

fn cmd_reindex(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let options = command_options(args, &[], &[], "reindex")?;
    ensure_no_positionals(&options, "reindex")?;
    let value = client.rpc("search.rebuild", json!({}))?;
    if global.json {
        output::print_json(&value)
    } else {
        println!("{}", serde_json::to_string_pretty(&value)?);
        Ok(())
    }
}

fn cmd_plugins(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let Some(sub) = args.first() else {
        print_command_help("plugins");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "list" => {
            let options = ensure_help(rest, "plugins")?;
            ensure_no_positionals(&options, "plugins list")?;
            let value = client.rpc("plugins.list", json!({}))?;
            if global.json {
                return output::print_json(&value);
            }
            for error in value
                .get("errors")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                println!(
                    "load error: {}: {}",
                    error.get("plugin").and_then(Value::as_str).unwrap_or("?"),
                    error.get("error").and_then(Value::as_str).unwrap_or("?")
                );
            }
            for plugin in value
                .get("plugins")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                println!(
                    "{}  {}  {}",
                    plugin.get("id").and_then(Value::as_str).unwrap_or("?"),
                    plugin.get("name").and_then(Value::as_str).unwrap_or("?"),
                    plugin.get("version").and_then(Value::as_str).unwrap_or("?")
                );
                for capability in plugin
                    .get("capabilities")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    println!(
                        "  capability: {} — {}",
                        capability.get("id").and_then(Value::as_str).unwrap_or("?"),
                        capability
                            .get("label")
                            .and_then(Value::as_str)
                            .unwrap_or("?")
                    );
                }
                for action in plugin
                    .get("actions")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    println!(
                        "  action: {} — {}",
                        action.get("id").and_then(Value::as_str).unwrap_or("?"),
                        action.get("label").and_then(Value::as_str).unwrap_or("?")
                    );
                }
            }
            Ok(())
        }
        "run" => {
            let options = command_options(rest, &["params"], &[], "plugins")?;
            if options.positionals.len() < 2 {
                bail!("plugins run requires <plugin> <action> [params-json]");
            }
            let raw = if options.positionals.len() > 2 {
                options.positionals[2..].join(" ")
            } else if let Some(params) = options.one("params") {
                params.to_owned()
            } else {
                "{}".to_owned()
            };
            let params: Value = serde_json::from_str(&raw).context("params must be valid JSON")?;
            let value = client.rpc(
                "plugins.run",
                json!({
                    "plugin_id": options.positionals[0],
                    "action": options.positionals[1],
                    "params": params,
                }),
            )?;
            output::print_json(&value)
        }
        other => bail!("unknown plugins command `{other}`"),
    }
}

fn cmd_bookmarks(args: &[String], global: &Global, client: &Client) -> Result<()> {
    let Some(sub) = args.first() else {
        print_command_help("bookmarks");
        return Ok(());
    };
    let rest = &args[1..];
    match sub.as_str() {
        "scan" | "import" => {
            let action = if sub == "scan" { "scan" } else { "import" };
            let options = command_options(rest, &["root"], &[], "bookmarks")?;
            ensure_no_positionals(&options, &format!("bookmarks {action}"))?;
            let mut params = Map::new();
            if let Some(root) = options.one("root") {
                params.insert("root".to_owned(), Value::String(root.to_owned()));
            }
            let value = client.rpc(
                "plugins.run",
                json!({
                    "plugin_id": "chrome-bookmarks",
                    "action": action,
                    "params": Value::Object(params),
                }),
            )?;
            if global.json {
                return output::print_json(&value);
            }
            let report = value
                .get("result")
                .ok_or_else(|| anyhow!("plugin run returned no result"))?;
            if action == "scan" {
                print_scan_report(report);
            } else {
                println!(
                    "imported: {total} (inserted {inserted}, updated {updated}, skipped {skipped})",
                    total = report.get("total").and_then(Value::as_u64).unwrap_or(0),
                    inserted = report.get("inserted").and_then(Value::as_u64).unwrap_or(0),
                    updated = report.get("updated").and_then(Value::as_u64).unwrap_or(0),
                    skipped = report.get("skipped").and_then(Value::as_u64).unwrap_or(0),
                );
                for profile in report
                    .get("profiles")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    println!(
                        "profile {} — total {}, inserted {}, updated {}, skipped {}",
                        profile
                            .get("profile")
                            .and_then(Value::as_str)
                            .unwrap_or("?"),
                        profile.get("total").and_then(Value::as_u64).unwrap_or(0),
                        profile.get("inserted").and_then(Value::as_u64).unwrap_or(0),
                        profile.get("updated").and_then(Value::as_u64).unwrap_or(0),
                        profile.get("skipped").and_then(Value::as_u64).unwrap_or(0),
                    );
                }
            }
            Ok(())
        }
        "runs" => {
            let options = command_options(rest, &["limit"], &[], "bookmarks")?;
            ensure_no_positionals(&options, "bookmarks runs")?;
            let mut params = Map::new();
            if let Some(limit) = parse_u64(&options, "limit")? {
                params.insert("limit".to_owned(), json!(limit));
            }
            let value = client.rpc("bookmarks.runs", Value::Object(params))?;
            if global.json {
                return output::print_json(&value);
            }
            for run in value
                .get("runs")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                println!(
                    "{}  {}  {}/{}  inserted={} updated={} skipped={}",
                    run.get("id").and_then(Value::as_str).unwrap_or("?"),
                    run.get("status").and_then(Value::as_str).unwrap_or("?"),
                    run.get("processed").and_then(Value::as_u64).unwrap_or(0),
                    run.get("total").and_then(Value::as_u64).unwrap_or(0),
                    run.get("inserted").and_then(Value::as_u64).unwrap_or(0),
                    run.get("updated").and_then(Value::as_u64).unwrap_or(0),
                    run.get("skipped").and_then(Value::as_u64).unwrap_or(0),
                );
            }
            Ok(())
        }
        "list" => {
            let options = command_options(rest, &["source", "limit"], &[], "bookmarks")?;
            ensure_no_positionals(&options, "bookmarks list")?;
            let mut params = Map::new();
            if let Some(source) = options.one("source") {
                params.insert("source_id".to_owned(), Value::String(source.to_owned()));
            }
            if let Some(limit) = parse_u64(&options, "limit")? {
                params.insert("limit".to_owned(), json!(limit));
            }
            let value = client.rpc("bookmarks.list", Value::Object(params))?;
            if global.json {
                return output::print_json(&value);
            }
            for bookmark in value
                .get("bookmarks")
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
            {
                println!(
                    "{}  {}  {}",
                    bookmark.get("id").and_then(Value::as_str).unwrap_or("?"),
                    bookmark
                        .get("status")
                        .and_then(Value::as_str)
                        .unwrap_or("?"),
                    bookmark.get("title").and_then(Value::as_str).unwrap_or("")
                );
                println!(
                    "  {}",
                    bookmark
                        .get("url_raw")
                        .and_then(Value::as_str)
                        .unwrap_or("")
                );
            }
            Ok(())
        }
        "update" => {
            let options =
                command_options(rest, &["status", "tag", "collection"], &[], "bookmarks")?;
            if options.positionals.is_empty() {
                bail!("bookmarks update requires at least one bookmark id");
            }
            let mut params = Map::new();
            params.insert("ids".to_owned(), json!(options.positionals));
            if let Some(status) = options.one("status") {
                params.insert("status".to_owned(), Value::String(status.to_owned()));
            }
            if options.has("tag") {
                params.insert("tags".to_owned(), json!(labels(options.many("tag"))));
            }
            if options.has("collection") {
                params.insert(
                    "collections".to_owned(),
                    json!(labels(options.many("collection"))),
                );
            }
            let value = client.rpc("bookmarks.update", Value::Object(params))?;
            if global.json {
                output::print_json(&value)
            } else {
                println!(
                    "updated {} bookmark(s)",
                    value.get("updated").and_then(Value::as_u64).unwrap_or(0)
                );
                Ok(())
            }
        }
        "promote" => {
            let options = command_options(rest, &[], &[], "bookmarks")?;
            if options.positionals.is_empty() {
                bail!("bookmarks promote requires at least one bookmark id");
            }
            let value = client.rpc("bookmarks.promote", json!({ "ids": options.positionals }))?;
            if global.json {
                output::print_json(&value)
            } else {
                for item in value
                    .get("promoted")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    println!(
                        "{} -> {} {}",
                        item.get("bookmark_id")
                            .and_then(Value::as_str)
                            .unwrap_or("?"),
                        item.get("item_id").and_then(Value::as_str).unwrap_or("?"),
                        item.get("title").and_then(Value::as_str).unwrap_or("")
                    );
                }
                for skipped in value
                    .get("skipped")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                {
                    println!(
                        "skipped {}: {}",
                        skipped.get("id").and_then(Value::as_str).unwrap_or("?"),
                        skipped.get("reason").and_then(Value::as_str).unwrap_or("?")
                    );
                }
                Ok(())
            }
        }
        other => bail!("unknown bookmarks command `{other}`"),
    }
}

fn print_scan_report(report: &Value) {
    println!(
        "root: {}",
        report.get("root").and_then(Value::as_str).unwrap_or("?")
    );
    println!(
        "bookmarks: {}  unique URLs: {}  duplicate groups: {}  folders: {}",
        report
            .get("total_bookmarks")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        report
            .get("unique_urls")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        report
            .get("duplicate_url_groups")
            .and_then(Value::as_u64)
            .unwrap_or(0),
        report
            .get("total_folders")
            .and_then(Value::as_u64)
            .unwrap_or(0)
    );
    for profile in report
        .get("profiles")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        println!(
            "profile {} ({}) — {} bookmarks, {} folders",
            profile
                .get("profile")
                .and_then(Value::as_str)
                .unwrap_or("?"),
            profile
                .get("display_name")
                .and_then(Value::as_str)
                .unwrap_or("-"),
            profile
                .get("bookmarks")
                .and_then(Value::as_u64)
                .unwrap_or(0),
            profile.get("folders").and_then(Value::as_u64).unwrap_or(0)
        );
    }
    for profile in report
        .get("profile_inventory")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        if profile.get("included").and_then(Value::as_bool) == Some(false) {
            println!(
                "detected profile {} ({}) — {}",
                profile
                    .get("profile")
                    .and_then(Value::as_str)
                    .unwrap_or("?"),
                profile
                    .get("display_name")
                    .and_then(Value::as_str)
                    .unwrap_or("-"),
                profile.get("status").and_then(Value::as_str).unwrap_or("?")
            );
        }
    }
    if let Some(protocols) = report.get("protocols").and_then(Value::as_object) {
        let summary = protocols
            .iter()
            .map(|(protocol, count)| format!("{protocol}={count}"))
            .collect::<Vec<_>>()
            .join(", ");
        println!("protocols: {summary}");
    }
    if let Some(flagged) = report.get("flagged_protocols").and_then(Value::as_array) {
        if !flagged.is_empty() {
            println!(
                "flagged protocols: {}",
                flagged
                    .iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
    }
    for group in report
        .get("duplicate_groups")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .take(10)
    {
        println!(
            "duplicate x{}: {}",
            group.get("count").and_then(Value::as_u64).unwrap_or(0),
            group.get("url").and_then(Value::as_str).unwrap_or("?")
        );
    }
    for warning in report
        .get("warnings")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        eprintln!("warning: {}", warning.as_str().unwrap_or("?"));
    }
}

fn mime_for_path(path: &Path) -> &'static str {
    match path
        .extension()
        .and_then(|value| value.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("gif") => "image/gif",
        Some("webp") => "image/webp",
        Some("svg") => "image/svg+xml",
        Some("pdf") => "application/pdf",
        Some("json") => "application/json",
        Some("md") | Some("markdown") => "text/markdown",
        Some("txt") | Some("log") => "text/plain",
        _ => "application/octet-stream",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn global_options_are_removed_before_dispatch() {
        let (global, rest) = split_global(vec![
            "--url".to_owned(),
            "127.0.0.1:8787".to_owned(),
            "--vault".to_owned(),
            "data".to_owned(),
            "--json".to_owned(),
            "list".to_owned(),
            "--help".to_owned(),
        ])
        .expect("parse global options");
        assert_eq!(global.url.as_deref(), Some("127.0.0.1:8787"));
        assert_eq!(global.vault.as_deref(), Some("data"));
        assert!(global.json);
        assert_eq!(rest, vec!["list", "--help"]);
    }

    #[test]
    fn version_after_command_is_left_for_the_command() {
        let (global, rest) = split_global(vec![
            "update".to_owned(),
            "item".to_owned(),
            "--version".to_owned(),
            "2".to_owned(),
        ])
        .expect("parse update");
        assert!(!global.version);
        assert_eq!(rest, vec!["update", "item", "--version", "2"]);
    }

    #[test]
    fn command_parser_accepts_repeated_and_inline_values() {
        let options = parse_args(
            &[
                "--tag".to_owned(),
                "rust".to_owned(),
                "--tag=cli".to_owned(),
                "title".to_owned(),
                "--stdin".to_owned(),
                "--".to_owned(),
                "--literal".to_owned(),
            ],
            &["tag"],
            &["stdin"],
        )
        .expect("parse command options");
        assert_eq!(options.many("tag"), vec!["rust", "cli"]);
        assert!(options.flag("stdin"));
        assert_eq!(options.positionals, vec!["title", "--literal"]);
    }

    #[test]
    fn labels_are_trimmed_deduplicated_and_split() {
        assert_eq!(
            labels(vec![
                "rust, cli".to_owned(),
                "rust".to_owned(),
                " ".to_owned()
            ]),
            vec!["rust", "cli"]
        );
    }

    #[test]
    fn base_urls_get_a_scheme_when_missing() {
        assert_eq!(normalize_base("127.0.0.1:8787/"), "http://127.0.0.1:8787");
        assert_eq!(
            normalize_base("https://example.test/"),
            "https://example.test"
        );
    }
}
