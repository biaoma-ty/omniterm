# Architecture / 技术架构

## 1. Current Architecture / 当前架构

The repository currently runs as a local desktop system with two primary Rust components:

当前仓库以本地桌面系统为主，核心由两个 Rust 组件构成：

- `apps/desktop`: native desktop UI built with `egui` and `eframe`
  `apps/desktop`：使用 `egui` 和 `eframe` 构建的原生桌面界面
- `apps/locald`: local daemon built with `axum` and `tokio`
  `apps/locald`：使用 `axum` 和 `tokio` 构建的本地 daemon

Shared data contracts live in:

共享数据契约位于：

- `packages/dashboard-contracts`

Legacy reference implementations still exist for comparison and migration experiments:

仓库中仍保留一些参考实现，便于对比和迁移实验：

- `apps/api` for the older Node/Fastify backend
  `apps/api`：旧的 Node/Fastify 后端参考实现
- `apps/web` for the older Rust web prototype
  `apps/web`：旧的 Rust Web 原型
- `apps/cli` for the minimal CLI surface
  `apps/cli`：最小 CLI 入口

## 2. System Layers / 系统分层

### 2.1 Desktop Interaction Layer / 桌面交互层

Responsibilities:

职责：

- Render the task graph and detail views
  渲染任务图和详情视图
- Accept user commands and action triggers
  接收用户命令和动作触发
- Present runtime state in a reviewable surface
  以可审查的方式展示运行时状态
- Keep the user in control of local execution
  保持用户对本地执行的控制权

### 2.2 Local Runtime Layer / 本地运行时层

Responsibilities:

职责：

- Serve dashboard state
  提供 dashboard 状态
- Receive local action requests
  接收本地动作请求
- Mutate workflow state
  变更工作流状态
- Expose a simple local HTTP interface
  暴露简单的本地 HTTP 接口

### 2.3 Shared Contract Layer / 共享契约层

Responsibilities:

职责：

- Define task, test, coverage, debug, and review models
  定义任务、测试、覆盖率、调试和评审模型
- Keep desktop and daemon in sync
  保证桌面端和 daemon 状态一致
- Provide a stable serialization boundary
  提供稳定的序列化边界

## 3. Runtime Flow / 运行时数据流

```text
Desktop UI
  -> GET /api/dashboard
  -> render state
  -> POST /api/dashboard/actions/{action}
  -> daemon reduces state
  -> daemon returns next state
  -> desktop re-renders
```

```text
桌面端
  -> 请求 /api/dashboard
  -> 渲染状态
  -> 调用 /api/dashboard/actions/{action}
  -> daemon 做状态归约
  -> 返回下一份状态
  -> 桌面端重新渲染
```

## 4. Current Storage Model / 当前存储模型

State is currently in-memory only.

当前状态仅保存在内存中。

Implications:

影响：

- Restarting `locald` resets the dashboard state
  重启 `locald` 会重置 dashboard 状态
- No event log yet
  还没有事件日志
- No persistent memory yet
  还没有持久化记忆

This is acceptable for the current prototype stage, but not for a durable local agent runtime.

对于当前原型阶段这是可接受的，但不足以支撑长期可用的本地 agent runtime。

## 5. Why Desktop-First / 为什么采用桌面优先

Desktop-first is a better fit than a browser surface for this project because:

桌面优先比浏览器前端更适合这个项目，原因包括：

- local process awareness matters
  本地进程感知很重要
- future shell and PTY integration should stay close to the operating system
  未来 shell / PTY 集成应更贴近操作系统
- debugging, inspection, and review workflows benefit from a persistent native window
  调试、检查、评审工作流更适合稳定的原生窗口
- a local AI workbench should not depend on browser-only assumptions
  本地 AI 工作台不应依赖浏览器场景假设

## 6. Recommended Next Modules / 建议中的下一步模块

Near-term candidates:

近期建议增加的模块：

- `packages/runtime` or `apps/runtime` for a real execution state machine
  `packages/runtime` 或 `apps/runtime`：承载真实执行状态机
- `packages/memory` for durable repo and session memory
  `packages/memory`：承载仓库记忆和会话记忆
- `packages/policy` for command policy and risk scoring
  `packages/policy`：承载命令策略和风险评分
- `packages/workspace` for repository indexing and live workspace signals
  `packages/workspace`：承载仓库索引和实时工作区信号

## 7. Target Future Direction / 目标演进方向

The current architecture is a UI-driven prototype. The long-term target should be:

当前架构仍然偏 UI 驱动原型，长期目标应演进为：

1. Desktop UI as the operator surface
   桌面端作为操作者界面
2. Local runtime as the authoritative execution engine
   本地 runtime 作为权威执行引擎
3. Durable memory and event log as first-class system components
   长期记忆和事件日志成为一等公民
4. Real shell, repository, and policy integrations replacing mock workflow transitions
   用真实 shell、仓库感知和策略系统替换当前 mock 状态流转

## 8. Monorepo Rationale / 为什么使用 Monorepo

Monorepo keeps the following in one place:

Monorepo 能让以下内容保持一致：

- shared contracts
  共享契约
- local tooling
  本地工具链
- CLI, daemon, and desktop iteration speed
  CLI、daemon、desktop 的联动迭代速度
- future runtime and memory modules
  未来 runtime 和 memory 模块
