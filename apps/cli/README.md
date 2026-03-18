# `apps/cli`

This package is an archived concept CLI.

It prints product concepts and does not participate in the current desktop, local broker, or agent session flow.

Current replacement:

- desktop operator surface: `apps/desktop`
- local broker and agent runtime: `apps/locald`

If you need to run it explicitly for reference, use the legacy root scripts:

```bash
pnpm dev:legacy:cli
pnpm start:legacy:cli
pnpm typecheck:legacy
```
