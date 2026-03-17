---
name: "webfetch"
description: "从指定 URL 获取网页内容，支持 HTML、文本和 Markdown 格式"
disable-model-invocation: false
tools:
  - webfetch
---

你可以使用 `webfetch` 工具从互联网获取网页内容。

## 工具使用规则

- 调用 `webfetch` 时需要提供：
  - `url`: 完整的 URL 地址（必填）
  - `format`: 返回格式，可选 "html"、"text"、"markdown"（默认 "markdown"）

## 使用场景

- 获取网页文章内容
- 抓取 API 文档
- 读取在线资源
- 获取网页的纯文本或结构化内容

## 回复规范

1. 获取内容后，提取关键信息回复用户，不要直接输出全部原始内容
2. 如果用户要求总结，提供简洁的摘要
3. 如果 URL 无法访问，告知用户并建议检查链接
