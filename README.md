# 账号管理 (Account Management)

一个基于 [Tauri v2](https://v2.tauri.app/) 和 [SvelteKit](https://kit.svelte.dev/) 构建的现代化、轻量级本地账号密码管理桌面应用程序。

## ✨ 主要功能

- **本地存储**：所有的账号和分类数据都安全地存储在您的本地电脑上，不会上传到任何云端。
- **分类管理**：轻松对不同类型的账号进行分组和整理。
- **安全高效**：采用 Rust 作为后端，兼顾极致的性能与安全性。
- **自定义数据目录**：支持自定义数据存放路径，方便您使用第三方工具（如 LanSync、网盘等）进行备份和同步。

## 🛠️ 技术栈

- **前端**: Svelte 5, SvelteKit, TypeScript, Vite, PicoCSS, Lucide 图标库
- **后端**: Tauri v2, Rust (Edition 2021), Serde 序列化

## 🚀 快速开始

### 环境准备

在开始之前，请确保您的电脑已安装相关开发环境（Node.js, Rust 等）。具体请参考 [Tauri 环境准备指南](https://v2.tauri.app/zh-cn/start/prerequisites/)。

### 安装与运行

1. 克隆项目到本地:
   ```bash
   git clone <您的仓库地址>
   cd AccountManagement
   ```

2. 安装前端依赖:
   ```bash
   npm install
   ```

3. 启动开发模式:
   ```bash
   npm run tauri dev
   ```

4. 构建正式版本:
   ```bash
   npm run tauri build
   ```

## 📄 开源协议

MIT License
