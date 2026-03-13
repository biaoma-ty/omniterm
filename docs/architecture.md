# Architecture

Chinese version: [architecture.zh-CN.md](./architecture.zh-CN.md)

## 1. Current Architecture

The repository now runs by default as a single local desktop process:

- `apps/desktop`: native desktop shell built with `egui` and `eframe`
- `packages/dashboard-runtime`: embedded runtime store, seed state, and reducers
- `packages/dashboard-contracts`: shared models for tasks, tests, coverage, debug, and review state

Legacy reference surfaces still exist for compatibility and migration experiments:

- `apps/locald`: optional HTTP wrapper around the same runtime
- `apps/api`: older Node/Fastify backend
- `apps/web`: older Rust web prototype
- `apps/cli`: minimal CLI surface

## 2. System Layers

### 2.1 Desktop Shell

Responsibilities:

- render the task graph and detail views
- accept commands and local action triggers
- keep execution inspectable in one native window
- own the operator-facing interaction model

### 2.2 Embedded Runtime

Responsibilities:

- own the authoritative dashboard state
- reduce action dispatches into next-state transitions
- keep the prototype deterministic and local-first
- provide one place to evolve from mock flow to real execution

### 2.3 Shared Contract Layer

Responsibilities:

- define task, test, coverage, debug, review, and pipeline models
- keep UI and runtime in sync without ad hoc glue structs
- preserve a stable boundary for optional wrappers such as `apps/locald`

## 3. Runtime Flow

```text
Desktop UI event
  -> dispatch(action)
  -> embedded runtime reduces state
  -> runtime returns next snapshot
  -> desktop re-renders
```

If `apps/locald` is run explicitly, it just forwards HTTP requests into the same runtime store.

## 4. Current Storage Model

State is currently in-memory only, inside the desktop process.

Implications:

- restarting the desktop app resets the dashboard state
- no event log yet
- no persistent memory yet

This is acceptable for the current prototype stage, but not for a durable local agent runtime.

## 5. Why Single Process

Single-process is the default because:

- the current runtime is still lightweight and synchronous
- removing local HTTP and daemon orchestration cuts unnecessary complexity
- shell, PTY, and repository signals will eventually live close to the native process anyway
- one process is easier to inspect, package, and reason about during prototype iteration

## 6. Recommended Next Modules

Near-term candidates:

- `packages/memory` for durable repo and session memory
- `packages/policy` for command policy and risk scoring
- `packages/workspace` for repository indexing and live workspace signals
- execution modules inside `packages/dashboard-runtime` for real shell and verification flows

## 7. Target Future Direction

The current architecture is still a UI-driven prototype. The long-term target should be:

1. Desktop shell as the operator surface
2. Embedded runtime as the authoritative execution engine
3. Durable memory and event log as first-class system components
4. Real shell, repository, and policy integrations replacing mock workflow transitions

Optional wrappers such as local HTTP or CLI should remain secondary surfaces, not the primary architecture.

## 8. Monorepo Rationale

Monorepo keeps the following in one place:

- shared contracts
- embedded runtime logic
- desktop iteration speed
- legacy wrapper experiments
- future memory and policy modules
