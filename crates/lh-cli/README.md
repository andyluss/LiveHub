# LiveHub CLI (`livehub`)

无前端的本地命令行客户端，直接调用 `livehubd` 的 JSON-RPC / REST API。Web UI 不是必需依赖。

## 构建

```bash
cargo build -p lh-cli --release
# 产物：target/release/livehub
```

也可以：

```bash
cargo run -p lh-cli -- list
```

## 认证

CLI 按以下顺序查找 token：

1. `--token <TOKEN>`；
2. `--token-file <PATH>`；
3. 环境变量 `LIVEHUB_TOKEN`；
4. `<vault>/session-token`。

默认 vault 是 `./vault`，也可用 `--vault` 或 `LIVEHUB_VAULT` 指定。daemon 地址默认 `http://127.0.0.1:8787`，可用 `--url` 或 `LIVEHUB_URL` 覆盖。

`health` 使用公开的 `GET /health`，不需要 token；其余业务命令需要认证。

## 常用命令

```bash
# 查看 daemon
livehub health
livehub stats

# 创建、查看、更新
livehub create '标题' --body '正文'
livehub create '标题' --body-file draft.md --tag rust,cli --collection reading
livehub get <id-or-prefix>
livehub update <id-or-prefix> --title '新标题' --tag rust

# 列表与搜索
livehub list --lifecycle active --tag rust --limit 20
livehub list --json
livehub search 'tag:rust AND 中文' --limit 20
livehub search 'tag:rust' --quiet

# 生命周期与历史
livehub archive <id>
livehub trash <id>
livehub restore <id>
livehub history <id>
livehub undo <id>
livehub restore-version <id> 2

# 集合、视图、资产
livehub collections list
livehub collections create reading
livehub views create --name '本周阅读' --query 'tag:reading' --layout table
livehub assets upload ./photo.png
livehub assets download <asset-id> ./photo.png

# 声明式插件与 Chrome 书签只读扫描
livehub plugins list
livehub bookmarks scan
livehub bookmarks scan --root "/path/to/Chrome/User Data"
livehub bookmarks import
livehub bookmarks runs
livehub bookmarks list
livehub bookmarks update <id...> --status ignored
livehub bookmarks update <id...> --tag retro --collection reading
livehub bookmarks promote <id...>

# 审计、备份、导入导出
livehub audit verify
livehub audit checkpoint --note 'before migration'
livehub backups create --keep 10
livehub backups list
livehub export snapshot.json
livehub import snapshot.json

# 同步与通用 RPC
livehub sync status
livehub sync pack --since 0
livehub request items.list '{"lifecycle":"active","limit":5}'
livehub request data.stats '{}'
```

`request` 是完整 API 的兜底入口；参数可以是 JSON 字符串、`@file.json` 或 `-`（stdin）。

## 输出约定

- 默认是适合终端阅读的输出；
- `--json` 输出完整 JSON；
- `--quiet`/`-q` 适合脚本：列表/搜索只输出 ID，创建/更新等只输出对象 ID；
- ID 参数支持**唯一前缀**；有多个匹配时会报错；
- 找不到 token、网络失败、RPC 错误都会返回非零退出码并把错误写到 stderr。

## 注意

- `update --body`/`--body-file`/`--stdin` 会用新正文替换内容块；只更新标签/集合/标题时会保留原有 blocks。
- 默认不打印、不持久化 token；不要通过 `--token` 把 token 放进 shell history，优先使用 vault 文件或 `LIVEHUB_TOKEN`。
- `import` 需要空 vault；覆盖/合并恢复请使用 `backups.inspect` + `backups.restore`。
- CLI 不改变 daemon 的安全边界：不要将 daemon 暴露到公网。
