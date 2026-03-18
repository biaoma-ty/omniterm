# Architecture

Chinese version: [architecture.zh-CN.md](./architecture.zh-CN.md)

## 1. Current Architecture

The repository now runs by default as one local Rust system split into two cooperating processes:

- `apps/desktop`: native operator surface built with `egui` and `eframe`
- `apps/locald`: local broker for dashboard snapshots, workspace collection, agent sessions, and Rust LSP
- `packages/dashboard-runtime`: authoritative runtime state and reducers behind the broker
- `packages/dashboard-contracts`: shared models for dashboard, workspace, LSP, and agent traffic

Archived reference surfaces still exist, but they are no longer part of the default scripts or default architecture:

- `apps/api`: older Node/Fastify dashboard backend
- `apps/web`: older Rust web dashboard prototype
- `apps/cli`: older concept CLI

## 2. System Layers

### 2.1 Desktop Shell

Responsibilities:

- render the task graph and detail views
- accept commands and local action triggers
- keep execution inspectable in one native window
- own the operator-facing interaction model

### 2.2 Local Broker

Responsibilities:

- expose one local HTTP boundary for desktop, agent, and LSP traffic
- own provider/session orchestration for CLI and API-backed agents
- bridge live repository data into runtime and desktop
- keep optional wrappers off the desktop hot path

### 2.3 Runtime Layer

Responsibilities:

- own the authoritative dashboard state
- reduce action dispatches into next-state transitions
- collect workspace state from git, gh, and other local signals
- provide one place to evolve from mock flow to real execution

### 2.4 Shared Contract Layer

Responsibilities:

- define task, workspace, LSP, review, and agent models
- keep UI and runtime in sync without ad hoc glue structs
- preserve a stable boundary between desktop and locald

## 3. Runtime Flow

```text
Desktop UI event
  -> locald HTTP endpoint
  -> runtime / agent / LSP handler
  -> locald returns next snapshot or event batch
  -> desktop re-renders
```

Dashboard mutations still reduce through `packages/dashboard-runtime`, but desktop no longer talks to that store directly.

## 4. Current Storage Model

State is currently in-memory inside `apps/locald`.

Implications:

- restarting `apps/locald` resets the dashboard and session state
- no event log yet
- no persistent memory yet

This is acceptable for the current prototype stage, but not for a durable local agent runtime.

## 5. Why One Local Broker

This architecture keeps one local broker because:

- desktop, agent, and LSP traffic now need one shared coordination point
- it keeps provider execution and approval logic out of the UI thread
- repository and language-server signals are easier to normalize once
- the system is still local-first without introducing a remote control plane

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

Archived wrappers such as the Node API, web prototype, or concept CLI should remain secondary reference surfaces, not the primary architecture.

## 8. Monorepo Rationale

Monorepo keeps the following in one place:

- shared contracts
- local broker and runtime logic
- desktop iteration speed
- archived wrapper experiments
- future memory and policy modules
