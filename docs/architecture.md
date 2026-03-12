# Architecture

Chinese version: [architecture.zh-CN.md](./architecture.zh-CN.md)

## 1. Current Architecture

The repository currently runs as a local desktop system with two primary Rust components:

- `apps/desktop`: native desktop UI built with `egui` and `eframe`
- `apps/locald`: local daemon built with `axum` and `tokio`

Shared data contracts live in:

- `packages/dashboard-contracts`

Legacy reference implementations still exist for comparison and migration experiments:

- `apps/api` for the older Node/Fastify backend
- `apps/web` for the older Rust web prototype
- `apps/cli` for the minimal CLI surface

## 2. System Layers

### 2.1 Desktop Interaction Layer

Responsibilities:

- Render the task graph and detail views
- Accept user commands and action triggers
- Present runtime state in a reviewable surface
- Keep the user in control of local execution

### 2.2 Local Runtime Layer

Responsibilities:

- Serve dashboard state
- Receive local action requests
- Mutate workflow state
- Expose a simple local HTTP interface

### 2.3 Shared Contract Layer

Responsibilities:

- Define task, test, coverage, debug, and review models
- Keep desktop and daemon in sync
- Provide a stable serialization boundary

## 3. Runtime Flow

```text
Desktop UI
  -> GET /api/dashboard
  -> render state
  -> POST /api/dashboard/actions/{action}
  -> daemon reduces state
  -> daemon returns next state
  -> desktop re-renders
```

## 4. Current Storage Model

State is currently in-memory only.

Implications:

- Restarting `locald` resets the dashboard state
- No event log yet
- No persistent memory yet

This is acceptable for the current prototype stage, but not for a durable local agent runtime.

## 5. Why Desktop-First

Desktop-first is a better fit than a browser surface for this project because:

- local process awareness matters
- future shell and PTY integration should stay close to the operating system
- debugging, inspection, and review workflows benefit from a persistent native window
- a local AI workbench should not depend on browser-only assumptions

## 6. Recommended Next Modules

Near-term candidates:

- `packages/runtime` or `apps/runtime` for a real execution state machine
- `packages/memory` for durable repo and session memory
- `packages/policy` for command policy and risk scoring
- `packages/workspace` for repository indexing and live workspace signals

## 7. Target Future Direction

The current architecture is a UI-driven prototype. The long-term target should be:

1. Desktop UI as the operator surface
2. Local runtime as the authoritative execution engine
3. Durable memory and event log as first-class system components
4. Real shell, repository, and policy integrations replacing mock workflow transitions

## 8. Monorepo Rationale

Monorepo keeps the following in one place:

- shared contracts
- local tooling
- CLI, daemon, and desktop iteration speed
- future runtime and memory modules
