# SmartTODO 项目规划文档

## 项目概述

SmartTODO 是一个基于 Tauri + Next.js 的 macOS 个人效率管理系统，集成 pi_agent_rust 作为核心 AI Agent，提供智能笔记、知识库管理、计划生成、定时任务等功能。采用现代化的动画和交互设计，提供流畅的用户体验。

## 核心特性

1. **个人信息管理**：记录效率、性格、习惯等个人数据
2. **智能 TODO 系统**：AI 自动生成待办事项并判断优先级
3. **知识库管理**：多领域知识的结构化存储和检索
4. **事件库**：时间线记录，支持截图和快捷记录
5. **定时任务**：自动执行脚本、更新数据、生成报告
6. **AI Agent 集成**：基于 pi_agent_rust 的智能对话和任务执行

---

## 技术架构

### 技术栈

```
前端层：
├── Next.js 14+ (App Router)    # React 框架
├── TypeScript                   # 类型安全
├── TipTap / Lexical            # 富文本编辑器
├── Zustand / Jotai             # 状态管理
├── TanStack Query              # 数据获取和缓存
├── Tailwind CSS                # 样式框架
├── GSAP                        # 高性能动画库
├── Lottie                      # 矢量动画
├── Framer Motion               # React 动画库（可选）
└── react-hotkeys-hook          # 快捷键管理

应用层：
├── Tauri 2.x                   # 跨平台框架
├── Rust                        # 后端语言
└── pi_agent_rust               # AI Agent 核心

数据层：
├── SQLite                      # 结构化数据（元数据、索引）
├── 文件系统                     # 笔记内容、附件
└── JSON/JSONL                  # 配置、会话记录
```

### 项目结构

```
SmartTODO/
├── src-tauri/                  # Tauri 后端
│   ├── src/
│   │   ├── main.rs            # 应用入口
│   │   ├── agent/             # pi_agent_rust 集成
│   │   │   ├── mod.rs
│   │   │   ├── session.rs     # Session 管理
│   │   │   ├── config.rs      # Agent 配置
│   │   │   └── bridge.rs      # 前后端桥接
│   │   ├── db/                # 数据库模块
│   │   │   ├── mod.rs
│   │   │   ├── schema.rs      # 数据库 Schema
│   │   │   ├── models.rs      # 数据模型
│   │   │   └── migrations/    # 数据库迁移
│   │   ├── commands/          # Tauri 命令
│   │   │   ├── mod.rs
│   │   │   ├── config.rs      # 配置管理命令
│   │   │   ├── session.rs     # Session 命令
│   │   │   ├── notes.rs       # 笔记命令
│   │   │   ├── tasks.rs       # 任务命令
│   │   │   ├── shortcuts.rs   # 快捷键命令
│   │   │   └── window.rs      # 窗口管理命令
│   │   ├── scheduler/         # 定时任务
│   │   │   ├── mod.rs
│   │   │   ├── executor.rs    # 任务执行器
│   │   │   └── workspace.rs   # 工作空间管理
│   │   ├── permissions/       # 权限系统
│   │   │   ├── mod.rs
│   │   │   └── sandbox.rs     # 沙箱隔离
│   │   └── utils/             # 工具函数
│   ├── Cargo.toml
│   └── tauri.conf.json        # Tauri 配置
│
├── src/                       # Next.js 前端
│   ├── app/                  # App Router
│   │   ├── layout.tsx        # 根布局
│   │   ├── page.tsx          # 首页（仪表盘）
│   │   ├── mini/             # 快捷弹窗页面
│   │   │   └── page.tsx      # 快捷输入界面
│   │   ├── chat/             # AI 对话页面
│   │   ├── notes/            # 笔记管理
│   │   ├── knowledge/        # 知识库
│   │   ├── tasks/            # 任务管理
│   │   ├── events/           # 事件记录
│   │   └── settings/         # 设置页面
│   ├── components/           # 通用组件
│   │   ├── ui/               # 基础 UI 组件
│   │   ├── Editor/           # 富文本编辑器
│   │   ├── Chat/             # AI 对话界面
│   │   ├── Sidebar/          # 侧边栏
│   │   ├── Modal/            # 弹窗组件
│   │   ├── Animations/       # 动画组件
│   │   │   ├── LottiePlayer.tsx
│   │   │   ├── GSAPWrapper.tsx
│   │   │   └── transitions.ts
│   │   └── Settings/         # 设置面板
│   ├── hooks/                # 自定义 Hooks
│   │   ├── useAgent.ts       # Agent 交互
│   │   ├── useSession.ts     # Session 管理
│   │   ├── useConfig.ts      # 配置管理
│   │   ├── useNotes.ts       # 笔记操作
│   │   ├── useHotkeys.ts     # 快捷键管理
│   │   └── useModal.ts       # 弹窗管理
│   ├── store/                # 状态管理
│   │   ├── agentStore.ts     # Agent 状态
│   │   ├── configStore.ts    # 配置状态
│   │   ├── uiStore.ts        # UI 状态
│   │   └── modalStore.ts     # 弹窗状态
│   ├── types/                # TypeScript 类型
│   │   ├── agent.ts
│   │   ├── config.ts
│   │   ├── note.ts
│   │   ├── task.ts
│   │   └── shortcuts.ts
│   ├── utils/                # 工具函数
│   │   ├── tauri.ts          # Tauri API 封装
│   │   ├── format.ts         # 格式化工具
│   │   └── animations.ts     # 动画工具
│   ├── styles/               # 样式文件
│   │   └── globals.css       # 全局样式
│   └── public/               # 静态资源
│       └── lottie/           # Lottie 动画文件
│
├── data/                     # 用户数据目录（运行时）
│   ├── database.db          # SQLite 数据库
│   ├── notes/               # 笔记内容
│   ├── attachments/         # 附件和截图
│   ├── sessions/            # AI Session 记录
│   ├── workspace/           # 脚本工作空间
│   └── config.json          # 用户配置
│
├── package.json
├── tsconfig.json
├── next.config.js           # Next.js 配置
├── tailwind.config.js       # Tailwind 配置
└── PROJECT_PLAN.md          # 本文档
```

---

## 数据库设计

### SQLite Schema

```sql
-- 配置表
CREATE TABLE configs (
    id INTEGER PRIMARY KEY,
    key TEXT UNIQUE NOT NULL,
    value TEXT NOT NULL,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- AI 提供商配置
CREATE TABLE ai_providers (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL,           -- anthropic, openai, ollama 等
    base_url TEXT,                       -- API 基础 URL
    api_key TEXT,                        -- API Key（加密存储）
    default_model TEXT,                  -- 默认模型
    enabled BOOLEAN DEFAULT 1,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- AI Session 表
CREATE TABLE ai_sessions (
    id TEXT PRIMARY KEY,                 -- UUID
    title TEXT,
    provider_id INTEGER,
    model TEXT,
    context_size INTEGER DEFAULT 0,      -- 上下文 token 数
    message_count INTEGER DEFAULT 0,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (provider_id) REFERENCES ai_providers(id)
);

-- Session 消息表
CREATE TABLE session_messages (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL,
    role TEXT NOT NULL,                  -- user, assistant, system
    content TEXT NOT NULL,
    tokens INTEGER,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (session_id) REFERENCES ai_sessions(id) ON DELETE CASCADE
);

-- 笔记表
CREATE TABLE notes (
    id TEXT PRIMARY KEY,                 -- UUID
    title TEXT NOT NULL,
    content_path TEXT NOT NULL,          -- 内容文件路径
    folder_id TEXT,
    tags TEXT,                           -- JSON 数组
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (folder_id) REFERENCES folders(id)
);

-- 文件夹表
CREATE TABLE folders (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    parent_id TEXT,
    path TEXT NOT NULL,                  -- 完整路径
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (parent_id) REFERENCES folders(id)
);

-- 标签表
CREATE TABLE tags (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL,
    color TEXT,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 笔记链接表（双向链接）
CREATE TABLE note_links (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source_note_id TEXT NOT NULL,
    target_note_id TEXT NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (source_note_id) REFERENCES notes(id) ON DELETE CASCADE,
    FOREIGN KEY (target_note_id) REFERENCES notes(id) ON DELETE CASCADE,
    UNIQUE(source_note_id, target_note_id)
);

-- 任务表
CREATE TABLE tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    priority INTEGER DEFAULT 0,          -- AI 判断的优先级 0-10
    status TEXT DEFAULT 'pending',       -- pending, in_progress, completed, cancelled
    due_date TIMESTAMP,
    created_by TEXT DEFAULT 'user',      -- user, ai
    note_id TEXT,                        -- 关联笔记
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    completed_at TIMESTAMP,
    FOREIGN KEY (note_id) REFERENCES notes(id)
);

-- 事件记录表
CREATE TABLE events (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL,
    description TEXT,
    event_type TEXT,                     -- screenshot, note, task, custom
    content TEXT,                        -- JSON 格式的详细内容
    attachments TEXT,                    -- JSON 数组，附件路径
    occurred_at TIMESTAMP NOT NULL,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 个人信息表
CREATE TABLE personal_info (
    id INTEGER PRIMARY KEY,
    category TEXT NOT NULL,              -- efficiency, personality, habits 等
    key TEXT NOT NULL,
    value TEXT NOT NULL,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(category, key)
);

-- 定时任务表
CREATE TABLE scheduled_tasks (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    cron_expression TEXT NOT NULL,       -- Cron 表达式
    script_path TEXT NOT NULL,           -- 脚本路径
    enabled BOOLEAN DEFAULT 1,
    last_run TIMESTAMP,
    next_run TIMESTAMP,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 定时任务执行日志
CREATE TABLE task_execution_logs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    task_id TEXT NOT NULL,
    status TEXT NOT NULL,                -- success, failed, timeout
    output TEXT,
    error TEXT,
    duration_ms INTEGER,
    executed_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (task_id) REFERENCES scheduled_tasks(id)
);

-- 索引
CREATE INDEX idx_notes_folder ON notes(folder_id);
CREATE INDEX idx_notes_updated ON notes(updated_at DESC);
CREATE INDEX idx_tasks_status ON tasks(status);
CREATE INDEX idx_tasks_priority ON tasks(priority DESC);
CREATE INDEX idx_events_occurred ON events(occurred_at DESC);
CREATE INDEX idx_session_messages_session ON session_messages(session_id);
```

---

## 分阶段实施计划

### 第一阶段：基础框架搭建（当前阶段）

#### 目标
- 搭建 Tauri + React 应用框架
- 实现 AI Session 基础管理
- 实现配置持久化
- 完成基础 UI 布局

#### 任务清单

**1. 项目初始化**
- [x] 创建 Tauri 项目
- [x] 配置 Next.js + TypeScript（实际使用 Next.js 而非 Vite）
- [x] 配置 Tauri 权限和窗口设置
- [x] 设置开发环境和构建脚本

**2. 数据库初始化**
- [x] 创建 SQLite 数据库模块
- [x] 实现数据库 Schema 和迁移
- [x] 实现配置表（app_config）
- [x] 实现 Session 相关表（chat_sessions, chat_messages）
- [x] 实现 TODO 表（todos）
- [x] 实现定时任务表（scheduled_tasks, task_execution_logs）

**3. 配置管理**
- [x] 实现配置持久化（Tauri 命令）
  - `save_config(base_url, model, api_key)` - 保存配置
  - `get_config()` - 获取配置
- [x] 实现工作目录管理
  - `get_workspace_config()` - 获取工作目录配置
  - `set_workspace_directory(workspace_dir)` - 设置工作目录
- [ ] 实现多 AI 提供商管理（当前只支持单一配置）

**4. AI Session 管理**
- [x] 实现 Session 创建和管理
  - `create_session(title)` - 创建新会话
  - `list_sessions()` - 列出所有会话
  - `get_session(id)` - 获取会话详情
  - `delete_session(id)` - 删除会话
  - `update_session_title(id, title)` - 更新会话标题
- [x] 实现消息发送和接收
  - `send_message(session_id, content)` - 发送消息
  - `get_messages(session_id)` - 获取消息历史
- [x] 实现流式响应
  - 使用 Tauri Event 系统传递流式数据（stream-chunk, stream-reasoning）
- [x] 实现自动会话命名（独立 AI Agent）

**5. 前端基础框架**
- [x] 创建基础布局组件
  - 左侧导航栏（NavItem）
  - 主内容区（各种 Panel）
  - 右侧聊天面板（可折叠）
- [x] 实现视图切换系统（home/profile/skills/todos/sessions/cron/settings）
- [ ] 实现状态管理（当前使用 React useState，未使用 Zustand/Jotai）

**6. AI 对话界面**
- [x] 实现对话组件
  - MessageList（消息列表）
  - MessageInput（输入框）
  - 多种消息气泡（UserMessage, AIResponse, ReasoningMessage, ToolCallMessage, MetaMessage）
- [x] 实现流式响应显示
- [x] 实现 Session 切换
- [x] 实现上下文管理
- [x] 实现 30 分钟不活动自动清空

**7. 设置界面**
- [x] 实现基础配置界面
  - 配置工作目录
  - 配置 Base URL、Model、API Key
- [ ] 实现测试连接功能
- [ ] 实现主题切换
- [ ] 实现语言设置

**8. 快捷弹窗系统**
- [ ] 实现多窗口管理
- [ ] 实现全局快捷键
- [ ] 实现快捷弹窗 UI
- [ ] 实现快捷输入功能

**9. Skills 系统（已完成）**
- [x] 实现 Skill 文件解析（YAML frontmatter + Markdown）
- [x] 实现 Skill CRUD 操作
  - `list_skills()` - 列出所有 skills
  - `save_skill(name, description, content, tools)` - 保存 skill
  - `delete_skill(name)` - 删除 skill
- [x] 实现 Skill 注入到 AI 上下文
- [x] 实现 session 级 skill 持久化（单活跃模式）
- [x] 实现默认 skills（todo-manager, profile）
- [x] 前端 SkillsPanel 组件

**10. TODO 系统（已完成）**
- [x] 实现 TODO CRUD 操作
  - `create_todo()` - 创建任务
  - `list_todos(status, scope)` - 列出任务
  - `update_todo_status()` - 更新状态
  - `update_todo()` - 更新任务
  - `delete_todo()` - 删除任务
- [x] 实现父子任务（subtasks）
- [x] 实现任务权重和进度计算
- [x] 实现任务标签系统
- [x] 实现任务过滤（状态、周期）
- [x] 实现 AI 工具调用创建/更新任务
- [x] 实现实时事件通知（todo-changed）
- [x] 前端 TodosPanel 组件（看板视图）

**11. 定时任务系统（已完成）**
- [x] 实现 Cron 调度器（tokio-cron-scheduler）
- [x] 实现定时任务 CRUD
  - `list_scheduled_tasks()` - 列出任务
  - `create_scheduled_task()` - 创建任务
  - `update_scheduled_task()` - 更新任务
  - `delete_scheduled_task()` - 删除任务
  - `trigger_task_now()` - 立即执行
- [x] 实现任务执行日志
  - `log_task_execution()` - 记录执行
  - `get_task_execution_logs()` - 查看日志
- [x] 实现自动会话命名任务（auto_title_sessions）
  - 使用独立 AI Agent 实例
  - 扫描未命名会话并生成标题
  - 详细执行日志
- [x] 前端 CronPanel 组件

**12. 个性化系统（已完成）**
- [x] 实现工作目录文件操作
  - `read_workspace_file()` - 读取文件
  - `write_workspace_file()` - 写入文件
  - `append_workspace_file()` - 追加内容
  - `delete_workspace_file()` - 删除文件
  - `list_workspace_files()` - 列出文件
- [x] 实现 me.md（AI 自我认知）
- [x] 实现 master.md（AI 对用户的认知）
- [x] 前端 ProfilePanel 组件（显示 me.md 和 master.md）

**13. Session 管理增强（已完成）**
- [x] 实现 Session 列表展示
- [x] 实现 Session 切换
- [x] 实现 Session 创建
- [x] 实现 Session 删除
- [x] 实现 Session 标题更新
- [x] 实现命名状态显示（待命名标签）
- [x] 前端 SessionsPanel 组件

#### 技术要点

#### 动画和交互设计

**动画库选择**：
- **GSAP (GreenSock Animation Platform)**：用于复杂的时间线动画、页面转场、元素动画
- **Lottie**：用于设计师制作的矢量动画，如加载动画、图标动画、空状态插画
- **Framer Motion**（可选）：用于简单的 React 组件动画和手势交互

**快捷键系统**：
- 使用 `react-hotkeys-hook` 管理应用内快捷键
- 使用 Tauri 的全局快捷键 API 注册系统级快捷键
- 支持自定义快捷键配置

**全局弹窗系统（类似翻译软件）**：
- 主窗口：常规应用窗口
- 快捷弹窗（Mini Window）：
  - 按全局快捷键（如 Cmd+Shift+Space）唤起
  - 小尺寸无边框窗口（300x400px）
  - 始终置顶（always-on-top）
  - 支持透明背景和圆角
  - 可跟随鼠标位置或屏幕中央显示
  - 失去焦点自动隐藏
  - 用于快速记录、快速 AI 对话、快速创建任务
- 使用 Tauri 多窗口 API 管理

**Tauri 配置示例**
```json
{
  "build": {
    "beforeDevCommand": "npm run dev",
    "beforeBuildCommand": "npm run build",
    "devPath": "http://localhost:3000",
    "distDir": "../out"
  },
  "package": {
    "productName": "SmartTODO",
    "version": "0.1.0"
  },
  "tauri": {
    "allowlist": {
      "all": false,
      "fs": {
        "all": false,
        "readFile": true,
        "writeFile": true,
        "createDir": true,
        "scope": ["$APPDATA/*", "$APPDATA/**"]
      },
      "path": {
        "all": true
      },
      "dialog": {
        "all": true
      }
    },
    "windows": [
      {
        "label": "main",
        "title": "SmartTODO",
        "width": 1200,
        "height": 800,
        "minWidth": 800,
        "minHeight": 600,
        "resizable": true,
        "fullscreen": false,
        "center": true
      }
    ],
    "security": {
      "csp": null
    }
  }
}
```

**多窗口配置（快捷弹窗）**
```rust
// src-tauri/src/main.rs
use tauri::{Manager, Window, WindowBuilder, WindowUrl};

// 创建快捷弹窗
fn create_mini_window(app: &tauri::AppHandle) -> tauri::Result<Window> {
    let window = WindowBuilder::new(
        app,
        "mini",
        WindowUrl::App("mini".into())
    )
    .title("Quick Input")
    .inner_size(300.0, 400.0)
    .decorations(false)  // 无边框
    .transparent(true)   // 透明背景
    .always_on_top(true) // 始终置顶
    .skip_taskbar(true)  // 不显示在任务栏
    .resizable(false)
    .visible(false)      // 初始隐藏
    .build()?;
    
    Ok(window)
}

// 注册全局快捷键
use tauri::GlobalShortcutManager;

fn register_shortcuts(app: &tauri::AppHandle) {
    let app_handle = app.clone();
    app.global_shortcut_manager()
        .register("CmdOrCtrl+Shift+Space", move || {
            if let Some(window) = app_handle.get_window("mini") {
                if window.is_visible().unwrap_or(false) {
                    window.hide().unwrap();
                } else {
                    // 获取鼠标位置并显示窗口
                    window.show().unwrap();
                    window.set_focus().unwrap();
                }
            }
        })
        .unwrap();
}
  }
}
```

**pi_agent_rust 集成方式**
```toml
# Cargo.toml
[dependencies]
# 方式 1: 作为 Git 依赖
pi_agent_rust = { git = "https://github.com/Dicklesworthstone/pi_agent_rust", branch = "main" }

# 方式 2: 作为本地依赖（开发时）
# pi_agent_rust = { path = "../pi_agent_rust" }
```

**配置加密存储**
- API Key 使用 Tauri 的 keyring 插件加密存储
- 敏感配置不直接存储在 SQLite 中

---

### 第二阶段：笔记和知识库

#### 目标
- 实现富文本笔记编辑
- 实现文件夹和标签管理
- 实现双向链接
- 实现全文搜索

#### 任务清单
- [ ] 集成富文本编辑器（TipTap 或 Lexical）
- [ ] 实现笔记 CRUD 操作
- [ ] 实现文件夹树形结构
- [ ] 实现标签系统
- [ ] 实现双向链接解析和显示
- [ ] 实现全文搜索（SQLite FTS5）
- [ ] 实现笔记导入导出（Markdown）

---

### 第三阶段：智能 TODO 系统

#### 目标
- 实现任务管理
- 集成 AI 自动生成任务
- 实现优先级智能排序
- 实现任务与笔记关联

#### 任务清单
- [x] 实现任务 CRUD 操作
- [x] 实现任务状态管理
- [ ] 实现 AI 任务生成
  - 基于用户输入生成任务列表
  - AI 自动判断优先级
  - AI 自动设置截止日期建议
- [ ] 实现任务看板视图
- [ ] 实现任务日历视图
- [ ] 实现任务提醒

---

### 第四阶段：事件库和时间线

#### 目标
- 实现事件记录
- 实现截图快速记录
- 实现时间线视图
- 实现快捷键支持

#### 任务清单
- [ ] 实现事件 CRUD 操作
- [ ] 实现截图捕获和存储
- [ ] 实现全局快捷键
- [ ] 实现时间线视图
- [ ] 实现事件搜索和过滤
- [ ] 实现事件导出

---

### 第五阶段：定时任务系统

#### 目标
- 实现定时任务调度
- 实现脚本工作空间
- 实现权限控制
- 实现任务日志

#### 任务清单
- [ ] 实现 Cron 调度器
- [ ] 实现脚本执行器
- [ ] 实现工作空间沙箱
- [ ] 实现权限白名单
- [ ] 实现任务日志记录
- [ ] 实现任务监控和告警
- [ ] 实现预设任务模板
  - 代码仓库统计
  - 个人信息更新
  - 数据备份

---

### 第六阶段：个人信息和分析

#### 目标
- 实现个人信息管理
- 实现效率分析
- 实现数据可视化
- 实现 AI 洞察

#### 任务清单
- [ ] 实现个人信息录入和管理
- [ ] 实现效率数据收集
- [ ] 实现数据可视化图表
- [ ] 实现 AI 分析和建议
- [ ] 实现周报/月报生成

---

### 第七阶段：高级功能

#### 目标
- 实现数据同步
- 实现插件系统
- 实现主题定制
- 实现快捷操作

#### 任务清单
- [ ] 实现数据导入导出
- [ ] 实现云同步（可选）
- [ ] 实现插件系统
- [ ] 实现主题编辑器
- [ ] 实现命令面板（Cmd+K）
- [ ] 实现全局搜索

---

## 技术难点和解决方案

### 1. pi_agent_rust 集成

**挑战**：
- pi_agent_rust 是一个 CLI 工具，需要适配到 Tauri 应用中
- 需要处理流式响应
- 需要管理多个并发 Session

**解决方案**：
- 将 pi_agent_rust 作为 Rust 库依赖集成
- 使用 Tauri Event 系统传递流式数据到前端
- 使用 Tokio 管理异步任务和并发 Session
- 封装 Agent API 为 Tauri 命令

### 2. 富文本编辑器性能

**挑战**：
- 大文档编辑性能
- 实时协作（未来）
- 双向链接解析

**解决方案**：
- 使用虚拟滚动优化长文档
- 使用 Web Worker 处理解析任务
- 实现增量更新和懒加载

### 3. 定时任务安全性

**挑战**：
- 脚本执行权限控制
- 防止恶意脚本
- 资源限制

**解决方案**：
- 实现沙箱环境
- 白名单机制
- 资源配额限制（CPU、内存、磁盘）
- 审计日志

### 4. 数据安全和隐私

**挑战**：
- API Key 安全存储
- 本地数据加密
- 敏感信息保护

**解决方案**：
- 使用系统 Keychain 存储 API Key
- SQLite 数据库加密（SQLCipher）
- 敏感字段单独加密
- 不上传用户数据到云端（除非用户主动选择）

---

## 开发规范

### 代码风格
- Rust: 遵循 `rustfmt` 和 `clippy` 规范
- TypeScript: 使用 ESLint + Prettier
- 提交信息: 遵循 Conventional Commits

### 测试策略
- 单元测试: Rust 使用 `cargo test`，TypeScript 使用 Vitest
- 集成测试: Tauri 提供的测试框架
- E2E 测试: Playwright（后期）

### 性能目标
- 应用启动时间: < 2 秒
- 数据库查询: < 100ms（P95）
- AI 响应首字节: < 1 秒
- 内存占用: < 200MB（空闲）

---

## 里程碑

| 阶段 | 目标 | 预计时间 |
|------|------|----------|
| 第一阶段 | 基础框架 + AI 对话 | 2 周 |
| 第二阶段 | 笔记和知识库 | 2 周 |
| 第三阶段 | 智能 TODO | 1 周 |
| 第四阶段 | 事件库 | 1 周 |
| 第五阶段 | 定时任务 | 1 周 |
| 第六阶段 | 个人分析 | 1 周 |
| 第七阶段 | 高级功能 | 2 周 |

---

## 参考资源

- [Tauri 官方文档](https://tauri.app/)
- [Tauri 多窗口指南](https://tauri.app/v1/guides/features/multiwindow/)
- [Tauri 全局快捷键](https://tauri.app/v1/guides/features/global-shortcut/)
- [Next.js 官方文档](https://nextjs.org/)
- [pi_agent_rust GitHub](https://github.com/Dicklesworthstone/pi_agent_rust)
- [TipTap 文档](https://tiptap.dev/)
- [Lexical 文档](https://lexical.dev/)
- [GSAP 文档](https://greensock.com/gsap/)
- [Lottie 文档](https://airbnb.io/lottie/)
- [react-hotkeys-hook](https://github.com/JohannesKlauss/react-hotkeys-hook)
- [SQLite FTS5](https://www.sqlite.org/fts5.html)

---

## 附录

### 配置文件示例

```json
{
  "version": "0.1.0",
  "ai_providers": [
    {
      "id": "anthropic",
      "name": "Anthropic",
      "base_url": "https://api.anthropic.com",
      "api_key": "sk-ant-...",
      "default_model": "claude-3-5-sonnet-20241022",
      "enabled": true
    },
    {
      "id": "openai",
      "name": "OpenAI",
      "base_url": "https://api.openai.com/v1",
      "api_key": "sk-...",
      "default_model": "gpt-4",
      "enabled": true
    },
    {
      "id": "ollama",
      "name": "Ollama (Local)",
      "base_url": "http://localhost:11434",
      "api_key": "",
      "default_model": "llama2",
      "enabled": true
    }
  ],
  "default_provider": "anthropic",
  "theme": "dark",
  "language": "zh-CN",
  "data_directory": "~/Library/Application Support/SmartTODO"
}
```

### Session 数据格式

```json
{
  "id": "550e8400-e29b-41d4-a716-446655440000",
  "title": "项目架构讨论",
  "provider": "anthropic",
  "model": "claude-3-5-sonnet-20241022",
  "created_at": "2024-03-11T10:30:00Z",
  "updated_at": "2024-03-11T11:45:00Z",
  "context_size": 15000,
  "messages": [
    {
      "id": 1,
      "role": "user",
      "content": "帮我设计一个笔记应用的架构",
      "tokens": 12,
      "created_at": "2024-03-11T10:30:00Z"
    },
    {
      "id": 2,
      "role": "assistant",
      "content": "我建议使用以下架构...",
      "tokens": 450,
      "created_at": "2024-03-11T10:30:15Z"
    }
  ]
}
```

---

**文档版本**: v1.1  
**最后更新**: 2024-03-11  
**维护者**: Kirin Au

---

## 附录 B：快捷弹窗技术实现

### 窗口配置

**tauri.conf.json 多窗口配置**：
```json
{
  "tauri": {
    "windows": [
      {
        "label": "main",
        "title": "SmartTODO",
        "url": "/",
        "width": 1200,
        "height": 800,
        "center": true,
        "resizable": true
      },
      {
        "label": "mini",
        "title": "Quick Input",
        "url": "/mini",
        "width": 300,
        "height": 400,
        "center": true,
        "resizable": false,
        "decorations": false,
        "transparent": true,
        "alwaysOnTop": true,
        "skipTaskbar": true,
        "visible": false,
        "focus": false
      }
    ]
  }
}
```

### Rust 窗口管理

**src-tauri/src/commands/window.rs**：
```rust
use tauri::{Manager, Window, AppHandle};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct WindowPosition {
    pub x: i32,
    pub y: i32,
}

#[tauri::command]
pub async fn toggle_mini_window(app: AppHandle) -> Result<bool, String> {
    if let Some(window) = app.get_window("mini") {
        let is_visible = window.is_visible()
            .map_err(|e| e.to_string())?;
        
        if is_visible {
            window.hide().map_err(|e| e.to_string())?;
            Ok(false)
        } else {
            // 获取鼠标位置
            let cursor_pos = get_cursor_position()?;
            
            // 设置窗口位置（鼠标附近）
            window.set_position(tauri::Position::Physical(
                tauri::PhysicalPosition {
                    x: cursor_pos.x - 150, // 窗口宽度的一半
                    y: cursor_pos.y - 200, // 窗口高度的一半
                }
            )).map_err(|e| e.to_string())?;
            
            window.show().map_err(|e| e.to_string())?;
            window.set_focus().map_err(|e| e.to_string())?;
            Ok(true)
        }
    } else {
        Err("Mini window not found".to_string())
    }
}

#[tauri::command]
pub async fn hide_mini_window(app: AppHandle) -> Result<(), String> {
    if let Some(window) = app.get_window("mini") {
        window.hide().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg(target_os = "macos")]
fn get_cursor_position() -> Result<WindowPosition, String> {
    use cocoa::appkit::NSEvent;
    use cocoa::foundation::NSPoint;
    
    unsafe {
        let pos = NSEvent::mouseLocation();
        Ok(WindowPosition {
            x: pos.x as i32,
            y: pos.y as i32,
        })
    }
}

#[cfg(not(target_os = "macos"))]
fn get_cursor_position() -> Result<WindowPosition, String> {
    // 其他平台的实现
    Ok(WindowPosition { x: 0, y: 0 })
}
```

### 全局快捷键注册

**src-tauri/src/main.rs**：
```rust
use tauri::{GlobalShortcutManager, Manager};

fn setup_global_shortcuts(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    let app_handle = app.handle();
    
    // 注册快捷弹窗快捷键
    app.global_shortcut_manager()
        .register("CmdOrCtrl+Shift+Space", move || {
            let app = app_handle.clone();
            tauri::async_runtime::spawn(async move {
                if let Err(e) = toggle_mini_window(app).await {
                    eprintln!("Failed to toggle mini window: {}", e);
                }
            });
        })?;
    
    // 注册快速截图快捷键
    let app_handle2 = app.handle();
    app.global_shortcut_manager()
        .register("CmdOrCtrl+Shift+S", move || {
            let app = app_handle2.clone();
            tauri::async_runtime::spawn(async move {
                // 触发截图功能
                if let Some(window) = app.get_window("main") {
                    window.emit("quick-screenshot", ()).ok();
                }
            });
        })?;
    
    Ok(())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            setup_global_shortcuts(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            toggle_mini_window,
            hide_mini_window,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

### Next.js 快捷弹窗页面

**src/app/mini/page.tsx**：
```tsx
'use client';

import { useState, useEffect, useRef } from 'react';
import { invoke } from '@tauri-apps/api/tauri';
import { appWindow } from '@tauri-apps/api/window';
import { gsap } from 'gsap';

export default function MiniWindow() {
  const [input, setInput] = useState('');
  const [mode, setMode] = useState<'note' | 'task' | 'ai'>('note');
  const containerRef = useRef<HTMLDivElement>(null);

  useEffect(() => {
    // 窗口显示动画
    if (containerRef.current) {
      gsap.from(containerRef.current, {
        scale: 0.8,
        opacity: 0,
        duration: 0.2,
        ease: 'back.out(1.7)',
      });
    }

    // 监听失去焦点事件
    const unlisten = appWindow.onFocusChanged(({ payload: focused }) => {
      if (!focused) {
        // 延迟隐藏，给用户时间点击窗口内的元素
        setTimeout(() => {
          invoke('hide_mini_window');
        }, 200);
      }
    });

    return () => {
      unlisten.then(fn => fn());
    };
  }, []);

  const handleSubmit = async (e: React.FormEvent) => {
    e.preventDefault();
    
    if (!input.trim()) return;

    try {
      switch (mode) {
        case 'note':
          await invoke('create_quick_note', { content: input });
          break;
        case 'task':
          await invoke('create_quick_task', { title: input });
          break;
        case 'ai':
          await invoke('send_quick_message', { message: input });
          break;
      }
      
      setInput('');
      await invoke('hide_mini_window');
    } catch (error) {
      console.error('Failed to submit:', error);
    }
  };

  const handleEscape = (e: React.KeyboardEvent) => {
    if (e.key === 'Escape') {
      invoke('hide_mini_window');
    }
  };

  return (
    <div 
      ref={containerRef}
      className="w-full h-full bg-white/90 dark:bg-gray-900/90 backdrop-blur-xl rounded-2xl shadow-2xl p-4 flex flex-col"
      onKeyDown={handleEscape}
    >
      {/* 模式切换 */}
      <div className="flex gap-2 mb-4">
        <button
          onClick={() => setMode('note')}
          className={`px-3 py-1 rounded-lg text-sm transition-all ${
            mode === 'note' 
              ? 'bg-blue-500 text-white' 
              : 'bg-gray-200 dark:bg-gray-700'
          }`}
        >
          笔记
        </button>
        <button
          onClick={() => setMode('task')}
          className={`px-3 py-1 rounded-lg text-sm transition-all ${
            mode === 'task' 
              ? 'bg-blue-500 text-white' 
              : 'bg-gray-200 dark:bg-gray-700'
          }`}
        >
          任务
        </button>
        <button
          onClick={() => setMode('ai')}
          className={`px-3 py-1 rounded-lg text-sm transition-all ${
            mode === 'ai' 
              ? 'bg-blue-500 text-white' 
              : 'bg-gray-200 dark:bg-gray-700'
          }`}
        >
          AI
        </button>
      </div>

      {/* 输入区域 */}
      <form onSubmit={handleSubmit} className="flex-1 flex flex-col">
        <textarea
          value={input}
          onChange={(e) => setInput(e.target.value)}
          placeholder={
            mode === 'note' ? '快速记录笔记...' :
            mode === 'task' ? '快速创建任务...' :
            '快速 AI 对话...'
          }
          className="flex-1 w-full p-3 bg-transparent border-none outline-none resize-none text-gray-900 dark:text-gray-100"
          autoFocus
        />
        
        <div className="flex justify-between items-center mt-2">
          <span className="text-xs text-gray-500">
            Esc 关闭 · Enter 提交
          </span>
          <button
            type="submit"
            className="px-4 py-2 bg-blue-500 text-white rounded-lg hover:bg-blue-600 transition-colors"
          >
            提交
          </button>
        </div>
      </form>
    </div>
  );
}
```

### 快捷键配置管理

**数据库表**：
```sql
CREATE TABLE shortcuts (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT UNIQUE NOT NULL,
    key_combination TEXT NOT NULL,
    action TEXT NOT NULL,
    enabled BOOLEAN DEFAULT 1,
    created_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP DEFAULT CURRENT_TIMESTAMP
);

-- 默认快捷键
INSERT INTO shortcuts (name, key_combination, action) VALUES
('toggle_mini_window', 'CmdOrCtrl+Shift+Space', 'toggle_mini_window'),
('quick_screenshot', 'CmdOrCtrl+Shift+S', 'quick_screenshot'),
('quick_ai_chat', 'CmdOrCtrl+Shift+A', 'quick_ai_chat');
```

### 使用示例

1. **用户按下 Cmd+Shift+Space**
2. **系统触发全局快捷键**
3. **Rust 后端获取鼠标位置**
4. **在鼠标附近显示快捷弹窗**
5. **用户输入内容并提交**
6. **窗口自动隐藏**

### 注意事项

- macOS 需要在系统设置中授予辅助功能权限
- 快捷键冲突检测和提示
- 窗口位置需要考虑屏幕边界
- 支持多显示器场景
- 失去焦点的延迟隐藏避免误触

---

**文档版本**: v1.1  
**最后更新**: 2024-03-11  
**维护者**: Kirin Au
