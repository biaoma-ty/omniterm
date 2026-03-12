# Product Design / 产品设计

## 1. Product Definition / 产品定义

OmniTerm is not trying to bolt an LLM onto a terminal. It is trying to turn local development work into a goal-driven AI workbench with visible execution loops.

OmniTerm 的目标不是把 LLM 简单接进终端，而是把本地开发工作升级成一个以目标驱动、执行过程可见的 AI 工作台。

One-line definition:

一句话定义：

> A local-first AI development workbench that turns goals into inspectable execution loops and reusable project memory.  
> 一个本地优先的 AI 开发工作台，把用户目标转成可审计的执行闭环和可复用的项目记忆。

## 2. Why Existing Tools Are Not Enough / 为什么现有方案不够

Current AI coding workflows still split the job across separate surfaces:

当前 AI 编程流程仍然被拆在多个表面之间：

- Chat tools understand prompts, but not the live runtime context.
  聊天工具理解 prompt，但不理解实时运行环境。
- Terminals can execute commands, but do not model intent.
  终端可以执行命令，但不能建模任务意图。
- IDEs can edit files, but usually do not own the full execution loop.
  IDE 可以编辑文件，但通常不掌控完整执行闭环。
- Context often disappears after a conversation instead of becoming long-term working memory.
  上下文往往在单轮对话后消失，无法转成长期工作记忆。

The result is constant manual switching between planning, editing, running, checking, and explaining.

结果是用户仍然需要在规划、修改、运行、验证、解释之间频繁手工切换。

## 3. Core Users / 核心用户

- AI-first engineers who want agents to handle more of the implementation loop.
  希望 agent 接管更多实现闭环的 AI-first 工程师。
- Infra and SRE users who need fast inspection across processes, logs, and environments.
  需要在进程、日志和环境之间快速定位问题的 Infra / SRE 用户。
- Technical PMs or builders who can think in structured tasks but do not want to operate at shell-command level all the time.
  能用结构化任务思考，但不想一直停留在 shell 命令层的技术产品经理或 builder。

## 4. Core Jobs To Be Done / 核心任务

- Accept a goal instead of a low-level command list.
  接收“目标”，而不是低层命令清单。
- Understand the current repository and execution environment before acting.
  在执行前理解当前仓库和运行环境。
- Propose actions with reasoning, risk, and expected validation steps.
  给出带理由、风险和验证方式的行动方案。
- Execute edits and validation steps within defined local boundaries.
  在已定义的本地边界内执行修改和验证。
- Preserve project conventions, decisions, and repeated lessons.
  保留项目约定、历史决策和重复经验。

## 5. Product Principles / 产品原则

- Goal first. Users describe the outcome before the implementation path.
  Goal first。用户先描述结果，再补充实现路径。
- Context is live. Context comes from the workspace, not only from chat history.
  Context is live。上下文来自工作区，而不只是聊天历史。
- Actions are inspectable. Every important action should be explainable and reviewable.
  Actions are inspectable。每个关键动作都应可解释、可审查。
- Memory compounds. Successes and failures should improve future execution.
  Memory compounds。成功和失败都应转成未来可复用经验。
- Human owns boundaries. Permissions, cost, and risk thresholds belong to the user.
  Human owns boundaries。权限、成本和风险边界必须由用户掌控。

## 6. North-Star Experience / 北极星体验

User input:

用户输入：

```text
Double this repository's build speed and give me the lowest-risk rollout plan.
把这个仓库的构建速度提到 2 倍，并给出最小风险改造方案。
```

The system should complete the following loop:

系统应自动完成以下闭环：

1. Inspect the repository, scripts, processes, tests, and constraints.
   检查仓库、脚本、进程、测试和约束。
2. Build task hypotheses and candidate plans.
   生成任务假设和候选方案。
3. Estimate impact, risk, and scope.
   评估收益、风险和影响范围。
4. Ask for permission when needed.
   在必要时申请授权。
5. Apply code or configuration changes.
   修改代码或配置。
6. Run verification steps.
   执行验证步骤。
7. Summarize changes, risks, and next steps.
   总结改动、风险和下一步建议。
8. Save durable lessons into project memory.
   把结论沉淀到项目记忆中。

## 7. Required Capabilities / 必须具备的能力

### 7.1 Workspace Graph / 工作区图谱

The system needs a live model of:

系统需要维护一份实时工作区模型，至少包含：

- File tree and module relationships
  文件树和模块关系
- Running processes and ports
  运行中的进程和端口
- Git state and active changes
  Git 状态和当前改动面
- Build and test entry points
  构建和测试入口
- Service and log relationships
  服务与日志关系

### 7.2 Intent Compilation / 意图编译

Natural language should be compiled into:

自然语言应被编译为：

- task intent / 任务意图
- constraints / 约束条件
- risk level / 风险等级
- required tools / 所需工具
- expected validation criteria / 预期验证标准

### 7.3 Execution Graph / 执行图

This product should not stop at generating a command. It should turn work into a resumable execution graph:

这个产品不能止步于生成命令，而应把任务组织成可恢复的执行图：

- Inspect
- Plan
- Edit
- Run
- Verify
- Explain
- Learn

### 7.4 Local Policy and Safety / 本地策略与安全边界

- Read access should be easy.
  读权限应当默认轻量。
- Write and network actions should be policy-controlled.
  写文件和网络动作应受策略控制。
- High-risk actions should require explicit confirmation.
  高风险动作应要求显式确认。
- Important actions should leave an audit trail.
  关键动作应保留审计轨迹。

### 7.5 Durable Memory / 长期记忆

At minimum:

至少包括：

- Repo memory for project conventions and recurring pitfalls
  仓库记忆，记录项目约定和常见坑
- User memory for preferences and authorization habits
  用户记忆，记录偏好和授权习惯
- Session memory for current goals, assumptions, and unresolved questions
  会话记忆，记录当前目标、假设和待确认项

## 8. MVP Scope / MVP 边界

The first version should stay narrow:

第一版应刻意收窄：

- local-first
  本地优先
- repository-focused
  聚焦代码仓库
- inspect -> plan -> edit -> verify
  优先跑通 inspect -> plan -> edit -> verify
- single user, single repo, single active session
  优先支持单用户、单仓库、单活跃会话
- replayable and interruptible
  必须可回放、可中断

## 9. Success Metrics / 成功指标

- Time from goal to credible plan under 30 seconds
  从目标到可信方案的时间低于 30 秒
- Common repository tasks no longer require manual command authoring most of the time
  高频仓库任务大多数情况下不再需要用户手写命令
- User trust in automatic execution grows over time
  用户对自动执行的信任持续提升
- Repeated explanations and repeated failures decrease because memory improves
  因长期记忆存在而减少重复解释和重复失败

## 10. Moat / 护城河

The moat is not “how many models are plugged in.” The moat is:

护城河不在于“接了多少模型”，而在于：

- a high-quality workspace graph
  高质量工作区图谱
- a recoverable and inspectable execution graph
  可恢复、可审计的执行图
- durable project memory and user memory
  长效的项目记忆和用户记忆
