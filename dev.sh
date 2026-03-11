#!/bin/bash

# SmartTODO 开发环境启动脚本

set -e

echo "🚀 SmartTODO 启动中..."

# 检查 Rust
if ! command -v cargo &> /dev/null; then
    echo "❌ 未找到 Cargo，请先安装 Rust:"
    echo "   curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
    exit 1
fi

# 检查 Node.js
if ! command -v node &> /dev/null; then
    echo "❌ 未找到 Node.js，请先安装:"
    echo "   brew install node"
    exit 1
fi

# 检查前端依赖
if [ ! -d "frontend/node_modules" ]; then
    echo "📦 安装前端依赖..."
    cd frontend
    npm install
    cd ..
fi

# 启动 Tauri 开发模式
echo "✅ 启动 Tauri 开发服务器..."
cd src-tauri
cargo tauri dev
