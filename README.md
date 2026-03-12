# OmniTerm

Chinese version: [README.zh-CN.md](./README.zh-CN.md)

OmniTerm is a local-first AI development workbench prototype built around a Rust desktop application and a Rust local runtime.

## What It Is

OmniTerm is not a browser chat wrapper around shell commands. It is an attempt to make local software work visible, reviewable, and operable through a desktop-native AI surface.

Today the project focuses on:

- A native desktop UI for task orchestration
- A local daemon for workflow state and actions
- Shared Rust contracts across the local stack

## Current Scope

- Task DAG view with progress, dependencies, and per-node status
- Detail panels for code, tests, debug, coverage, review, and CI/CD
- Local actions such as generating tests, starting debug, applying fixes, and re-running checks
- A local HTTP daemon that serves dashboard state and action transitions

## Architecture At A Glance

```mermaid
flowchart LR
    User["User"] --> Desktop["apps/desktop<br/>Rust + egui/eframe"]
    Desktop --> Locald["apps/locald<br/>Rust + axum"]
    Locald --> Contracts["packages/dashboard-contracts<br/>shared Rust models"]
    Desktop --> Contracts
    Desktop -. reference .-> Web["apps/web<br/>legacy web prototype"]
    Desktop -. reference .-> CLI["apps/cli<br/>minimal CLI prototype"]
    Locald -. reference .-> API["apps/api<br/>legacy Node API"]
```

## Tech Stack

- Desktop UI: Rust, `egui`, `eframe`
- Local runtime: Rust, `axum`, `tokio`
- Shared contracts: Rust, `serde`
- Workspace tooling: `pnpm`, Cargo workspace
- Legacy references: TypeScript CLI, Node API, Rust Web prototype

## Repository Layout

```text
omniterm/
├── apps/api                     # Node/Fastify reference implementation
├── apps/cli                     # Minimal CLI prototype
├── apps/desktop                 # Rust native desktop frontend
├── apps/locald                  # Rust local daemon
├── apps/web                     # Legacy Rust web prototype
├── packages/core                # TS product/domain package
├── packages/dashboard-contracts # Shared Rust contracts
└── docs                         # Product, architecture, and roadmap
```

## Quick Start

### Requirements

- Node.js 20+
- pnpm 10+
- Rust stable

### Local Development

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

This starts:

- `apps/locald` on `http://127.0.0.1:8787`
- `apps/desktop` as the native desktop application

## Common Commands

```bash
pnpm dev            # Start locald + desktop
pnpm dev:desktop    # Start desktop only
pnpm dev:local      # Start local daemon only
pnpm dev:cli        # Start the CLI prototype
pnpm dev:api        # Start the Node API reference
pnpm build          # Build core + Rust workspace + cli
pnpm typecheck      # TS typecheck + cargo check --workspace
pnpm start          # Start the local daemon
pnpm start:desktop  # Start the desktop app in release mode
```

## Current Status

This repository is still a prototype, not a production release.

What is real now:

- Rust desktop app
- Rust local daemon
- Shared Rust contract layer
- A workspace structure ready for future runtime modules

What is still missing:

- Persistent state storage
- Real shell / PTY execution
- Repository indexing and durable memory
- Multi-workspace and team workflows

## Design Docs

- [Product](./docs/product.md)
- [Architecture](./docs/architecture.md)
- [Roadmap](./docs/roadmap.md)

Chinese documents:

- [Product (Chinese)](./docs/product.zh-CN.md)
- [Architecture (Chinese)](./docs/architecture.zh-CN.md)
- [Roadmap (Chinese)](./docs/roadmap.zh-CN.md)

## License

Licensed under the [Apache License 2.0](./LICENSE).
