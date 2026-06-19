# OpenCode Tauri Desktop

这是一个将 OpenCode Electron 桌面应用迁移到 Tauri 的实验性项目。

## 🎯 目标

- 体积: 120MB → <10MB (↓95%)
- 内存: 200-500MB → <100MB (↓75%)
- CPU: 降低 50%+
- 启动速度: 2-5s → <1s (↑3x)

## 📁 项目结构

```
tauri-desktop/
├── src-tauri/          # Rust 后端
│   ├── src/
│   │   └── main.rs     # Tauri 主入口
│   ├── Cargo.toml      # Rust 依赖
│   ├── tauri.conf.json # Tauri 配置
│   └── build.rs        # 构建脚本
├── src/                # SolidJS 前端
│   ├── App.tsx         # 主组件
│   └── main.tsx        # 入口文件
├── index.html          # HTML 模板
├── vite.config.ts      # Vite 配置
└── package.json        # Node 依赖
```

## 🚀 开发

### 前置要求

- Node.js >= 18
- Rust >= 1.70
- Bun (推荐) 或 npm

### 安装依赖

```bash
bun install
```

### 开发模式

```bash
bun tauri dev
```

### 构建生产版本

```bash
bun tauri build
```

## 📋 待办事项

### ✅ 已完成

- [x] 创建 Tauri 项目结构
- [x] 配置基本 Rust 后端
- [x] 设置 SolidJS 前端
- [x] 实现基础 Tauri Commands

### ⏳ 进行中

- [ ] 迁移文件选择器功能
- [ ] 迁移 Store 持久化存储
- [ ] 集成 OpenCode Server (WASM)

### 🔜 计划中

- [ ] 实现终端模拟器 (portable-pty)
- [ ] 迁移自动更新功能
- [ ] 迁移菜单系统
- [ ] WSL 支持 (Windows)
- [ ] 性能测试和优化

## 🔧 技术栈

**前端:**
- SolidJS 1.9
- Vite 6

**后端:**
- Rust
- Tauri 2
- portable-pty (终端)
- tokio (异步运行时)

## 📝 迁移指南

详细的迁移计划请参考: `../../opencode-tauri-migration-plan.md`

## ⚠️ 注意事项

这是一个实验性项目,目前处于早期开发阶段。
不建议在生产环境中使用。

## 📄 许可证

MIT
