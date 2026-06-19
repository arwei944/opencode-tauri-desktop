# OpenCode Tauri Desktop - GitHub Actions 构建指南

## 📦 项目地址

https://github.com/arwei944/opencode-tauri-desktop

## ✅ 已完成的工作

1. ✅ 创建 Tauri 项目结构
2. ✅ 配置 GitHub Actions 工作流
3. ✅ 推送代码到 GitHub
4. ✅ 前端测试通过 (Vite + SolidJS)

## 🚀 如何触发构建

### 方法 1: 通过网页界面 (推荐)

1. 访问: https://github.com/arwei944/opencode-tauri-desktop/actions

2. 如果是首次使用,点击 **"I understand my workflows, go ahead and enable them"**

3. 点击左侧的 **"Build Tauri App"** 工作流

4. 点击右上角的 **"Run workflow"** 按钮

5. 选择平台:
   - **Platform**: `windows-latest` (Windows)
   - 或 `macos-latest` (macOS)

6. 点击绿色的 **"Run workflow"** 按钮

7. 等待构建完成 (约 10-15 分钟)

8. 构建完成后,在 **Artifacts** 部分下载:
   - Windows: `opencode-tauri-windows.zip` (包含 .msi)
   - macOS: `opencode-tauri-macos.zip` (包含 .dmg)

### 方法 2: 通过 GitHub CLI

```bash
# 克隆仓库
git clone https://github.com/arwei944/opencode-tauri-desktop.git
cd opencode-tauri-desktop

# 触发构建
gh workflow run "Build Tauri App" -f platform="windows-latest"

# 查看构建状态
gh run list

# 下载产物 (构建完成后)
gh run download --dir ./artifacts
```

## 📊 预期结果

### 构建产物

| 平台 | 文件格式 | 预期大小 |
|------|---------|---------|
| Windows | .msi | 5-10 MB |
| macOS | .dmg | 5-10 MB |

### 性能对比

| 指标 | Electron (官方) | Tauri (预期) | 改进 |
|------|----------------|--------------|------|
| 安装包体积 | ~120 MB | ~5-10 MB | ↓ 90-95% |
| 内存占用 | 200-500 MB | 50-100 MB | ↓ 75% |
| CPU 占用 | 高 | 低 | ↓ 50%+ |
| 启动速度 | 2-5s | <1s | ↑ 3x |

## 🔧 工作流配置

工作流文件位于: `.github/workflows/build.yml`

主要步骤:
1. Checkout 代码
2. 安装 Node.js 22
3. 安装 Rust
4. 安装 npm 依赖
5. 运行 `npm run tauri build`
6. 上传构建产物

## ⚠️ 注意事项

- 首次构建需要下载所有依赖,可能需要 10-15 分钟
- 后续构建会利用缓存,速度更快 (约 5-8 分钟)
- 构建产物保留 7 天
- 需要 GitHub Actions 配额 (免费用户每月 2000 分钟)

## 🐛 故障排查

### 工作流未显示

如果 Actions 页面看不到工作流:
1. 确认 `.github/workflows/build.yml` 文件存在
2. 检查 YAML 语法是否正确
3. 刷新页面或等待几分钟

### 构建失败

常见原因:
1. Rust 编译错误 - 检查代码
2. 依赖安装失败 - 检查网络连接
3. 内存不足 - 尝试 self-hosted runner

## 📝 下一步

构建成功后:
1. 下载 .msi/.dmg 文件
2. 安装并测试应用
3. 验证功能是否正常
4. 继续开发更多功能

---

*最后更新: 2026-06-19*
