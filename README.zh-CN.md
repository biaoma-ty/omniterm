# OmniTerm

英文版：[README.md](./README.md)

OmniTerm 是一个本地优先的 AI 开发工作台原型，当前以 Rust 原生桌面应用和 Rust 本地运行时为核心。

## 它是什么

OmniTerm 不是把 shell 命令套上一层浏览器聊天框，而是尝试用桌面原生的 AI 界面，把本地软件开发工作变成可见、可审查、可操作的执行过程。

当前项目重点验证：

- 用原生桌面 UI 承载任务编排
- 用本地 daemon 承载工作流状态和动作
- 在本地栈中使用共享 Rust 契约

## 当前范围

- 任务 DAG 视图，展示进度、依赖和节点状态
- 代码、测试、调试、覆盖率、评审和 CI/CD 详情面板
- 本地动作，包括生成测试、启动调试、应用修复、重新运行检查
- 提供 dashboard 状态和动作流转的本地 HTTP daemon

## 架构一览

```mermaid
flowchart LR
    User["用户"] --> Desktop["apps/desktop<br/>原生桌面前端"]
    Desktop --> Locald["apps/locald<br/>本地 daemon"]
    Locald --> Contracts["packages/dashboard-contracts<br/>共享 Rust 模型"]
    Desktop --> Contracts
    Desktop -. 参考 .-> Web["apps/web<br/>旧的 Web 原型"]
    Desktop -. 参考 .-> CLI["apps/cli<br/>最小 CLI 原型"]
    Locald -. 参考 .-> API["apps/api<br/>旧的 Node API"]
```

## 技术栈

- 桌面界面：Rust, `egui`, `eframe`
- 本地运行时：Rust, `axum`, `tokio`
- 共享契约：Rust, `serde`
- 工作区工具链：`pnpm`, Cargo workspace
- 参考实现：TypeScript CLI、Node API、Rust Web 原型

## 仓库结构

```text
omniterm/
├── apps/api                     # Node/Fastify 参考实现
├── apps/cli                     # 最小 CLI 原型
├── apps/desktop                 # Rust 原生桌面前端
├── apps/locald                  # Rust 本地 daemon
├── apps/web                     # 旧的 Rust Web 原型
├── packages/core                # TS 产品与领域包
├── packages/dashboard-contracts # 共享 Rust 契约
└── docs                         # 产品、架构和路线图
```

## 快速开始

### 环境要求

- Node.js 20+
- pnpm 10+
- Rust stable

### 本地开发

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

这会启动：

- `apps/locald`，默认监听 `http://127.0.0.1:8787`
- `apps/desktop`，作为原生桌面应用运行

## 常用命令

```bash
pnpm dev            # 启动 locald + desktop
pnpm dev:desktop    # 只启动桌面端
pnpm dev:local      # 只启动本地 daemon
pnpm dev:cli        # 启动 CLI 原型
pnpm dev:api        # 启动 Node API 参考实现
pnpm build          # 构建 core + Rust workspace + cli
pnpm typecheck      # TS 类型检查 + cargo check --workspace
pnpm start          # 启动本地 daemon
pnpm start:desktop  # 以 release 模式启动桌面端
```

## 当前状态

当前仓库仍处于原型阶段，不是生产可用发行版。

已经落地的部分：

- Rust 原生桌面应用
- Rust 本地 daemon
- 共享 Rust 契约层
- 可继续扩展的工作区结构

仍缺失的部分：

- 持久化状态存储
- 真正的 shell / PTY 执行链路
- 仓库索引与长期记忆
- 多工作区和团队工作流

## 设计文档

- [产品设计](./docs/product.zh-CN.md)
- [技术架构](./docs/architecture.zh-CN.md)
- [路线图](./docs/roadmap.zh-CN.md)

英文文档：

- [Product](./docs/product.md)
- [Architecture](./docs/architecture.md)
- [Roadmap](./docs/roadmap.md)

## 许可证

本项目采用 [Apache License 2.0](./LICENSE)。
