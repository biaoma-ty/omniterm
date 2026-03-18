# 技术架构

英文版：[architecture.md](./architecture.md)

## 1. 当前架构

当前仓库默认以一套本地 Rust 系统运行，由两个协作进程组成：

- `apps/desktop`：使用 `egui` 和 `eframe` 构建的原生操作者界面
- `apps/locald`：负责 dashboard snapshot、workspace 采集、agent session 和 Rust LSP 的本地 broker
- `packages/dashboard-runtime`：broker 背后的权威 runtime 状态和 reducer
- `packages/dashboard-contracts`：dashboard、workspace、LSP 和 agent 共用的契约模型

仓库里仍保留一些已归档的参考实现，但它们已经不属于默认脚本和默认架构：

- `apps/api`：旧的 Node/Fastify dashboard 后端
- `apps/web`：旧的 Rust Web dashboard 原型
- `apps/cli`：旧的概念 CLI

## 2. 系统分层

### 2.1 桌面壳层

职责：

- 渲染任务图和详情视图
- 接收命令和本地动作触发
- 把执行过程保留在一个可检查的原生窗口里
- 持有操作者可见的交互模型

### 2.2 本地 Broker 层

职责：

- 为 desktop、agent 和 LSP 暴露统一的本地 HTTP 边界
- 管理 CLI / API agent 的 provider 与 session 编排
- 把实时仓库信号桥接进 runtime 和 desktop
- 避免把这类协作逻辑压进 UI 线程

### 2.3 Runtime 层

职责：

- 维护权威 dashboard 状态
- 把 action dispatch 归约成下一份状态
- 采集 git、gh 等本地 workspace 信号
- 为后续从 mock 流程升级到真实执行留出统一位置

### 2.4 共享契约层

职责：

- 定义任务、workspace、LSP、评审和 agent 模型
- 保证 UI 和 runtime 一致，不靠临时胶水结构
- 为 desktop 和 locald 之间保留稳定边界

## 3. 运行时数据流

```text
桌面端事件
  -> locald HTTP 接口
  -> runtime / agent / LSP 处理器
  -> locald 返回下一份 snapshot 或 event 批次
  -> 桌面端重新渲染
```

dashboard mutation 仍然通过 `packages/dashboard-runtime` 归约，但 desktop 已经不再直接持有那份 store。

## 4. 当前存储模型

当前状态仅保存在 `apps/locald` 的内存里。

影响：

- 重启 `apps/locald` 会重置 dashboard 和 session 状态
- 还没有事件日志
- 还没有持久化记忆

对于当前原型阶段这是可接受的，但不足以支撑长期可用的本地 agent runtime。

## 5. 为什么保留一个本地 Broker

保留这层本地 broker，是因为：

- desktop、agent 和 LSP 现在需要一个共享协调点
- provider 执行和审批逻辑不应该压在 UI 线程里
- 仓库和语言服务器信号更适合在一处归一化
- 整套系统仍然保持 local-first，不需要远端控制面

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

像旧的 Node API、Web 原型或概念 CLI 这样的归档包装层应继续只是次要参考入口，不应重新成为默认主架构。

## 8. 为什么使用 Monorepo

Monorepo 能让以下内容保持一致：

- 共享契约
- 本地 broker 和 runtime 逻辑
- 桌面端迭代速度
- 已归档包装层实验
- 未来 memory 和 policy 模块
