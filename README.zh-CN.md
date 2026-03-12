# OmniTerm

英文版：[README.md](./README.md)

```text
本地优先的 AI 开发工作台
Rust 原生桌面前端 + Rust 本地运行时
这是原型仓库，不是生产软件
```

## 这个仓库为什么存在

现在大多数“AI 编程工具”依然把完整闭环拆散了：

- 聊天界面负责意图
- 终端负责执行
- 编辑器负责修改

这个仓库的目标，是把这三段重新压回一个本地系统里。

## 当前形态

当前真正可用的本地链路是：

- `apps/desktop`
  基于 `egui` + `eframe` 的 Rust 原生桌面 UI
- `apps/locald`
  基于 `axum` + `tokio` 的 Rust 本地 daemon
- `packages/dashboard-contracts`
  desktop 和 daemon 之间共享的 Rust 状态模型

仓库里还保留了几条旧的参考实现：

- `apps/api`
  旧的 Node/Fastify 后端
- `apps/web`
  旧的 Rust Web 原型
- `apps/cli`
  最小 CLI 原型

## 运行时接口

`apps/locald` 当前只暴露一个很小的本地 API：

```text
GET  /health
GET  /api/dashboard
POST /api/dashboard/actions/{action}
```

当前支持的动作：

```text
generate-tests
start-debug
stop-debug
run-all-tests
apply-fix
reset
```

## 架构

```mermaid
flowchart LR
    User["用户"] --> Desktop["apps/desktop"]
    Desktop --> Locald["apps/locald"]
    Desktop --> Contracts["packages/dashboard-contracts"]
    Locald --> Contracts
    Desktop -. 参考 .-> Web["apps/web"]
    Desktop -. 参考 .-> CLI["apps/cli"]
    Locald -. 参考 .-> API["apps/api"]
```

## 仓库结构

```text
omniterm/
├── apps/
│   ├── api/                   # 旧的 Node API
│   ├── cli/                   # 最小 CLI 原型
│   ├── desktop/               # 原生桌面前端
│   ├── locald/                # 本地运行时 daemon
│   └── web/                   # 旧的 Rust Web 前端
├── packages/
│   ├── core/                  # TS 产品与领域包
│   └── dashboard-contracts/   # 共享 Rust 契约 crate
└── docs/
    ├── product(.zh-CN).md
    ├── architecture(.zh-CN).md
    └── roadmap(.zh-CN).md
```

## 启动

环境要求：

- Node.js 20+
- pnpm 10+
- Rust stable

拉取并启动：

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

这会启动：

- 监听在 `http://127.0.0.1:8787` 的 `apps/locald`
- 作为原生桌面应用运行的 `apps/desktop`

常用命令：

```bash
pnpm dev            # locald + desktop
pnpm dev:desktop    # 只启动桌面端
pnpm dev:local      # 只启动本地 daemon
pnpm dev:cli        # CLI 原型
pnpm dev:api        # Node API 参考实现
pnpm build          # core + Rust workspace + cli
pnpm typecheck      # TS + cargo check --workspace
pnpm start          # 启动本地 daemon
pnpm start:desktop  # 以 release 模式启动桌面端
```

## 现在什么是真的，什么还是假的

已经是真的：

- Rust 原生桌面应用
- Rust 本地 daemon
- 共享 Rust 契约层
- 本地状态流转闭环

还没做完 / 仍是假的：

- 持久化存储
- 真正的 shell / PTY 执行
- 仓库索引
- 长期记忆
- 多工作区支持
- 团队工作流

## 当前明确不是的东西

- 不是云 IDE
- 不是浏览器优先应用
- 不是通用聊天外壳
- 还不是生产可用的 agent runtime

## 文档

英文：

- [Product](./docs/product.md)
- [Architecture](./docs/architecture.md)
- [Roadmap](./docs/roadmap.md)

中文：

- [产品设计](./docs/product.zh-CN.md)
- [技术架构](./docs/architecture.zh-CN.md)
- [路线图](./docs/roadmap.zh-CN.md)

## 许可证

Apache-2.0，见 [LICENSE](./LICENSE)。
