# 桌面更新与签名脚手架

> 状态：脚手架文档；真实证书、公证与 updater key 属于外部条件。

## 1. 生成 updater key

在发布机执行（Tauri CLI）：

```bash
pnpm --dir apps/desktop exec tauri signer generate -w ~/.livehub-updater.key
```

把公钥写入 `apps/desktop/src-tauri/tauri.conf.json` 的 updater 配置，私钥只放 CI secret：

```text
TAURI_SIGNING_PRIVATE_KEY
TAURI_SIGNING_PRIVATE_KEY_PASSWORD
```

## 2. 配置端点

示例（需要替换域名与公钥）：

```json
{
  "plugins": {
    "updater": {
      "endpoints": [
        "https://updates.example.com/livehub/{{target}}/{{arch}}/{{current_version}}"
      ],
      "pubkey": "REPLACE_WITH_UPDATER_PUBLIC_KEY"
    }
  }
}
```

## 3. 发布

```bash
git tag v0.2.0
git push origin v0.2.0
```

`Desktop` workflow 会：

1. 构建 Web；
2. `bundle-desktop.sh`；
3. `tauri-action` 生成 draft release；
4. 有 `TAURI_SIGNING_PRIVATE_KEY` 时生成 updater 签名。

没有证书时产物未签名，只能本机测试。

## 4. 回滚

- 保留上一版安装包与 `latest.json`；
- 先撤下最新 release，再发布回滚版本；
- 不使用 `--force` 覆盖已发布版本号。

## 5. 未完成

- 真实 Apple/Windows 证书；
- notarization；
- 自动 updater 端点；
- 7 天真实使用验证。

这些不能由仓库内代码替代。
