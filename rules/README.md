# LiveHub 规则中心（草案）

> 状态：方案待评审  
> 方案文档：[00-规则体系方案.md](00-规则体系方案.md)

本目录将作为 LiveHub 的规约中心：开发、架构、功能、文档、安全、发布和 AI 协作都以这里的规则为入口。

当前只放了方案，还没有拆成正式规则文件。评审通过后建议按以下结构落地：

```text
rules/
  README.md                 # 入口：规则索引、阅读顺序、冲突处理
  registry.yaml             # 机器可读规则清单
  00-规则体系方案.md         # 本方案
  L0-constitution/          # 不可协商原则
  L1-architecture/          # 架构与数据边界
  L2-engineering/           # 工程、测试、文档、Git
  L3-product/               # 功能与产品行为
  L4-operations/            # 发布、备份、安全、运维
  L5-ai-collaboration/      # AI/协作者行为
  templates/                # 规则、任务、ADR、PR 模板
  waivers/                  # 有时限的例外
  changelog.md              # 规则变更记录
```

## 评审时优先看

1. 分层是否合理；
2. 规则 ID、状态、强制级别是否够用；
3. 是否应该上 CI 硬门；
4. `AGENTS.md` 保留为入口还是迁移；
5. 是否覆盖“AI 协作”和“功能开发流程”。

讨论与修改直接改方案文档即可；确定后再拆正式规则。
