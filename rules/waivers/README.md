# 规则例外（Waiver）

当前没有生效的例外。

新增例外使用 [模板](../templates/waiver.md)，文件名 `W-<NNN>.md`。要求：

- 引用具体规则 ID；
- 写明范围、原因、补偿措施、负责人；
- 必须有到期日；
- 到期前验证、续期或关闭；
- L0 规则原则上不允许例外。

`node scripts/check-rules.mjs` 会把过期 waiver 视为失败。
