# WITRN K2 Tool — GitHub 编译与项目结构指南

## 1. 源码分离（main 文件夹）

项目源码不包含依赖项，直接提交以下文件/目录到 GitHub 即可（`node_modules/`、`target/`、`dist/` 已在 `.gitignore` 中排除）：

```
k2-tool/
├── .github/
│   └── workflows/
│       └── build-windows.yml   ← GitHub Actions 编译脚本
├── .gitignore
├── index.html
├── package.json
├── package-lock.json
├── tsconfig.json
├── tsconfig.node.json
├── vite.config.ts
├── public/                     ← 静态资源
├── src/                        ← Vue 前端源码
│   ├── App.vue
│   ├── assets/
│   ├── components/
│   ├── composables/
│   ├── stores/
│   ├── types/
│   ├── utils/
│   └── views/
└── src-tauri/                  ← Rust 后端源码
    ├── Cargo.toml
    ├── Cargo.lock
    ├── build.rs
    ├── tauri.conf.json
    ├── capabilities/
    ├── icons/
    ├── vendor_db.json
    └── src/                    ← Rust 源文件
        ├── main.rs
        ├── lib.rs
        ├── commands.rs
        ├── hid.rs
        └── parser.rs
```

### 确认已排除的文件（`.gitignore`）

```
node_modules/
dist/
target/
build.log
src-tauri/gen/
.vscode/
.idea/
.DS_Store
Thumbs.db
*.log
```

> 如果你要从已有项目中提取干净的源码，直接复制上面列出的文件即可，跳过 `node_modules/`、`dist/`、`src-tauri/target/`。

---

## 2. GitHub Actions 自动编译 Windows 版

### 工作流文件位置

`.github/workflows/build-windows.yml`

### 触发条件

| 事件 | 说明 |
|---|---|
| `push` 到 `main` 分支 | 每次推送代码自动编译 |
| 推送 `v*` 标签（如 `v2.0.0`） | 创建 GitHub Release 并上传安装包 |
| `pull_request` 到 `main` | PR 时编译检查是否通过 |
| `workflow_dispatch` | 在 GitHub Actions 页面手动触发 |

### 编译流程

1. **Checkout** — 拉取源码
2. **Setup Node.js 22** — 安装 Node.js
3. **npm ci** — 安装前端依赖
4. **Setup Rust** — 安装 Rust 工具链
5. **Rust Cache** — 缓存编译产物加速后续构建
6. **Tauri Build** — 调用 `tauri-apps/tauri-action` 编译 Windows 安装包

### 产物

编译成功后生成 `msi` 和 `nsis` 安装包，推送 tag 时自动上传到 GitHub Release。

---

## 3. 操作步骤

### 首次使用

```bash
# 1. 进入项目目录
cd k2-tool

# 2. 初始化 Git（如果还没有）
git init
git add .
git commit -m "init"

# 3. 在 GitHub 创建仓库，然后推送
git remote add origin https://github.com/你的用户名/k2-tool.git
git branch -M main
git push -u origin main
```

推送后 GitHub Actions 自动开始编译（可在仓库 `Actions` 标签页查看进度）。

### 发布新版本

```bash
# 打标签并推送 → 自动触发 Release 编译
git tag v2.0.0
git push origin v2.0.0
```

### 手动触发编译

1. 打开 GitHub 仓库 → **Actions** 标签
2. 左侧选择 **Build Windows**
3. 点击 **Run workflow** → **Run workflow**

---

## 4. 安装说明

编译产物是 NSIS 安装程序（`.exe`），用户安装即可运行。

如首次运行提示缺少 **WebView2**（Windows 10 早期版本），下载安装：
https://go.microsoft.com/fwlink/p/?LinkId=2124703

Windows 10 21H2+ / Windows 11 已内置，无需额外安装。
