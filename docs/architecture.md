# 技术架构

## 1. 总体判断

第一阶段应优先追求产品闭环和迭代速度，所以建议：

- 外层产品与 agent orchestration 用 TypeScript / Node
- PTY、文件监听、索引、沙箱、性能敏感链路逐步下沉到 Rust
- 存储采用 event log + structured memory，而不是只堆聊天消息

## 2. 系统分层

### 2.1 Interaction Layer

负责统一用户入口：

- CLI / TUI
- 命令面板
- Diff 预览
- 执行确认
- 时间线回放

### 2.2 Agent Runtime

负责一次任务的主循环：

- context assembly
- intent parse
- tool planning
- step execution
- verification
- summarization

建议 runtime 天然支持中断、恢复、重试、分叉。

### 2.3 Workspace Intelligence

负责建立工作区认知：

- 文件与模块索引
- Git 状态追踪
- 进程、端口、日志采集
- 构建与测试入口发现
- 项目规则与约定提取

### 2.4 Tool and Shell Bridge

负责把 agent 意图落成真实动作：

- shell / PTY adapter
- file editor
- git adapter
- search/index adapter
- browser / network adapter
- test runner

### 2.5 Memory System

建议分层存储：

- Event log：记录每个动作、输入、输出、结果
- Session state：当前任务图、确认项、阻塞点
- Repo memory：项目级知识卡片
- User memory：偏好与授权策略

### 2.6 Policy and Safety

这里不能事后补，必须一开始就是一等公民：

- capability-based permission
- command risk scoring
- editable policy file
- dry-run first for dangerous commands
- audit trail for all write and exec actions

## 3. 关键数据结构

### 3.1 Workspace Graph

```text
Workspace
 -> Repositories
 -> Files / Symbols
 -> Commands / Scripts
 -> Processes / Ports
 -> Services / Logs
 -> Git status / Branches
```

### 3.2 Execution Graph

```text
Goal
 -> Hypotheses
 -> Plan steps
 -> Tool calls
 -> File changes
 -> Verification runs
 -> Outcome summary
```

### 3.3 Memory Card

一条高价值记忆应包含：

- subject
- scope
- evidence
- recommended action
- confidence
- expiration strategy

## 4. 推荐代码组织

```text
apps/
  cli/                 # 入口与交互层
packages/
  core/                # 领域模型与产品蓝图
  runtime/             # 未来：agent state machine
  shell-bridge/        # 未来：PTY 与命令执行
  workspace/           # 未来：索引与环境感知
  memory/              # 未来：记忆系统
  policy/              # 未来：权限与风险控制
```

## 5. 模型路由策略

不要把所有事情都交给一个“最大模型”。

建议从一开始就按任务类型路由：

- 大模型：需求理解、方案生成、复杂代码修改、跨文件推理
- 小模型：命令归类、日志摘要、风险初筛、记忆打标
- 非模型算法：文件 diff、依赖图、进程检测、规则匹配

## 6. 执行循环

一次完整任务建议遵循以下状态机：

1. Observe：采集仓库与环境信号
2. Model：构造 workspace graph 和任务约束
3. Plan：生成多方案并排序
4. Simulate：先预测影响范围与风险
5. Execute：按步骤调用工具
6. Verify：运行测试、构建、静态检查
7. Learn：沉淀记忆和偏好

## 7. 为什么是 monorepo

这个产品未来一定会有多个子系统并行演进：

- CLI / TUI
- runtime
- shell bridge
- memory
- plugin SDK

monorepo 能让协议、类型和演进速度保持一致，比拆仓库更适合早期快速试错。

## 8. MVP 技术建议

第一阶段直接采用：

- `pnpm workspace`
- `TypeScript`
- `tsx` 作为开发入口
- `readline` 或后续 `ink` 作为 TUI 起点

先把真实用户闭环跑通，再决定哪些模块需要 Rust 重写。

