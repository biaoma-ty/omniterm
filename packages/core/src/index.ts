export * from "./dashboard.js";

export interface NorthStar {
  title: string;
  statement: string;
  operatingModel: string;
}

export interface CapabilityArea {
  name: string;
  outcome: string;
  primitives: string[];
}

export interface ExecutionStage {
  name: string;
  description: string;
}

export const northStar: NorthStar = {
  title: "Goal-oriented AI Terminal",
  statement:
    "Turn natural-language development goals into inspectable, policy-aware execution loops.",
  operatingModel:
    "The terminal should understand the workspace, choose tools deliberately, execute with proof, and keep durable memory.",
};

export const productPrinciples = [
  "Goal first: accept outcomes before commands.",
  "Context is live: derive state from the workspace, not only chat history.",
  "Actions are inspectable: preview, explain, replay, and audit every mutation.",
  "Memory compounds: convert successful and failed work into reusable project memory.",
  "Human owns boundaries: approval, cost, and risk controls stay explicit.",
  "One surface, many loops: chat, edit, run, and verify should feel continuous.",
];

export const capabilityAreas: CapabilityArea[] = [
  {
    name: "Workspace Graph",
    outcome:
      "Maintain a live model of repositories, files, scripts, git state, processes, and services.",
    primitives: ["file index", "dependency graph", "git lens", "process map"],
  },
  {
    name: "Intent Compiler",
    outcome:
      "Translate user goals into constraints, risk levels, tool plans, and verification criteria.",
    primitives: ["goal parser", "constraint extractor", "risk scorer", "success rubric"],
  },
  {
    name: "Execution Graph",
    outcome:
      "Represent work as resumable steps instead of a single opaque prompt or shell command.",
    primitives: ["inspect", "plan", "edit", "run", "verify", "learn"],
  },
  {
    name: "Durable Memory",
    outcome:
      "Persist repo conventions, user preferences, incident notes, and prior outcomes.",
    primitives: ["event log", "session state", "repo memory cards", "user profile"],
  },
  {
    name: "Policy and Safety",
    outcome:
      "Gate risky operations with explicit policy, approvals, and full auditability.",
    primitives: ["permission model", "risk tiers", "dry run", "audit trail"],
  },
  {
    name: "Multi-Agent Lanes",
    outcome:
      "Split complex work across focused agents and merge their outputs in one control surface.",
    primitives: ["planner lane", "coding lane", "test lane", "review lane"],
  },
];

export const executionLoop: ExecutionStage[] = [
  {
    name: "Observe",
    description: "Collect signals from the repo, shell, processes, ports, and recent changes.",
  },
  {
    name: "Model",
    description: "Construct a workspace graph and bind it to the current goal and constraints.",
  },
  {
    name: "Plan",
    description: "Generate candidate strategies, choose a path, and justify the tradeoff.",
  },
  {
    name: "Simulate",
    description: "Preview likely impact, risks, touched files, and required approvals.",
  },
  {
    name: "Execute",
    description: "Call tools, edit files, run commands, and track every step in an event log.",
  },
  {
    name: "Verify",
    description: "Run tests, lint, builds, or custom checks to prove the result.",
  },
  {
    name: "Learn",
    description: "Persist decisions, failures, shortcuts, and repo-specific knowledge.",
  },
];

function formatLines(items: string[], prefix = "- "): string {
  return items.map((item) => `${prefix}${item}`).join("\n");
}

export function buildBlueprint() {
  return {
    northStar,
    productPrinciples,
    capabilityAreas,
    executionLoop,
  };
}

export function buildMissionPlan(goal: string): string[] {
  const normalizedGoal = goal.trim() || "ship the next meaningful engineering outcome";

  return [
    `Clarify what success looks like for: ${normalizedGoal}.`,
    "Inspect the repository, scripts, git state, and running environment.",
    "Extract constraints such as performance, compatibility, time, and rollback risk.",
    "Generate two or three candidate strategies and rank them by value and risk.",
    "Preview affected files, commands, and verification steps before mutation.",
    "Execute the selected plan with audit-friendly step logging.",
    "Verify the outcome with tests, builds, and targeted spot checks.",
    "Store key findings as repo memory to reduce repeated explanation later.",
  ];
}

export function formatBlueprint(): string {
  const capabilityText = capabilityAreas
    .map(
      (capability) =>
        `${capability.name}\n  outcome: ${capability.outcome}\n  primitives: ${capability.primitives.join(
          ", ",
        )}`,
    )
    .join("\n\n");

  const loopText = executionLoop
    .map((stage, index) => `${index + 1}. ${stage.name}: ${stage.description}`)
    .join("\n");

  return [
    `North Star\n${northStar.statement}\n${northStar.operatingModel}`,
    `Principles\n${formatLines(productPrinciples)}`,
    `Capabilities\n${capabilityText}`,
    `Execution Loop\n${loopText}`,
  ].join("\n\n");
}
