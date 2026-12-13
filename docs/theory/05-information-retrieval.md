# 信息检索的可知与可解释

> 对应功能：Tantivy 全文索引、中文二元组、查询语法、分页、facet、高亮  
> 关联：[06 信息架构](06-information-architecture.md) · [总体方案](../00-LiveHub-总体方案.md)

## 1. 结论

搜索不是“把字符串塞进索引”，而是在**精确率、召回率、延迟、可解释性**之间做取舍。

LiveHub 当前选择：

- Tantivy 倒排索引；
- 中文按单字 + 重叠二元组；
- 英文小写词；
- 标题加权；
- 显式 query AST（AND/OR/NOT、phrase、field）；
- 分页/游标；
- 高亮；
- facet 过滤。

它提供的是**可解释的关键词检索**，不是语义搜索。

## 2. 倒排索引

```text
term → posting list(doc_id, frequency, positions)
```

查询时：

1. 解析 query；
2. 归一化/分词；
3. 查 posting；
4. 布尔/短语匹配；
5. 打分；
6. 过滤/分页；
7. 高亮。

索引是数据库的派生数据，可从事件/条目重建。

## 3. 中文分词

中文没有空格，分词是核心取舍。

项目策略：

- 单字：召回高，但噪音大；
- 重叠二元组：保留相邻关系，支持部分短语；
- 英文按小写词；
- 不依赖词典，避免“未登录词”直接丢失。

代价：

- 索引更大；
- 词项更多；
- 语义边界弱；
- 某些查询需要 phrase 精度。

项目注释明确：可替换为 jieba/lindera，而不改端口。

## 4. 相关性

Tantivy 默认使用 BM25 类打分；项目对标题/正文/标签等字段做 boost。

BM25 的直觉：

- 词频越高越相关，但边际递减；
- 文档越短，命中越重要；
- 词越稀有，权重越高；
- 字段 boost 表达“标题比正文更重要”。

相关性不是“正确性”；它是排序偏好，需要可解释：

- 高亮命中的词；
- 查询语法显式；
- 不把排序当事实；
- 索引版本变化后 cursor 失效，避免静默换序。

## 5. 精确率 / 召回率

| 目标 | 手段 | 代价 |
|---|---|---|
| 高召回 | 单字、OR、宽匹配 | 噪音 |
| 高精确 | phrase、AND、字段限定 | 漏召回 |
| 低延迟 | 索引、limit、cache | 内存/存储 |
| 可解释 | 高亮、query AST | 复杂度 |

没有“全都最好”；产品要明确当前查询的默认语义。

## 6. 分页

两种分页：

- offset：简单，但深页慢、结果可能漂移；
- keyset/cursor：稳定、可深分页，但需要稳定排序键与索引代际。

项目使用 `(score, segment, doc)` search-after，并带索引代际；索引变化后旧 cursor 返回错误，UI 提示重新搜索。

这是“正确性优先于假装稳定”的例子。

## 7. Facet

Facet 是聚合计数：

```text
lifecycle: active/archived/trashed
tag: rust/local-first
collection: reading/work
```

规则：

- 生命周期 facet 统计全库，不因当前选中而清零；
- tag/collection facet 可按当前生命周期过滤；
- facet 数字必须与列表同一数据源/同一时刻；
- “全部”必须显式请求全部生命周期。

## 8. 可解释性

搜索结果应能回答：

- 为什么这条排前面？
- 命中了哪些词？
- 是否被 lifecycle/tag/collection 过滤？
- 是否用了 phrase/字段？
- 索引是否刚重建？

项目通过高亮、query 语法、facet、分页元数据、索引代际提供线索。

## 9. 边界

当前不是：

- 语义/向量检索；
- 学习排序；
- 拼写纠错；
- 跨语言翻译；
- 分布式搜索；
- 永久稳定排名。

不要把“搜索到”当成“找到了唯一正确答案”。

## 10. 不变量

- 索引可从主数据重建；
- 查询语法可解释；
- 分页不静默跳结果；
- facet 与列表一致；
- 结果高亮不破坏原文；
- 索引失败不破坏主数据。

## 11. 延伸阅读

- Manning et al., *Introduction to Information Retrieval*
- Robertson & Zaragoza, *The Probabilistic Relevance Framework: BM25 and Beyond*
- Tantivy 文档
- 本项目 `crates/lh-index-tantivy/src/lib.rs`
