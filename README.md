# OmniTerm

OmniTerm 是一个本地优先的 AI 开发工作台原型。它把“任务理解、执行编排、测试调试、覆盖率反馈、代码评审视图”整合到一个桌面端界面里，而不是把 AI 仅仅做成终端外的一层聊天框。

当前仓库重点提供两部分：

- Rust 原生桌面端：`egui/eframe` 渲染本地控制台
- Rust 本地运行时：`axum` 提供 dashboard 状态与动作接口

## 当前能力

- DAG 形式展示任务流、节点状态、分支与测试快照
- 右侧详情面板支持代码、测试、调试、覆盖率、评审、CI/CD 多视图切换
- 通过本地 daemon 驱动动作，例如生成测试、启动调试、应用修复、重新运行测试
- 前后端共享 Rust 数据契约，避免桌面端与本地服务状态漂移

## 技术栈

- Desktop UI: Rust, `egui`, `eframe`
- Local runtime: Rust, `axum`, `tokio`
- Shared contracts: Rust, `serde`
- Workspace tooling: `pnpm` + Cargo workspace
- Legacy reference implementations: TypeScript CLI / Node API / Web prototype

## 项目结构

```text
omniterm/
├── apps/api                   # Node/Fastify 参考实现，保留契约镜像
├── apps/cli                   # 最小 CLI 入口
├── apps/desktop               # Rust 原生桌面前端
├── apps/locald                # Rust 本地 daemon
├── apps/web                   # 旧的 Rust Web 原型，保留作参考
├── packages/core              # 产品蓝图与核心 TS 包
├── packages/dashboard-contracts # 前后端共享 Rust 契约
└── docs                       # 产品、架构、路线图文档
```

## 快速开始

### 环境要求

- Node.js 20+
- pnpm 10+
- Rust stable

### 本地运行

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

这会同时启动：

- `apps/locald`：本地 daemon，默认监听 `http://127.0.0.1:8787`
- `apps/desktop`：Rust 原生桌面应用

## 常用命令

```bash
pnpm dev            # 启动 locald + desktop
pnpm dev:desktop    # 只启动桌面端
pnpm dev:local      # 只启动本地 daemon
pnpm dev:cli        # 启动 CLI 概念控制台
pnpm dev:api        # 启动旧的 Node API 参考实现
pnpm build          # 构建 core + Rust workspace + cli
pnpm typecheck      # TS typecheck + cargo check --workspace
pnpm start          # 启动 locald
pnpm start:desktop  # 以 release 模式启动桌面端
```

## 当前状态

这个仓库目前是一个原型验证项目，不是稳定发行版。当前重点是验证以下方向是否成立：

- 本地优先的 agent runtime
- 桌面端任务视图而不是浏览器页面
- 可审计的动作流与可视化反馈
- 测试、调试、修复建议的统一工作流

当前还没有做的内容包括：

- 持久化状态存储
- 真正的 shell / PTY 执行链路
- 仓库索引与长期记忆系统
- 多项目 / 多工作区管理

## 设计文档

- [产品设计](./docs/product.md)
- [技术架构](./docs/architecture.md)
- [路线图](./docs/roadmap.md)

## License

本项目采用 [Apache License 2.0](./LICENSE)。
