# LiveHub 声明式扩展

当前第一版插件机制是**声明式**的：扩展目录只放 `plugin.json`，宿主读取清单、能力声明、动作与视图贡献；插件不执行任意代码。

位置：默认相对 daemon 工作目录的 `extensions/`，可通过环境变量 `LIVEHUB_PLUGINS_DIR` 覆盖。

```text
extensions/
  chrome-bookmarks/
    plugin.json
```

## 清单

```json
{
  "schema_version": 1,
  "id": "chrome-bookmarks",
  "name": "Chrome 书签",
  "version": "0.1.0",
  "description": "…",
  "capabilities": [
    { "id": "fs.read.chrome-bookmarks", "label": "只读 Chrome 书签文件" },
    { "id": "bookmarks.stage", "label": "读取 Chrome 书签并写入暂存库" }
  ],
  "actions": [
    {
      "id": "scan",
      "label": "只读扫描 Chrome 书签",
      "capability": "fs.read.chrome-bookmarks",
      "handler": "builtin:chrome-bookmarks.scan"
    },
    {
      "id": "import",
      "label": "导入 Chrome 书签到暂存库",
      "capability": "bookmarks.stage",
      "handler": "builtin:chrome-bookmarks.import"
    }
  ],
  "views": [
    {
      "id": "chrome-bookmarks",
      "label": "Chrome 书签",
      "location": "right-rail",
      "action": "scan",
      "description": "…"
    }
  ]
}
```

约束：

- `id` / capability / action / view id 只能使用小写字母、数字和 `-`；
- action 必须引用已声明的 capability；
- view 的 `location` 当前支持 `right-rail` 和 `main`；
- `handler` 必须是宿主实现的动作；未知 handler 不能执行；
- 加载失败会出现在 `plugins.list` 的 `errors` 中，不阻塞其他插件或核心功能。

## 当前限制

- 尚未实现 Wasmtime/WIT 或 WASM JSON ABI 宿主；
- 尚未实现插件安装、卸载、启用/禁用、权限逐项确认和签名；
- 当前只有 `chrome-bookmarks` 的 `scan` / `import` 两个内置宿主动作；Web 视图包含扫描报告与书签暂存库；
- 视图贡献由宿主提供对应 UI；插件不能注入任意 React/JS。

