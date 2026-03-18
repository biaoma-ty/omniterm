# OmniTerm

Chinese version: [README.zh-CN.md](./README.zh-CN.md)

```text
local-first ai dev workbench
rust desktop shell + local broker + runtime
prototype repo, not production software
```

## Why This Repo Exists

Most "AI coding tools" still split the loop across three disconnected surfaces:

- chat for intent
- terminal for execution
- editor for mutation

This repo is an experiment in collapsing that loop into one local system.

## Current Shape

The repository currently has one real local path:

- `apps/desktop`
  Rust native desktop app built with `egui` + `eframe`
- `apps/locald`
  local broker for dashboard state, agent sessions, workspace signals, and LSP
- `packages/dashboard-runtime`
  authoritative runtime state, workspace collection, and action reducers
- `packages/dashboard-contracts`
  shared Rust models for desktop, locald, and runtime state

The repository also keeps archived reference surfaces:

- `apps/api`
  archived Node/Fastify dashboard prototype
- `apps/web`
  archived Rust web dashboard prototype
- `apps/cli`
  archived concept CLI

## Runtime Contract

The default local contract now flows through `apps/locald`:

```text
desktop -> locald -> runtime
```

State transitions inside the runtime remain action-driven:

```text
snapshot()
dispatch(action)

generate-tests
start-debug
stop-debug
run-all-tests
apply-fix
reset
```

`apps/locald` also owns the live agent session and Rust LSP endpoints used by the current desktop app.

## Architecture

```mermaid
flowchart LR
    User["user"] --> Desktop["apps/desktop"]
    Desktop --> Locald["apps/locald"]
    Locald --> Runtime["packages/dashboard-runtime"]
    Runtime --> Contracts["packages/dashboard-contracts"]
    Desktop -. archived .-> Web["apps/web"]
    Desktop -. archived .-> CLI["apps/cli"]
    Locald -. archived .-> API["apps/api"]
```

## Repo Map

```text
omniterm/
├── apps/
│   ├── api/                   # archived Node API
│   ├── cli/                   # archived CLI prototype
│   ├── desktop/               # native desktop app
│   ├── locald/                # local broker for desktop/runtime/agent/LSP
│   └── web/                   # archived Rust web frontend
├── packages/
│   ├── core/                  # TS product/domain package
│   ├── dashboard-contracts/   # shared Rust contract crate
│   └── dashboard-runtime/     # embedded runtime crate
└── docs/
    ├── product(.zh-CN).md
    ├── architecture(.zh-CN).md
    └── roadmap(.zh-CN).md
```

## Boot

Default runtime requirements:

- Rust stable

Minimal boot:

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
cargo run -p omniterm-desktop
```

Monorepo script path:

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

That starts:

- `apps/desktop` as the native desktop app
- `apps/locald` as the local broker started on demand by desktop

`pnpm` is only needed for monorepo shortcuts and the archived JS surfaces.

Useful commands:

```bash
cargo run -p omniterm-desktop                     # default desktop path
cargo run --manifest-path apps/locald/Cargo.toml # local broker only
pnpm dev            # desktop app
pnpm dev:desktop    # same as pnpm dev
pnpm dev:local      # local broker only
pnpm build          # Rust workspace release build
pnpm typecheck      # cargo check --workspace
pnpm start          # desktop app (release)
pnpm start:desktop  # desktop app (release)
pnpm start:local    # local broker (release)
```

Archived reference surface commands:

```bash
pnpm build:legacy         # legacy TS packages
pnpm dev:legacy:cli       # archived CLI prototype
pnpm dev:legacy:api       # archived Node API prototype
pnpm start:legacy:cli     # archived CLI prototype (release)
pnpm start:legacy:api     # archived Node API prototype
pnpm typecheck:legacy     # legacy TS verification
```

## What Is Real vs Fake

Real:

- native Rust desktop app
- local Rust broker for dashboard, agent, and LSP traffic
- live workspace state from git / gh / rust-analyzer
- shared Rust contract layer
- end-to-end local state transitions with approval-gated agent runs

Still fake / incomplete:

- durable memory and persistent workspace state
- full editor/file-tree/terminal IDE surface
- cross-language indexing beyond the current Rust LSP path
- fine-grained tool-call approval inside provider CLIs
- team workflows and CI-deep integrations

## Non-Goals Right Now

- not a cloud IDE
- not a browser-first app
- not a generic chatbot wrapper
- not a production-ready agent runtime yet
- not a remote multi-service control plane

## Docs

English:

- [Product](./docs/product.md)
- [Architecture](./docs/architecture.md)
- [Roadmap](./docs/roadmap.md)

Chinese:

- [Product](./docs/product.zh-CN.md)
- [Architecture](./docs/architecture.zh-CN.md)
- [Roadmap](./docs/roadmap.zh-CN.md)

## License

Apache-2.0. See [LICENSE](./LICENSE).
