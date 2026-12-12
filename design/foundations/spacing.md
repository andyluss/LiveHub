# 间距、圆角与层级

> 状态：Accepted（2026-12-12）  
> 来源：`packages/tokens` 的 `spacing` / `radii` / `shadows` / `zIndex` / `density`

## 1. 间距

4px 基准：

```text
4  8  12  16  24  32
xs sm md  lg  xl  xxl
```

- 组件内部用 `xs/sm/md`；
- 区块之间用 `lg/xl`；
- 页面级留白用 `xl/xxl`；
- 不用 `13px/18px` 这类无来源值。

## 2. 圆角

| Token | 值 | 用途 |
|---|---:|---|
| `sm` | 9 | 输入、按钮、小控件 |
| `md` | 12 | 卡片、面板 |
| `lg` | 14 | Dialog、浮层 |
| `xl` | 20 | 大容器（少用） |
| `full` | 9999 | pill、头像 |

## 3. 阴影

Quiet Instrument 以边框为主，阴影只用于“离开页面”的层：

- `none`：普通面板；
- `raised`：选中/浮起卡片；
- `overlay`：菜单、popover；
- `modal`：Dialog。

不允许每个卡片都有阴影。

## 4. 层级

| Token | 用途 |
|---|---|
| `dropdown` | 下拉、菜单 |
| `sticky` | 吸顶栏 |
| `overlay` | 遮罩 |
| `modal` | Dialog |
| `toast` | Toast，最高 |

## 5. 密度

- 舒适：控件 36px、行高 40px；
- 紧凑：控件 30px、行高 32px；
- 密度只改变间距/高度，不改变语义颜色；
- 触屏优先舒适，桌面可选紧凑。
