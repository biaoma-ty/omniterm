# OmniTerm

英文版：[README.md](./README.md)

```text
本地优先的 AI 开发工作台
Rust 桌面壳 + 本地 broker + runtime
这是原型仓库，不是生产软件
```

## 这个仓库为什么存在

现在大多数“AI 编程工具”依然把完整闭环拆散了：

- 聊天界面负责意图
- 终端负责执行
- 编辑器负责修改

这个仓库的目标，是把这三段重新压回一个本地系统里。

## 当前形态

当前真正默认可用的本地链路只有一条：

- `apps/desktop`
  基于 `egui` + `eframe` 的 Rust 原生桌面应用
- `apps/locald`
  负责 dashboard、agent session、workspace 信号和 LSP 的本地 broker
- `packages/dashboard-runtime`
  负责权威 runtime 状态、workspace 采集和 action reducer
- `packages/dashboard-contracts`
  desktop、locald 和 runtime 共用的 Rust 状态模型

仓库里还保留了一些已归档的参考实现：

- `apps/api`
  已归档的 Node/Fastify dashboard 原型
- `apps/web`
  已归档的 Rust Web dashboard 原型
- `apps/cli`
  已归档的概念 CLI

## 运行时接口

当前默认本地接口会先经过 `apps/locald`：

```text
desktop -> locald -> runtime
```

runtime 内部的状态流转仍然基于 action：

```text
snapshot()
dispatch(action)

generate-tests
start-debug
stop-debug
run-all-tests
apply-fix
reset
```

`apps/locald` 也承载了桌面端当前正在使用的 agent session 和 Rust LSP 接口。

## 架构

```mermaid
flowchart LR
    User["用户"] --> Desktop["apps/desktop"]
    Desktop --> Locald["apps/locald"]
    Locald --> Runtime["packages/dashboard-runtime"]
    Runtime --> Contracts["packages/dashboard-contracts"]
    Desktop -. 归档 .-> Web["apps/web"]
    Desktop -. 归档 .-> CLI["apps/cli"]
    Locald -. 归档 .-> API["apps/api"]
```

## 仓库结构

```text
omniterm/
├── apps/
│   ├── api/                   # 已归档 Node API
│   ├── cli/                   # 已归档 CLI 原型
│   ├── desktop/               # 原生桌面应用
│   ├── locald/                # desktop/runtime/agent/LSP 的本地 broker
│   └── web/                   # 已归档 Rust Web 前端
├── packages/
│   ├── core/                  # TS 产品与领域包
│   ├── dashboard-contracts/   # 共享 Rust 契约 crate
│   └── dashboard-runtime/     # 内嵌 runtime crate
└── docs/
    ├── product(.zh-CN).md
    ├── architecture(.zh-CN).md
    └── roadmap(.zh-CN).md
```

## 启动

默认运行要求：

- Rust stable

最小启动路径：

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
cargo run -p omniterm-desktop
```

Monorepo 脚本路径：

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

这会启动：

- 作为原生桌面应用运行的 `apps/desktop`
- 按需由 desktop 拉起的 `apps/locald`

`pnpm` 只在 monorepo 快捷命令和已归档 JS surface 里需要。

常用命令：

```bash
cargo run -p omniterm-desktop                     # 默认桌面路径
cargo run --manifest-path apps/locald/Cargo.toml # 只启动本地 broker
pnpm dev            # 桌面应用
pnpm dev:desktop    # 等同于 pnpm dev
pnpm dev:local      # 只启动本地 broker
pnpm build          # Rust workspace release 构建
pnpm typecheck      # cargo check --workspace
pnpm start          # 以 release 模式启动桌面应用
pnpm start:desktop  # 以 release 模式启动桌面应用
pnpm start:local    # 以 release 模式启动本地 broker
```

已归档参考实现命令：

```bash
pnpm build:legacy         # 已归档 TS 包
pnpm dev:legacy:cli       # 已归档 CLI 原型
pnpm dev:legacy:api       # 已归档 Node API 原型
pnpm start:legacy:cli     # 已归档 CLI 原型（release）
pnpm start:legacy:api     # 已归档 Node API 原型
pnpm typecheck:legacy     # 已归档 TS 验证
```

## 现在什么是真的，什么还是假的

已经是真的：

- Rust 原生桌面应用
- Rust 本地 broker，负责 dashboard、agent 和 LSP
- 来自 git / gh / rust-analyzer 的实时 workspace 状态
- 共享 Rust 契约层
- 带审批的本地 agent 执行闭环

还没做完 / 仍是假的：

- 长期记忆和持久化 workspace 状态
- 完整的 editor/file-tree/terminal IDE 壳
- Rust 之外更完整的跨语言索引
- provider CLI 内部更细粒度的工具调用审批
- 团队工作流和更深的 CI 集成

## 当前明确不是的东西

- 不是云 IDE
- 不是浏览器优先应用
- 不是通用聊天外壳
- 还不是生产可用的 agent runtime
- 不是远端多服务控制面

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
