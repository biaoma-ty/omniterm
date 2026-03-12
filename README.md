# OmniTerm

OmniTerm is a local-first AI development workbench prototype built around a Rust desktop application and a Rust local runtime.

OmniTerm 是一个本地优先的 AI 开发工作台原型，当前以 Rust 原生桌面应用和 Rust 本地运行时为核心。

## What It Is / 它是什么

OmniTerm is not a browser chat wrapper around shell commands. It is an attempt to make local software work visible, reviewable, and operable through a desktop-native AI surface.

OmniTerm 不是把 shell 命令套上一层浏览器聊天框，而是尝试用桌面原生的 AI 界面，把本地软件开发工作变成可见、可审查、可操作的执行过程。

Today the project focuses on:

当前项目重点验证：

- a native desktop UI for task orchestration
  用原生桌面 UI 承载任务编排
- a local daemon for workflow state and actions
  用本地 daemon 承载工作流状态和动作
- shared Rust contracts across the local stack
  在本地栈中使用共享 Rust 契约

## Current Scope / 当前范围

- Task DAG view with progress, dependencies, and per-node status.
  任务 DAG 视图，展示进度、依赖和节点状态。
- Detail panels for code, tests, debug, coverage, review, and CI/CD.
  代码、测试、调试、覆盖率、评审和 CI/CD 详情面板。
- Local actions such as generating tests, starting debug, applying fixes, and re-running checks.
  本地动作，包括生成测试、启动调试、应用修复、重新运行检查。
- A local HTTP daemon that serves dashboard state and action transitions.
  提供 dashboard 状态和动作流转的本地 HTTP daemon。

## Architecture At A Glance / 架构一览

```mermaid
flowchart LR
    User["User / 用户"] --> Desktop["apps/desktop<br/>Rust + egui/eframe"]
    Desktop --> Locald["apps/locald<br/>Rust + axum"]
    Locald --> Contracts["packages/dashboard-contracts<br/>shared Rust models"]
    Desktop --> Contracts
    Desktop -. reference .-> Web["apps/web<br/>legacy web prototype"]
    Desktop -. reference .-> CLI["apps/cli<br/>minimal CLI prototype"]
    Locald -. reference .-> API["apps/api<br/>legacy Node API"]
```

## Tech Stack / 技术栈

- Desktop UI: Rust, `egui`, `eframe`
- Local runtime: Rust, `axum`, `tokio`
- Shared contracts: Rust, `serde`
- Workspace tooling: `pnpm`, Cargo workspace
- Legacy references: TypeScript CLI, Node API, Rust Web prototype

## Repository Layout / 仓库结构

```text
omniterm/
├── apps/api                     # Node/Fastify reference implementation / Node 参考实现
├── apps/cli                     # Minimal CLI prototype / 最小 CLI 原型
├── apps/desktop                 # Rust native desktop frontend / Rust 原生桌面前端
├── apps/locald                  # Rust local daemon / Rust 本地 daemon
├── apps/web                     # Legacy Rust web prototype / 旧的 Rust Web 原型
├── packages/core                # TS product/domain package / TS 产品与领域包
├── packages/dashboard-contracts # Shared Rust contracts / 共享 Rust 契约
└── docs                         # Product, architecture, roadmap / 产品、架构、路线图
```

## Quick Start / 快速开始

### Requirements / 环境要求

- Node.js 20+
- pnpm 10+
- Rust stable

### Local Development / 本地开发

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

This starts:

- `apps/locald` on `http://127.0.0.1:8787`
- `apps/desktop` as the native desktop application

这会启动：

- 监听在 `http://127.0.0.1:8787` 的 `apps/locald`
- 作为原生桌面应用运行的 `apps/desktop`

## Common Commands / 常用命令

```bash
pnpm dev            # Start locald + desktop / 启动 locald + desktop
pnpm dev:desktop    # Start desktop only / 只启动桌面端
pnpm dev:local      # Start local daemon only / 只启动本地 daemon
pnpm dev:cli        # Start CLI prototype / 启动 CLI 原型
pnpm dev:api        # Start Node API reference / 启动 Node API 参考实现
pnpm build          # Build core + Rust workspace + cli / 构建 core + Rust workspace + cli
pnpm typecheck      # TS typecheck + cargo check --workspace / TS 类型检查 + cargo check --workspace
pnpm start          # Start local daemon / 启动本地 daemon
pnpm start:desktop  # Start desktop in release mode / 以 release 模式启动桌面端
```

## Current Status / 当前状态

This repository is still a prototype, not a production release.

当前仓库仍处于原型阶段，不是生产可用发行版。

What is real now:

当前已经落地的部分：

- Rust desktop app
  Rust 原生桌面应用
- Rust local daemon
  Rust 本地 daemon
- shared Rust contract layer
  共享 Rust 契约层
- basic workspace structure for future expansion
  可继续扩展的工作区结构

What is still missing:

当前仍缺失的部分：

- persistent state storage
  持久化状态存储
- real shell / PTY execution
  真正的 shell / PTY 执行链路
- repository indexing and durable memory
  仓库索引与长期记忆
- multi-workspace and team workflows
  多工作区和团队工作流

## Design Docs / 设计文档

- [Product / 产品设计](./docs/product.md)
- [Architecture / 技术架构](./docs/architecture.md)
- [Roadmap / 路线图](./docs/roadmap.md)

## License / 许可证

Licensed under the [Apache License 2.0](./LICENSE).

本项目采用 [Apache License 2.0](./LICENSE)。
