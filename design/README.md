# LiveHub Design

> 状态：方案草案，待项目发起人决策  
> 主方案：[00-设计系统方案.md](00-设计系统方案.md)  
> 关联：[UI 组件库选型](../docs/02-UI组件库选型方案.md) · [ADR-0009](../docs/adr/0009-react-native-tamagui-dual-ui.md) · [UI 规则](../rules/L3-product/R-PROD-003-ui-accessibility.md)

`design/` 用于沉淀 LiveHub 的设计决策、基础规范、组件/模式说明和设计评审记录。**不复制代码**：token 的来源仍是 `packages/tokens`，共享组件在 `packages/ui`，页面样式在 `apps/web`。

## 当前内容

- [设计系统方案（含决策选项）](00-设计系统方案.md)

## 建议的后续结构

```text
design/
  README.md
  00-设计系统方案.md
  principles.md              # 设计原则与语气
  foundations/
    color.md                 # 颜色、语义色、对比度
    typography.md            # 字体、字号、行高、中文排版
    spacing.md               # 间距、密度、圆角、阴影
    motion.md                # 动效、减少动态
    iconography.md           # 图标与插画
  components/
    button.md
    input.md
    dialog.md
    ...
  patterns/
    capture.md               # 快速捕获
    search.md                # 搜索/筛选
    destructive.md           # 删除/覆盖确认
    ...
  decisions/                 # 设计决策记录（DS-ADR）
  preview/                   # 可离线打开的静态样张（可选）
```

第一阶段只写方案；结构在决策后按选项落地，不预先创建空目录。
