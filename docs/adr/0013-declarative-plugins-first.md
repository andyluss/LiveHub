# ADR-0013：先声明式插件，后补 WASM 宿主

- **状态**：Accepted
- **日期**：2026-12-15
- **决策者**：项目发起人
- **相关**：[ADR-0004](0004-wasm-extensions-capabilities.md) · [P-005](../proposals/005-plugin-capabilities.md) · [P-012](../proposals/012-chrome-bookmark-import.md)

## 背景

LiveHub 已经确定长期方向：WASM + 能力安全 + 受控 UI 扩展。但 P-005 仍处于 Proposed，尚无 Wasmtime/WIT、插件安装/卸载、能力授权和 UI 贡献实现。

Chrome 书签导入是第一项需要“扩展入口”的真实功能。它的第一阶段只需要：

- 声明来源与能力；
- 在 UI 提供入口；
- 调用一个明确授权的宿主能力；
- 失败可隔离、可诊断。

为了书签功能不被插件宿主建设阻塞，同时不引入任意 JS/原生代码注入，需要先落一个可用的声明式扩展层。

## 决策

1. 第一版插件只支持声明式清单 `plugin.json`，默认目录为 `extensions/`，可用 `LIVEHUB_PLUGINS_DIR` 覆盖。
2. 清单包含：
   - `schema_version`、`id`、`name`、`version`、描述；
   - `capabilities` 能力声明；
   - `actions` 动作声明，引用 capability 与宿主动作 handler；
   - `views` 视图贡献，支持 `right-rail` / `main`，可关联 action。
3. 插件不执行任意代码。`handler` 必须由宿主实现；未知 handler 返回插件错误，不能动态执行脚本。
4. 当前插件动作只能是宿主已实现的能力。第一项能力是 `builtin:chrome-bookmarks.scan`，由 `lh-chrome-bookmarks` 只读扫描本机 Chrome profile 的 `Bookmarks` JSON。
5. 插件发现、能力声明与视图贡献通过 `plugins.list` 暴露；动作通过 `plugins.run` 执行；Web UI 只渲染宿主提供的插件视图原语。
6. 暂不实现 Wasmtime/WIT、WASM JSON ABI、插件安装/卸载/启用停用、权限逐项确认、签名或插件市场。书签暂存/分类等核心导入能力先由宿主提供通用能力，后续再评估做 WASM 解析器。
7. 插件清单加载失败进入 `plugins` 错误列表，不阻塞核心服务或其它插件。

## 后果

**正面**

- 书签功能有可验证的插件清单、能力声明和 Web 入口；
- 不引入任意代码执行面；
- 插件清单、动作和视图边界可独立测试；
- 为后续 WASM 解析器/连接器留下稳定的能力和动作边界。

**负面**

- 当前不是完整的 WASM 插件宿主；
- 插件不能自定义解析器或 UI，只能使用宿主已实现的能力；
- 插件安装、权限审批和回滚仍是后续工作；
- 需要避免把业务逻辑悄悄塞回宿主而失去插件边界。

## 替代方案

1. **先实现 WASM 宿主**：安全边界最完整，但 Wasmtime/WIT、能力授权和 UI 贡献会显著拖延书签功能；留待插件需要任意解析器或视图逻辑时再做。
2. **Chrome 扩展**：浏览器侧入口自然，但用户明确选择了 LiveHub 内部插件，且多 profile 的只读扫描仍需要本机能力。
3. **完全无插件，直接内置书签 UI**：实现最快，但不符合本次“功能作为扩展插件”的方向，也没有可复用的能力/视图边界。

## 复审条件

- 出现必须由插件提供任意解析、转码或 UI 逻辑的需求；
- 插件需要独立分发、签名或第三方安装；
- 宿主内置动作数量增长到无法维护；
- 能力授权/网络代理设计明确后，评估 Wasmtime/WIT 或 WASM JSON ABI。
