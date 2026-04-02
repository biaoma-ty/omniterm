# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

OmniTerm is a local-first AI development workbench prototype. It collapses chat, terminal, and editor into one local system. The default runtime path is: **Desktop (egui) → LocalD (axum HTTP broker) → Runtime (state machine) → Contracts (shared models)**.

## Build & Development Commands

```bash
# Build entire Rust workspace (release)
cargo build --workspace --release

# Run desktop app (debug)
cargo run -p omniterm-desktop

# Run local broker only (debug)
cargo run -p omniterm-locald

# Type check Rust workspace
cargo check --workspace

# Run all Rust tests
cargo test --workspace

# Run tests for a specific crate
cargo test -p omniterm-locald
cargo test -p dashboard-runtime

# Run a single test by name
cargo test -p dashboard-runtime -- set_workspace_root_updates_dashboard_root

# Run locald integration tests only
cargo test -p omniterm-locald --test http_api
```

On Linux, desktop builds require system libraries:
```bash
sudo apt-get install -y libasound2-dev libgl1-mesa-dev libudev-dev libwayland-dev \
  libx11-dev libxcursor-dev libxi-dev libxkbcommon-dev libxrandr-dev \
  libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev
```

Legacy TypeScript surfaces (archived, not in default path):
```bash
pnpm install
pnpm build:legacy        # build archived TS packages
pnpm typecheck:legacy    # check archived TS packages
```

## Architecture

### Crate Dependency Graph

```
apps/desktop (omniterm-desktop)
  └─ apps/locald (omniterm-locald)        [desktop spawns locald as child process]
       └─ packages/dashboard-runtime      [state machine, action reducers, workspace hydration]
            └─ packages/dashboard-contracts [shared serde models, enums, request/response types]
```

### Key Components

**`packages/dashboard-contracts`** — Single `lib.rs` with all shared Rust types. Every struct uses `#[serde(rename_all = "camelCase")]`. Root state type is `DashboardState`, which contains `DetailPanelState` with workspace, tests, coverage, debug, reviews, and pipeline data. Also defines all Agent models (session lifecycle, providers, events, approval) and LSP models (diagnostics, symbols, hover, definitions).

**`packages/dashboard-runtime`** — Redux-style state management. `RuntimeStore` holds `DashboardState` and a `workspace_root`. State transitions via `dispatch(DashboardAction)` → `reduce_dashboard_state(state, action) → new_state`. Key modules:
- `actions.rs` — 8 actions: GenerateTests, StartDebug, StopDebug, RunAllTests, ApplyFix, SyncWorkspace, RequestReview, Reset
- `workspace.rs` — Hydrates state with real git data (runs `git` commands) and local checks (`cargo test`, `cargo check`)
- `seed.rs` — Generates initial/mock dashboard state

**`apps/locald`** — Axum HTTP server (default port 8787). Three service domains:
- Dashboard: `GET /api/dashboard`, `POST /api/dashboard/actions/{action}`, `POST /api/dashboard/workspace`
- Agent: CRUD sessions, event polling (`?since=` cursor), input submission, approval resolution, provider listing/testing
- LSP: `POST /api/lsp/documents/analyze`, `POST /api/lsp/documents/inspect` — delegates to rust-analyzer via LSP stdio protocol
- `agent.rs` — Manages agent providers (CLI/API), session state machine (Queued→Ready→Running→Completed), approval gates
- `lsp.rs` — Spawns rust-analyzer per-request, sends LSP initialize/didOpen/hover/definition requests

**`apps/desktop`** — Native egui/eframe app. `app.rs` is a large monolithic UI file (~4700 lines). Communicates with locald via `LocaldBridge` (HTTP using `ureq`). Auto-launches locald as a child process. Custom dark theme with frameless window.

### Archived Surfaces (not in active build)

`apps/api` (Node/Fastify), `apps/cli` (TS CLI), `apps/web` (Rust/Leptos web frontend), `packages/core` (TS domain) — these are reference implementations, not part of the default `cargo build --workspace`.

## State Flow

All state changes follow: **UI event → HTTP POST to locald → RuntimeStore.dispatch(action) → reducer produces new DashboardState → JSON response → UI update**. The `DashboardAction::from_path(&str)` maps URL path segments to enum variants (e.g., `"run-all-tests"` → `RunAllTests`).

## Agent Session Lifecycle

Sessions progress through: `Queued → Ready → Running → Completed/Failed`. With manual approval policy: `Running → AwaitingApproval → Running` (on approve) or `→ Cancelled` (on reject). Events are polled via `GET /api/agent/sessions/{id}/events?since={last_event_id}`.

## Testing Patterns

- Runtime unit tests use `tempfile::tempdir()` for workspace root isolation
- Locald integration tests (`tests/http_api.rs`) use `build_test_app()` (API-only, no runtime) or `build_runtime_test_app(workspace_root)` with `tower::ServiceExt::oneshot()` — no actual HTTP server needed
- All test assertions use the contract types for deserialization
