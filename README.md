# OmniTerm

Chinese version: [README.zh-CN.md](./README.zh-CN.md)

```text
local-first ai dev workbench
rust desktop frontend + rust local runtime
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
  Rust native desktop UI built with `egui` + `eframe`
- `apps/locald`
  Rust local daemon built with `axum` + `tokio`
- `packages/dashboard-contracts`
  shared Rust models for desktop <-> daemon state

The repository also keeps older reference surfaces:

- `apps/api`
  legacy Node/Fastify backend
- `apps/web`
  legacy Rust web prototype
- `apps/cli`
  minimal CLI prototype

## Runtime Contract

`apps/locald` currently exposes a very small local API:

```text
GET  /health
GET  /api/dashboard
POST /api/dashboard/actions/{action}
```

Current actions:

```text
generate-tests
start-debug
stop-debug
run-all-tests
apply-fix
reset
```

## Architecture

```mermaid
flowchart LR
    User["user"] --> Desktop["apps/desktop"]
    Desktop --> Locald["apps/locald"]
    Desktop --> Contracts["packages/dashboard-contracts"]
    Locald --> Contracts
    Desktop -. reference .-> Web["apps/web"]
    Desktop -. reference .-> CLI["apps/cli"]
    Locald -. reference .-> API["apps/api"]
```

## Repo Map

```text
omniterm/
├── apps/
│   ├── api/                   # legacy Node API
│   ├── cli/                   # minimal CLI prototype
│   ├── desktop/               # native desktop frontend
│   ├── locald/                # local runtime daemon
│   └── web/                   # legacy Rust web frontend
├── packages/
│   ├── core/                  # TS product/domain package
│   └── dashboard-contracts/   # shared Rust contract crate
└── docs/
    ├── product(.zh-CN).md
    ├── architecture(.zh-CN).md
    └── roadmap(.zh-CN).md
```

## Boot

Requirements:

- Node.js 20+
- pnpm 10+
- Rust stable

Clone and run:

```bash
git clone https://github.com/biaoma-ty/omniterm.git
cd omniterm
pnpm install
pnpm dev
```

That starts:

- `apps/locald` on `http://127.0.0.1:8787`
- `apps/desktop` as the native desktop app

Useful commands:

```bash
pnpm dev            # locald + desktop
pnpm dev:desktop    # desktop only
pnpm dev:local      # local daemon only
pnpm dev:cli        # CLI prototype
pnpm dev:api        # Node API reference
pnpm build          # core + Rust workspace + cli
pnpm typecheck      # TS + cargo check --workspace
pnpm start          # local daemon
pnpm start:desktop  # desktop app (release)
```

## What Is Real vs Fake

Real:

- native Rust desktop app
- local Rust daemon
- shared Rust contract layer
- end-to-end local state transitions

Still fake / incomplete:

- persistent storage
- real shell / PTY execution
- repository indexing
- durable memory
- multi-workspace support
- team workflows

## Non-Goals Right Now

- not a cloud IDE
- not a browser-first app
- not a generic chatbot wrapper
- not a production-ready agent runtime yet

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
