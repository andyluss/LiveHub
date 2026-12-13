# Quiet Instrument · 基础

> 属于：[Quiet Instrument](../quiet-instrument.md) · [设计语言索引](../README.md)  
> 内容：颜色、字体、间距/形状/层级、动效

## 5. 颜色

### 5.1 语义

使用 `semanticColors`：

```text
canvas / surface / surfaceRaised / surfaceMuted
border / borderStrong
text / textMuted / textFaint
accent / accentStrong / accentInk
danger / dangerSurface / success
```

### 5.2 规则

- 一屏一个主强调色；
- 状态色只表达状态，不做装饰；
- 选中态 = 背景/边框/字重/图标组合，不只靠颜色；
- 调色板只 remap semantic，不改组件；
- 正文对比度 ≥ 4.5:1。

## 6. 字体与排版

- 中文正文系统无衬线，行高 ≥ 1.6；
- 标题与正文同一家族，靠字号/字重分层；
- 字阶：`display/title/subtitle/body/small/caption/mono`；
- 数字、版本、哈希、时间戳使用等宽/表格数字；
- 长文本宽度约 70–80 字符；
- 不用 13px/18px 等无来源字号。

## 7. 间距、形状、层级

- 4px 基准：`4/8/12/16/24/32`；
- 圆角：`sm/md/lg/full`；
- 普通面板用边框，不用阴影；
- 阴影：`raised / overlay / modal`；
- 层级：dropdown < sticky < overlay < modal < toast；
- 密度：舒适 36px 控件 / 紧凑 30px。

## 8. 动效

- 120ms：hover/focus；
- 180ms：面板/弹窗/Toast；
- 260ms：大区域；
- 曲线 `cubic-bezier(.2,.8,.2,1)`；
- 尊重 `prefers-reduced-motion`；
- 不做视差、无限动画、弹跳。

