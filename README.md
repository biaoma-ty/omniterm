# OmniTerm

Chinese version: [README.zh-CN.md](./README.zh-CN.md)

```text
local-first ai dev workbench
single rust desktop shell + embedded runtime
prototype repo, not production software
```

## Why This Repo Exists

Most "AI coding tools" still split the loop across three disconnected surfaces:

- chat for intent
- terminal for execution
- editor for mutation

This repo is an experiment in collapsing that loop into one local system.

## Current Shape

The repository currently has one real default path:

- `apps/desktop`
  Rust native desktop app built with `egui` + `eframe`
- `packages/dashboard-runtime`
  embedded in-process runtime store, seed data, and reducers
- `packages/dashboard-contracts`
  shared Rust models for UI and runtime state

The repository also keeps older reference surfaces:

- `apps/locald`
  legacy HTTP wrapper around the same runtime
- `apps/api`
  legacy Node/Fastify backend
- `apps/web`
  legacy Rust web prototype
- `apps/cli`
  minimal CLI prototype

## Runtime Contract

The default runtime contract is in-process and action-driven:

```text
snapshot()
dispatch(action)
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

If you explicitly run `apps/locald`, it exposes the same state machine over local HTTP for compatibility experiments.

## Architecture

```mermaid
flowchart LR
    User["user"] --> Desktop["apps/desktop"]
    Desktop --> Runtime["packages/dashboard-runtime"]
    Runtime --> Contracts["packages/dashboard-contracts"]
    Locald["apps/locald (legacy)"] -. wraps .-> Runtime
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
│   ├── desktop/               # native desktop app
│   ├── locald/                # legacy HTTP wrapper
│   └── web/                   # legacy Rust web frontend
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
- the embedded runtime inside the same process

`pnpm` is only needed for legacy JS packages and repo-wide verification scripts.

Useful commands:

```bash
cargo run -p omniterm-desktop                     # pure Rust default path
cargo run --manifest-path apps/locald/Cargo.toml # legacy HTTP wrapper
pnpm dev            # desktop app with embedded runtime
pnpm dev:desktop    # same as pnpm dev
pnpm dev:local      # legacy local daemon wrapper
pnpm dev:cli        # CLI prototype
pnpm dev:api        # Node API reference
pnpm build          # core + Rust workspace + cli
pnpm typecheck      # TS + cargo check --workspace
pnpm start          # desktop app (release)
pnpm start:desktop  # desktop app (release)
pnpm start:local    # legacy daemon wrapper (release)
```

## What Is Real vs Fake

Real:

- native Rust desktop app
- embedded Rust runtime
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
- not a multi-process system by default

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
