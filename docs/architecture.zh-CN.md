# 技术架构

英文版：[architecture.md](./architecture.md)

## 1. 当前架构

当前仓库默认以单个本地桌面进程运行：

- `apps/desktop`：使用 `egui` 和 `eframe` 构建的原生桌面壳
- `packages/dashboard-runtime`：内嵌 runtime store、seed 状态和 reducer
- `packages/dashboard-contracts`：任务、测试、覆盖率、调试和评审等共享模型

仓库里仍保留一些参考实现，用于兼容和迁移实验：

- `apps/locald`：同一套 runtime 的可选 HTTP 包装层
- `apps/api`：旧的 Node/Fastify 后端
- `apps/web`：旧的 Rust Web 原型
- `apps/cli`：最小 CLI 入口

## 2. 系统分层

### 2.1 桌面壳层

职责：

- 渲染任务图和详情视图
- 接收命令和本地动作触发
- 把执行过程保留在一个可检查的原生窗口里
- 持有操作者可见的交互模型

### 2.2 内嵌运行时层

职责：

- 维护权威 dashboard 状态
- 把 action dispatch 归约成下一份状态
- 让当前原型保持确定性和 local-first
- 为后续从 mock 流程升级到真实执行留出统一位置

### 2.3 共享契约层

职责：

- 定义任务、测试、覆盖率、调试、评审和流水线模型
- 保证 UI 和 runtime 一致，不靠临时胶水结构
- 为 `apps/locald` 这类可选包装层保留稳定边界

## 3. 运行时数据流

```text
桌面端事件
  -> dispatch(action)
  -> 内嵌 runtime 做状态归约
  -> runtime 返回下一份 snapshot
  -> 桌面端重新渲染
```

如果显式运行 `apps/locald`，它也只是把 HTTP 请求转发到同一套 runtime store。

## 4. 当前存储模型

当前状态仅保存在桌面进程内存里。

影响：

- 重启桌面应用会重置 dashboard 状态
- 还没有事件日志
- 还没有持久化记忆

对于当前原型阶段这是可接受的，但不足以支撑长期可用的本地 agent runtime。

## 5. 为什么默认单进程

默认采用单进程，原因是：

- 当前 runtime 仍然很轻，且大多是同步状态流转
- 去掉本地 HTTP 和 daemon 编排可以直接砍掉不必要复杂度
- 未来 shell、PTY 和仓库信号本来也应靠近原生进程
- 对原型迭代来说，一个进程更容易检查、打包和理解

## 6. 建议中的下一步模块

近期建议增加的模块：

- `packages/memory`：承载仓库记忆和会话记忆
- `packages/policy`：承载命令策略和风险评分
- `packages/workspace`：承载仓库索引和实时工作区信号
- 在 `packages/dashboard-runtime` 内继续加入真实 shell 和验证执行模块

## 7. 目标演进方向

当前架构仍然偏 UI 驱动原型，长期目标应演进为：

1. 桌面壳作为操作者界面
2. 内嵌 runtime 作为权威执行引擎
3. 长期记忆和事件日志成为一等公民
4. 用真实 shell、仓库感知和策略系统替换当前 mock 状态流转

像本地 HTTP 或 CLI 这样的包装层应继续只是次要入口，不应重新成为默认主架构。

## 8. 为什么使用 Monorepo

Monorepo 能让以下内容保持一致：

- 共享契约
- 内嵌 runtime 逻辑
- 桌面端迭代速度
- 旧包装层实验
- 未来 memory 和 policy 模块
