# Product Design

Chinese version: [product.zh-CN.md](./product.zh-CN.md)

## 1. Product Definition

OmniTerm is not trying to bolt an LLM onto a terminal. It is trying to turn local development work into a goal-driven AI workbench with visible execution loops.

One-line definition:

> A local-first AI development workbench that turns goals into inspectable execution loops and reusable project memory.

## 2. Why Existing Tools Are Not Enough

Current AI coding workflows still split the job across separate surfaces:

- Chat tools understand prompts, but not the live runtime context
- Terminals can execute commands, but do not model intent
- IDEs can edit files, but usually do not own the full execution loop
- Context often disappears after a conversation instead of becoming long-term working memory

The result is constant manual switching between planning, editing, running, checking, and explaining.

## 3. Core Users

- AI-first engineers who want agents to handle more of the implementation loop
- Infra and SRE users who need fast inspection across processes, logs, and environments
- Technical PMs or builders who can think in structured tasks but do not want to operate at shell-command level all the time

## 4. Core Jobs To Be Done

- Accept a goal instead of a low-level command list
- Understand the current repository and execution environment before acting
- Propose actions with reasoning, risk, and expected validation steps
- Execute edits and validation steps within defined local boundaries
- Preserve project conventions, decisions, and repeated lessons

## 5. Product Principles

- Goal first
- Context is live
- Actions are inspectable
- Memory compounds
- Human owns boundaries

## 6. North-Star Experience

User input:

```text
Double this repository's build speed and give me the lowest-risk rollout plan.
```

The system should complete the following loop:

1. Inspect the repository, scripts, processes, tests, and constraints
2. Build task hypotheses and candidate plans
3. Estimate impact, risk, and scope
4. Ask for permission when needed
5. Apply code or configuration changes
6. Run verification steps
7. Summarize changes, risks, and next steps
8. Save durable lessons into project memory

## 7. Required Capabilities

### 7.1 Workspace Graph

The system needs a live model of:

- File tree and module relationships
- Running processes and ports
- Git state and active changes
- Build and test entry points
- Service and log relationships

### 7.2 Intent Compilation

Natural language should be compiled into:

- task intent
- constraints
- risk level
- required tools
- expected validation criteria

### 7.3 Execution Graph

This product should not stop at generating a command. It should turn work into a resumable execution graph:

- Inspect
- Plan
- Edit
- Run
- Verify
- Explain
- Learn

### 7.4 Local Policy and Safety

- Read access should be easy
- Write and network actions should be policy-controlled
- High-risk actions should require explicit confirmation
- Important actions should leave an audit trail

### 7.5 Durable Memory

At minimum:

- Repo memory for project conventions and recurring pitfalls
- User memory for preferences and authorization habits
- Session memory for current goals, assumptions, and unresolved questions

## 8. MVP Scope

The first version should stay narrow:

- local-first
- repository-focused
- inspect -> plan -> edit -> verify
- single user, single repo, single active session
- replayable and interruptible

## 9. Success Metrics

- Time from goal to credible plan under 30 seconds
- Common repository tasks no longer require manual command authoring most of the time
- User trust in automatic execution grows over time
- Repeated explanations and repeated failures decrease because memory improves

## 10. Moat

The moat is not how many models are plugged in. The moat is:

- a high-quality workspace graph
- a recoverable and inspectable execution graph
- durable project memory and user memory
