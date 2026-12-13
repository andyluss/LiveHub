# UI as Data 与协议边界

> 对应功能：ViewSpec、保存视图、布局/列、跨端渲染、主题  
> 关联：[06 信息架构](06-information-architecture.md) · [设计语言](../../design/languages/quiet-instrument.md) · [ADR-0005](../adr/0005-ui-as-data-web-first.md)

## 1. 结论

LiveHub 把“界面的一部分”当数据，而不是只当代码：

- 视图 = 查询 + 过滤 + 排序 + 布局；
- block = 结构化内容；
- theme/token = 可 remap 的样式数据；
- 跨端渲染器消费同一语义。

这带来可保存、可迁移、可组合，但也带来 schema/版本/安全/复杂度。

## 2. 数据 vs 渲染

```text
数据（可版本化）        渲染（可替换）
ViewSpec / SavedView  → Web / Tauri / Expo
BlockDocument         → DOM / RN
Theme tokens          → CSS/Tamagui
```

原则：

- 业务状态不藏在组件内部；
- 渲染器不成为唯一数据源；
- 数据可导出；
- 渲染器可替换；
- 未知字段可忽略/保留。

## 3. 为什么不是“JSON 存 UI”

“UI as Data”不是把 React 组件序列化。

它限制在：

- 布局/视图/查询；
- 内容块；
- 主题；
- 快捷键（部分）；
- 不包含任意脚本/HTML。

安全边界：

- 不执行用户提供的任意代码；
- 富 UI 插件需要沙箱/权限（未来）；
- ViewSpec 只描述数据，不描述行为。

## 4. Schema 演进

数据会比代码活得久，所以需要：

- `schema_version`；
- 向后兼容/迁移；
- 未知字段保留；
- 旧视图可读；
- 渲染器支持多版本；
- 迁移测试。

反例：

```text
✗ 直接改字段含义
✗ 删除字段导致旧视图崩
✗ 只在新客户端测试
```

## 5. 跨端一致性

同语义，不同布局：

- Web/Tauri：多面板、高密度、键盘；
- Expo：单列、触控、低频；
- 主题/密度可不同；
- 状态/语气/颜色语义一致。

不追求像素级一致，追求：

- 同一数据；
- 同一状态；
- 同一操作结果；
- 同一可访问性底线。

## 6. 复杂度

UI as Data 的代价：

- schema 版本；
- 验证；
- 迁移；
- 渲染器差异；
- 安全；
- 调试（数据/渲染分离）。

不适合：

- 一次性动画；
- 高度定制的单页；
- 任意脚本插件。

## 7. 项目映射

- `ViewSpec`/saved views；
- `BlockDocument`；
- `packages/tokens` semantic tokens；
- `apps/web` + `apps/mobile`；
- `rules/L1-architecture/R-ARCH-003`。

## 8. 不变量

- 数据可导出；
- schema 有版本；
- 旧数据可读；
- 未知字段不导致崩溃；
- 不执行任意代码；
- 渲染器不篡改事实源；
- 跨端语义一致。

## 9. 反模式

- 把 UI 状态只存在 localStorage；
- 视图不可重建；
- 序列化组件树；
- 用 UI 数据绕过权限；
- 跨端各自定义状态；
- 无迁移的 schema 变更。

## 10. 延伸阅读

- ADR-0005（UI as Data）
- React 的声明式 UI 模型
- 本项目 ViewSpec / block schema 文档
