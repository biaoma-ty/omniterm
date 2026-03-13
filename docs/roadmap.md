# Roadmap

Chinese version: [roadmap.zh-CN.md](./roadmap.zh-CN.md)

## Phase 0: Foundation

Goal:

Turn the concept into a workspace that can keep evolving.

Scope:

- establish the monorepo and shared contracts
- define the single-desktop + embedded-runtime default architecture
- document product direction, architecture, and roadmap

Exit criteria:

- the desktop app starts locally
- embedded runtime transitions work without external services
- core docs are usable
- the repository can support future packages without rework

## Phase 1: Repo-Aware Runtime

Goal:

Make the system understand a real local repository instead of only serving mock state.

Scope:

- detect package manager, scripts, and test entry points
- collect Git status and branch context
- build a first workspace graph
- replace part of the static dashboard with real repository facts

Exit criteria:

- the app can explain why it knows something about the repo
- actions can reference real repository state, not only assumptions

## Phase 2: Agentic Execution

Goal:

Upgrade from "can suggest" to "can execute and verify."

Scope:

- introduce a resumable execution graph
- support file edits and command execution
- support approval gates and risk levels
- run build, test, and lint verification automatically

Exit criteria:

- at least three common development tasks can complete end to end
- failure paths are recoverable and success paths are replayable

## Phase 3: Durable Memory

Goal:

Stop treating each session like a fresh start.

Scope:

- add event log and session history
- store repo conventions and recurring lessons
- preserve user preferences and approval patterns

Exit criteria:

- the system can reuse prior knowledge across sessions
- repeated explanations and repeated mistakes drop measurably

## Phase 4: Multi-Lane Execution

Goal:

Move from one assistant thread to coordinated lanes for code, test, research, and review.

Scope:

- coordinator lane for planning
- dedicated lanes for coding, testing, and review
- merged outputs in a single operator surface
- per-lane budget, policy, and context isolation

Exit criteria:

- parallel execution shortens time to delivery
- lane conflicts can be detected and resolved clearly

## Phase 5: Team-Grade Local Agent Platform

Goal:

Evolve from a personal prototype into a sharable team workflow system.

Scope:

- shared project memory
- reusable task templates
- replay, audit, and policy management
- team-wide boundary controls

Exit criteria:

- new contributors can benefit from accumulated project memory
- teams can operate under consistent policy and review boundaries
