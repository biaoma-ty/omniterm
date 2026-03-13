# OmniTerm

英文版：[README.md](./README.md)

```text
本地优先的 AI 开发工作台
单个 Rust 原生桌面壳 + 内嵌 runtime
这是原型仓库，不是生产软件
```

## 这个仓库为什么存在

现在大多数“AI 编程工具”依然把完整闭环拆散了：

- 聊天界面负责意图
- 终端负责执行
- 编辑器负责修改

这个仓库的目标，是把这三段重新压回一个本地系统里。

## 当前形态

当前真正默认可用的链路只有一条：

- `apps/desktop`
  基于 `egui` + `eframe` 的 Rust 原生桌面应用
- `packages/dashboard-runtime`
  内嵌在桌面进程里的 runtime store、seed 和 reducer
- `packages/dashboard-contracts`
  UI 和 runtime 共用的 Rust 状态模型

仓库里还保留了一些旧的参考实现：

- `apps/locald`
  同一套 runtime 的 legacy HTTP 包装层
- `apps/api`
  旧的 Node/Fastify 后端
- `apps/web`
  旧的 Rust Web 原型
- `apps/cli`
  最小 CLI 原型

## 运行时接口

默认运行时接口是进程内 action dispatch：

```text
snapshot()
dispatch(action)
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

如果你显式运行 `apps/locald`，它会把同一套状态机包装成一个本地 HTTP 兼容层。

## 架构

```mermaid
flowchart LR
    User["用户"] --> Desktop["apps/desktop"]
    Desktop --> Runtime["packages/dashboard-runtime"]
    Runtime --> Contracts["packages/dashboard-contracts"]
    Locald["apps/locald（legacy）"] -. 包装 .-> Runtime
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
│   ├── desktop/               # 原生桌面应用
│   ├── locald/                # legacy HTTP 包装层
│   └── web/                   # 旧的 Rust Web 前端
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
- 同进程内嵌的 runtime

`pnpm` 只在 legacy JS 包和全仓库验证脚本里需要。

常用命令：

```bash
cargo run -p omniterm-desktop                     # 纯 Rust 默认路径
cargo run --manifest-path apps/locald/Cargo.toml # legacy HTTP 包装层
pnpm dev            # 桌面应用 + 内嵌 runtime
pnpm dev:desktop    # 等同于 pnpm dev
pnpm dev:local      # legacy 本地 daemon 包装层
pnpm dev:cli        # CLI 原型
pnpm dev:api        # Node API 参考实现
pnpm build          # core + Rust workspace + cli
pnpm typecheck      # TS + cargo check --workspace
pnpm start          # 以 release 模式启动桌面应用
pnpm start:desktop  # 以 release 模式启动桌面应用
pnpm start:local    # 以 release 模式启动 legacy daemon
```

## 现在什么是真的，什么还是假的

已经是真的：

- Rust 原生桌面应用
- Rust 内嵌 runtime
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
- 默认也不是多进程系统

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
