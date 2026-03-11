# SmartTODO

基于 Tauri + Next.js + pi_agent_rust 的 AI 驱动个人效率管理系统

## 技术栈

- **前端**: Next.js 14 (App Router) + TypeScript + Tailwind CSS
- **后端**: Tauri 2.0 + Rust
- **AI Agent**: pi_agent_rust (高性能 Rust AI Agent)
- **数据库**: SQLite (配置和会话管理)

## 功能特性

### 已完成 (Phase 1)

- ✅ Tauri + Next.js 基础框架
- ✅ SQLite 数据库（配置表、会话表、消息表）
- ✅ AI 配置管理（base_url、model、api_key 持久化）
- ✅ AI Session 管理（创建、加载、列表）
- ✅ 集成 pi_agent_rust SDK
- ✅ 对话功能（支持上下文）
- ✅ 设置页面（配置 API）
- ✅ 聊天界面（消息列表、输入、发送）

## 项目结构

```
SmartTODO/
├── frontend/                 # Next.js 前端
│   ├── app/
│   │   ├── chat/            # 聊天页面
│   │   ├── settings/        # 设置页面
│   │   ├── layout.tsx
│   │   └── page.tsx
│   ├── components/          # React 组件
│   ├── lib/                 # 工具函数
│   └── package.json
│
├── src-tauri/               # Tauri 后端
│   ├── src/
│   │   ├── database.rs      # SQLite 数据库模块
│   │   └── main.rs          # 主程序 + Tauri 命令
│   ├── Cargo.toml
│   └── tauri.conf.json
│
└── PROJECT_PLAN.md          # 完整项目规划
```

## 安装依赖

### 1. 安装 Rust

```bash
# 安装 Rust (需要 nightly 版本)
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup install nightly
rustup default nightly
```

### 2. 安装 Node.js

```bash
# 使用 Homebrew (macOS)
brew install node

# 或者从官网下载
# https://nodejs.org/
```

### 3. 安装前端依赖

```bash
cd frontend
npm install
```

## 运行项目

### 方式 1: 使用启动脚本（推荐）

```bash
./dev.sh
```

### 方式 2: 手动启动

```bash
cd src-tauri
cargo tauri dev
```

这会同时启动：
- Next.js 开发服务器 (http://localhost:3000) - **支持热重载**
- Tauri 应用窗口

### 方式 3: VS Code 调试模式

1. 安装推荐的扩展（打开项目时会提示）：
   - Tauri
   - rust-analyzer
   - CodeLLDB
   - ESLint
   - Prettier
   - Tailwind CSS IntelliSense

2. 按 `F5` 或点击"运行和调试"
3. 选择 "Tauri Development Debug"

**开发体验特性：**
- ✅ **前端热重载**: 修改 React/TypeScript 代码自动刷新
- ✅ **Rust 热重载**: 修改 Rust 代码后自动重新编译
- ✅ **开发者工具**: 右键点击应用 → "检查元素"（类似 Chrome DevTools）
- ✅ **断点调试**: 在 VS Code 中设置断点调试 Rust 代码
- ✅ **控制台日志**: Rust 的 `println!` 输出到终端

### 开发者工具快捷键

在应用窗口中：
- **打开 DevTools**: `Cmd+Option+I` (macOS) / `Ctrl+Shift+I` (Windows/Linux)
- **刷新页面**: `Cmd+R` (macOS) / `Ctrl+R` (Windows/Linux)
- **强制刷新**: `Cmd+Shift+R` (macOS) / `Ctrl+Shift+R` (Windows/Linux)

### 构建生产版本

```bash
cd src-tauri
cargo tauri build
```

构建完成后，应用程序位于 `src-tauri/target/release/bundle/`

## 使用说明

### 1. 配置 API

首次运行时，点击左下角"设置"按钮，配置：

- **Base URL**: OpenAI 兼容的 API 地址
  - OpenAI: `https://api.openai.com/v1`
  - 其他兼容服务: 根据服务商提供的地址
  
- **模型**: 使用的模型名称
  - 例如: `gpt-4`, `gpt-3.5-turbo`
  
- **API Key**: 你的 API 密钥
  - 格式: `sk-...`

### 2. 开始对话

配置完成后，返回聊天页面：

1. 点击"+ 新对话"创建会话
2. 在输入框输入消息
3. 按 Enter 发送（Shift+Enter 换行）
4. AI 会基于 pi_agent_rust 进行响应

### 3. 会话管理

- 左侧边栏显示所有会话
- 点击会话可切换
- 会话自动保存到 SQLite 数据库
- 支持完整的对话上下文

## pi_agent_rust 集成

本项目集成了 [pi_agent_rust](https://github.com/Dicklesworthstone/pi_agent_rust)，这是一个高性能的 Rust AI Agent，提供：

- **零 unsafe 代码**
- **内置工具系统** (read, write, edit, bash, grep, find, ls)
- **流式响应支持**
- **会话管理**
- **扩展系统** (QuickJS runtime)

### 当前集成方式

- 使用 `pi_agent_rust` 的 SDK 模式
- 通过 `AgentSessionHandle` 管理会话
- 支持流式事件回调
- 自定义会话持久化（使用我们自己的 SQLite）

## 数据存储

应用数据存储在：

```
~/Library/Application Support/com.stellaflux.smarttodo/
└── smarttodo.db    # SQLite 数据库
```

数据库包含：
- `app_config`: API 配置
- `chat_sessions`: 会话列表
- `chat_messages`: 消息历史

## 开发计划

### Phase 2 (下一步)
- [ ] 流式响应显示（实时显示 AI 输出）
- [ ] 会话标题自动生成
- [ ] 消息编辑和重新生成
- [ ] 导出对话（Markdown/HTML）

### Phase 3
- [ ] 全局快捷键弹窗（Cmd+Shift+Space）
- [ ] 多窗口支持
- [ ] 知识库管理
- [ ] 文件附件支持

### Phase 4
- [ ] TODO 系统（AI 优先级排序）
- [ ] 事件时间线
- [ ] 截图捕获
- [ ] 定时任务

## 故障排除

### Cargo 命令找不到

```bash
# 确保 Rust 已安装
rustup --version

# 如果没有，重新安装
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
```

### 编译错误

```bash
# 清理并重新构建
cd src-tauri
cargo clean
cargo build
```

### 前端依赖问题

```bash
cd frontend
rm -rf node_modules package-lock.json
npm install
```

## 许可证

MIT License

## 致谢

- [pi_agent_rust](https://github.com/Dicklesworthstone/pi_agent_rust) - 高性能 AI Agent
- [Tauri](https://tauri.app/) - 跨平台桌面应用框架
- [Next.js](https://nextjs.org/) - React 框架
