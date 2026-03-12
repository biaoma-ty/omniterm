# Roadmap / 路线图

## Phase 0: Foundation / 阶段 0：基础骨架

Goal:

目标：

Turn the concept into a workspace that can keep evolving.

把概念变成一套可以持续演进的工程骨架。

Scope:

范围：

- establish the monorepo and shared contracts
  建立 monorepo 和共享契约
- define the desktop + local daemon split
  明确桌面端与本地 daemon 的分工
- document product direction, architecture, and roadmap
  补齐产品、架构和路线图文档

Exit criteria:

退出标准：

- desktop and daemon can start locally
  桌面端和 daemon 可以在本地启动
- core docs are usable
  核心文档可用
- the repository can support future packages without rework
  仓库结构能支撑后续扩展

## Phase 1: Repo-Aware Runtime / 阶段 1：仓库感知运行时

Goal:

目标：

Make the system understand a real local repository instead of only serving mock state.

让系统真正理解本地代码仓库，而不只是返回 mock 状态。

Scope:

范围：

- detect package manager, scripts, and test entry points
  识别包管理器、脚本和测试入口
- collect Git status and branch context
  采集 Git 状态和分支上下文
- build a first workspace graph
  建立第一版 workspace graph
- replace part of the static dashboard with real repository facts
  用真实仓库信息替换部分静态 dashboard 数据

Exit criteria:

退出标准：

- the app can explain why it knows something about the repo
  系统能解释其仓库认知来源
- actions can reference real repository state, not only assumptions
  动作能基于真实仓库状态，而不是纯假设

## Phase 2: Agentic Execution / 阶段 2：Agent 执行闭环

Goal:

目标：

Upgrade from “can suggest” to “can execute and verify.”

从“会建议”升级到“能执行并自证”。

Scope:

范围：

- introduce a resumable execution graph
  引入可恢复执行图
- support file edits and command execution
  支持文件修改和命令执行
- support approval gates and risk levels
  支持审批门和风险分级
- run build, test, and lint verification automatically
  自动执行 build、test、lint 验证

Exit criteria:

退出标准：

- at least three common development tasks can complete end to end
  至少三个高频开发任务可端到端完成
- failure paths are recoverable and success paths are replayable
  失败路径可恢复，成功路径可回放

## Phase 3: Durable Memory / 阶段 3：长期记忆

Goal:

目标：

Stop treating each session like a fresh start.

不再把每次会话都当作从零开始。

Scope:

范围：

- add event log and session history
  增加事件日志和会话历史
- store repo conventions and recurring lessons
  存储仓库约定和重复经验
- preserve user preferences and approval patterns
  记录用户偏好和授权习惯

Exit criteria:

退出标准：

- the system can reuse prior knowledge across sessions
  系统能跨会话复用历史知识
- repeated explanations and repeated mistakes drop measurably
  重复解释和重复错误明显下降

## Phase 4: Multi-Lane Execution / 阶段 4：多 Lane 并行执行

Goal:

目标：

Move from one assistant thread to coordinated lanes for code, test, research, and review.

从单线程 assistant 升级到代码、测试、调研、评审等 lane 并行协作。

Scope:

范围：

- coordinator lane for planning
  协调 lane 负责规划
- dedicated lanes for coding, testing, and review
  专门的代码、测试、评审 lane
- merged outputs in a single operator surface
  在统一界面中合并产出
- per-lane budget, policy, and context isolation
  lane 级预算、策略和上下文隔离

Exit criteria:

退出标准：

- parallel execution shortens time to delivery
  并行执行显著缩短交付时间
- lane conflicts can be detected and resolved clearly
  lane 冲突可清晰检测和解决

## Phase 5: Team-Grade Local Agent Platform / 阶段 5：团队级本地 Agent 平台

Goal:

目标：

Evolve from a personal prototype into a sharable team workflow system.

从个人原型演进到可共享的团队工作流系统。

Scope:

范围：

- shared project memory
  共享项目记忆
- reusable task templates
  可复用任务模板
- replay, audit, and policy management
  回放、审计和策略管理
- team-wide boundary controls
  团队级边界控制

Exit criteria:

退出标准：

- new contributors can benefit from accumulated project memory
  新成员可以直接受益于累积的项目记忆
- teams can operate under consistent policy and review boundaries
  团队能在统一策略和评审边界下稳定协作
