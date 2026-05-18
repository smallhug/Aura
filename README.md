# Aura - 灵动岛风格翻译工具

一款采用灵动岛风格设计的桌面级翻译工具，提供丝滑的用户体验和高效的翻译能力。

## ✨ 特性

- 🎨 **灵动岛设计** - 采用悬浮窗口
- 🌐 **智能翻译** - 基于 Bing 翻译引擎，支持多种语言互译
- 📋 **剪贴板监听** - 自动检测剪贴板变化并进行翻译
- 🖼️ **截图翻译** - 支持截图识别和翻译
- ⚡ **高性能** - Rust 后端提供极速响应
- 🎯 **丝滑动画** - 使用 Framer Motion 实现流畅过渡效果
- 💾 **翻译缓存** - 智能缓存机制，避免重复请求

## 🛠️ 技术栈

| 组件 | 技术 | 说明 |
|------|------|------|
| 桌面壳 | Tauri | 轻量级跨平台桌面应用框架 |
| 前端框架 | React 19 | 用户界面构建 |
| 状态管理 | Zustand | 轻量级状态管理 |
| 动画引擎 | Framer Motion | 流畅的动画效果 |
| 样式方案 | Tailwind CSS | 原子化 CSS |
| 后端语言 | Rust | 高性能业务逻辑 |
| 翻译引擎 | Bing Translator | 免费翻译 API |

## 📁 项目结构

```
Aura/
├── src/                    # React 前端
│   ├── components/         # UI 组件
│   │   └── Island/         # 灵动岛组件
│   ├── services/           # IPC 服务封装
│   ├── store/              # Zustand 状态管理
│   └── App.tsx             # 主应用入口
├── src-tauri/              # Rust 后端
│   ├── commands/           # IPC 命令定义
│   │   ├── translate.rs    # 翻译命令
│   │   ├── clipboard.rs    # 剪贴板命令
│   │   ├── config.rs       # 配置命令
│   │   └── window.rs       # 窗口命令
│   ├── services/           # 核心服务
│   │   ├── translator.rs   # 翻译服务
│   │   ├── cache.rs        # 缓存服务
│   │   └── text_splitter.rs # 文本分割
│   └── lib.rs              # Tauri 入口
└── docs/                   # 文档目录
```

## 🚀 快速开始

### 前置要求

- Node.js >= 20.x
- Rust >= 1.75
- npm 或 yarn

### 安装依赖

```bash
npm install
```

### 开发模式

```bash
npm run tauri dev
```

### 构建生产版本

```bash
npm run tauri build
```

## 🎮 使用说明

### 基础操作

1. **显示翻译窗口** - 鼠标悬停在灵动岛上，点击右侧翻译按钮
2. **截图翻译** - 鼠标悬停在灵动岛上，点击左侧截图按钮
3. **设置** - 右键点击系统托盘图标，选择"设置"
4. **关于** - 右键点击系统托盘图标，选择"关于"

### 快捷键

- 悬停灵动岛 → 展开显示功能按钮
- 拖拽灵动岛 → 移动窗口位置

## ⚙️ 配置选项

### 外观设置
- 背景颜色自定义
- 背景透明度调节
- 背景图片支持

### 翻译设置
- 目标语言选择
- 自动检测源语言
- 翻译缓存管理

### 系统设置
- 开机自启动
- 窗口位置记忆

## 📝 开发指南

### 添加新命令

在 `src-tauri/src/commands/` 目录下创建新的命令文件，然后在 `lib.rs` 中注册。

### 添加新组件

在 `src/components/` 目录下创建新组件，使用 Framer Motion 实现动画效果。

## 📄 许可证

MIT License

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

---

Made with ❤️ using Tauri + React + Rust