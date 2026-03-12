# OmniTerm

OmniTerm is a local-first AI development workbench prototype built around a Rust desktop app and a local runtime daemon.

OmniTerm 是一个本地优先的 AI 开发工作台原型，当前核心由 Rust 原生桌面端和本地运行时 daemon 组成。

## Overview / 项目概览

- Local-first desktop UX for AI-assisted development work.
  本地优先的桌面交互体验，用于承载 AI 辅助开发流程。
- A Rust native desktop client built with `egui` and `eframe`.
  使用 `egui` 和 `eframe` 构建的 Rust 原生桌面客户端。
- A Rust local daemon built with `axum` to serve dashboard state and actions.
  使用 `axum` 构建的 Rust 本地 daemon，负责提供 dashboard 状态与动作接口。
- Shared Rust contracts between the desktop app and the daemon.
  桌面端与 daemon 之间使用共享 Rust 契约，避免状态模型漂移。

## Current Capabilities / 当前能力

- Visual DAG of tasks, dependencies, progress, and test snapshots.
  用 DAG 展示任务、依赖、进度和测试快照。
- Detail views for code, tests, debugging, coverage, review, and CI/CD.
  提供代码、测试、调试、覆盖率、评审和 CI/CD 多视图详情面板。
- Local actions such as generating tests, starting debug flow, applying fixes, and re-running checks.
  支持本地动作，例如生成测试、启动调试、应用修复和重新运行检查。
- A reference CLI and legacy API/Web prototypes kept for comparison and future migration work.
  保留参考 CLI 和旧的 API/Web 原型，便于对比和后续迁移。

## Tech Stack / 技术栈

- Desktop UI: Rust, `egui`, `eframe`
- Local runtime: Rust, `axum`, `tokio`
- Shared contracts: Rust, `serde`
- Workspace tooling: `pnpm`, Cargo workspace
- Legacy references: TypeScript CLI, Node API, Rust Web prototype

## Repository Layout / 仓库结构

```text
omniterm/
├── apps/api                    # Node/Fastify reference implementation / Node 参考实现
├── apps/cli                    # Minimal CLI entry / 最小 CLI 入口
├── apps/desktop                # Rust native desktop frontend / Rust 原生桌面前端
├── apps/locald                 # Rust local daemon / Rust 本地 daemon
├── apps/web                    # Legacy Rust web prototype / 旧的 Rust Web 原型
├── packages/core               # Product blueprint and TS domain package / 产品蓝图与 TS 领域包
├── packages/dashboard-contracts # Shared Rust contracts / 共享 Rust 契约
└── docs                        # Product, architecture, roadmap / 产品、架构、路线图文档
```

## Quick Start / 快速开始

### Requirements / 环境要求

- Node.js 20+
- pnpm 10+
- Rust stable

### Run Locally / 本地运行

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

## Project Status / 项目状态

This repository is still a prototype, not a production release.

当前仓库仍然是原型阶段，不是稳定发行版。

The current focus is:

- Validating a desktop-first AI development workflow.
  验证桌面优先的 AI 开发工作流。
- Building a local runtime that can drive inspect, debug, test, and fix loops.
  构建能够驱动 inspect、debug、test、fix 闭环的本地运行时。
- Establishing clear shared contracts and a maintainable workspace structure.
  建立清晰的共享契约和可维护的工作区结构。

Still missing:

- Persistent storage
  持久化存储
- Real shell / PTY execution runtime
  真正的 shell / PTY 执行运行时
- Repository indexing and durable memory
  仓库索引与长期记忆
- Multi-workspace support
  多工作区支持

## Documents / 设计文档

- [Product / 产品设计](./docs/product.md)
- [Architecture / 技术架构](./docs/architecture.md)
- [Roadmap / 路线图](./docs/roadmap.md)

## License / 许可证

Licensed under the [Apache License 2.0](./LICENSE).

本项目采用 [Apache License 2.0](./LICENSE)。
