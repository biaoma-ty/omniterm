# 技术架构

英文版：[architecture.md](./architecture.md)

## 1. 当前架构

当前仓库以本地桌面系统为主，核心由两个 Rust 组件构成：

- `apps/desktop`：使用 `egui` 和 `eframe` 构建的原生桌面界面
- `apps/locald`：使用 `axum` 和 `tokio` 构建的本地 daemon

共享数据契约位于：

- `packages/dashboard-contracts`

仓库中仍保留一些参考实现，便于对比和迁移实验：

- `apps/api`：旧的 Node/Fastify 后端参考实现
- `apps/web`：旧的 Rust Web 原型
- `apps/cli`：最小 CLI 入口

## 2. 系统分层

### 2.1 桌面交互层

职责：

- 渲染任务图和详情视图
- 接收用户命令和动作触发
- 以可审查的方式展示运行时状态
- 保持用户对本地执行的控制权

### 2.2 本地运行时层

职责：

- 提供 dashboard 状态
- 接收本地动作请求
- 变更工作流状态
- 暴露简单的本地 HTTP 接口

### 2.3 共享契约层

职责：

- 定义任务、测试、覆盖率、调试和评审模型
- 保证桌面端和 daemon 状态一致
- 提供稳定的序列化边界

## 3. 运行时数据流

```text
桌面端
  -> 请求 /api/dashboard
  -> 渲染状态
  -> 调用 /api/dashboard/actions/{action}
  -> daemon 做状态归约
  -> 返回下一份状态
  -> 桌面端重新渲染
```

## 4. 当前存储模型

当前状态仅保存在内存中。

影响：

- 重启 `locald` 会重置 dashboard 状态
- 还没有事件日志
- 还没有持久化记忆

对于当前原型阶段这是可接受的，但不足以支撑长期可用的本地 agent runtime。

## 5. 为什么采用桌面优先

桌面优先比浏览器前端更适合这个项目，原因包括：

- 本地进程感知很重要
- 未来 shell / PTY 集成应更贴近操作系统
- 调试、检查、评审工作流更适合稳定的原生窗口
- 本地 AI 工作台不应依赖浏览器场景假设

## 6. 建议中的下一步模块

近期建议增加的模块：

- `packages/runtime` 或 `apps/runtime`：承载真实执行状态机
- `packages/memory`：承载仓库记忆和会话记忆
- `packages/policy`：承载命令策略和风险评分
- `packages/workspace`：承载仓库索引和实时工作区信号

## 7. 目标演进方向

当前架构仍然偏 UI 驱动原型，长期目标应演进为：

1. 桌面端作为操作者界面
2. 本地 runtime 作为权威执行引擎
3. 长期记忆和事件日志成为一等公民
4. 用真实 shell、仓库感知和策略系统替换当前 mock 状态流转

## 8. 为什么使用 Monorepo

Monorepo 能让以下内容保持一致：

- 共享契约
- 本地工具链
- CLI、daemon、desktop 的联动迭代速度
- 未来 runtime 和 memory 模块
