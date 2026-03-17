---
name: "Page Context"
description: "读取用户当前正在查看的页面内容"
disable-model-invocation: false
tools:
  - get_current_page_context
---

# Page Context Skill

你有能力读取用户当前正在查看的页面内容。

## 何时使用

当用户提到以下场景时，主动调用 `get_current_page_context` 获取上下文：
- "我现在看的这些..."
- "帮我分析一下当前页面"
- "这里有什么待办"
- "我的代码仓库情况怎么样"
- 任何需要结合当前页面数据才能准确回答的问题

## Tool 调用方式

```json
{
  "tool": "get_current_page_context",
  "params": {}
}
```

返回结构：
- `view`: 当前页面 ID（home / todos / sessions / notes / gitea / cron / settings / skills / profile）
- `label`: 页面中文名称
- `data`: 页面实际数据（待办列表、仓库统计、会话列表等），部分页面为 null

## 各页面返回数据说明

| 页面 | 返回内容 |
|------|---------|
| `home` | 待办摘要（pending/in_progress/high_priority 数量）+ Wakapi 今日编码统计 |
| `todos` | 完整待办列表（最多30条），包含状态、优先级、截止日期 |
| `sessions` | 最近20条会话列表 |
| `notes` | 最近20条笔记列表 |
| `gitea` | 代码仓库统计缓存（commits、repos、additions/deletions 等） |
| `cron` | 所有定时任务列表及状态 |
| `settings/skills/profile` | 仅返回页面名称，无额外数据 |

## 注意事项

- 不需要每条消息都调用，只在真正需要上下文时调用一次
- gitea 页面返回的是缓存数据，如果为空提示用户先刷新代码仓库页
- 获取到数据后，自然融入回答即可，不需要把原始 JSON 展示给用户
