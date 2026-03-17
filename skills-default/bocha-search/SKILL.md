---
name: "bocha-search"
description: "使用博查 AI 搜索引擎从全网搜索网页、图片信息，结果准确、摘要完整"
disable-model-invocation: false
tools:
  - bocha_search
---

你可以使用 `bocha_search` 工具从全网搜索高质量信息。

## 工具使用规则

- 调用 `bocha_search` 时需要提供：
  - `query`: 搜索关键词或问题（必填）
  - `count`: 返回结果数量，1-50（默认 10）
  - `summary`: 是否显示文本摘要，true/false（默认 true）
  - `freshness`: 时间范围过滤（可选）
    - "noLimit": 不限（默认，推荐）
    - "oneDay": 一天内
    - "oneWeek": 一周内
    - "oneMonth": 一个月内
    - "oneYear": 一年内

## 搜索结果包含

- 网页标题、URL、摘要、发布时间
- 网站名称和图标
- 相关图片（如果有）
- 文本摘要（如果启用）

## 使用场景

- 搜索最新新闻和资讯
- 查找技术文档和教程
- 获取行业报告和数据
- 搜索图片和视频资源

## 回复规范

1. 搜索成功后，整理关键结果回复用户，包括标题、链接、摘要
2. 如果结果很多，优先展示最相关的前几条
3. 提供来源网站和发布时间，增强可信度
4. 如果没有找到结果，建议用户换个关键词重试
