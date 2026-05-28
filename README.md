# 账号管理 (Account Management)

一个基于 [Tauri v2](https://v2.tauri.app/) 和 [SvelteKit](https://kit.svelte.dev/) 构建的现代化、轻量级本地账号密码管理桌面应用程序。

## 📸 界面预览

![alt text](assets/image.png)
![alt text](assets/image-1.png)

## ✨ 核心功能

结合现代桌面开发技术，本项目提供了以下实用且强大的账号管理体验：

- **基础数据管理**：支持记录平台名称、账号、密码、辅助邮箱及自定义备注。
- **内置 2FA/TOTP 验证器**：原生支持 Base32 密钥，在详情页直接生成动态两步验证码（带实时进度条倒计时），省去打开手机 Authenticator 的麻烦。
- **便捷的一键复制**：针对账号、密码、邮箱、2FA 验证码等所有核心字段，提供了一键复制功能（带状态反馈），极大提升日常使用效率。
- **隐私保护模式**：面板支持一键切换“隐私模式”，随时将密码等敏感信息隐藏为 `••••••••`，防窥视更安全。
- **高效的分类与检索**：
  - 支持自定义建立侧边栏分类，将不同用途的账号分组管理。
  - 自动匹配主流平台图标（Brand Icons），视觉查找更直观。
  - 全局搜索支持（快捷键 `Ctrl + K`），并提供按时间或名称一键排序。
- **纯本地极高安全性**：采用 Rust (Tauri) 作为后端，所有数据序列化后仅离线保存在您的本地磁盘中，0 云端请求，确保绝对的隐私安全。

## 🛠️ 技术栈

- **前端**: Svelte 5 (Runes 语法), SvelteKit, TypeScript, Vite, PicoCSS, Lucide 图标库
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

## 🤝 参与贡献

欢迎任何人参与优化和完善这个项目！你可以通过以下方式来贡献：

1. 提交 **Issue** 报告 bug 或提出新功能的建议。
2. Fork 这个仓库，在你的分支上修改代码，然后提交 **Pull Request (PR)**。

对于重大更改，建议先开个 Issue 讨论一下你想改变的内容。

## 📄 开源协议

MIT License
