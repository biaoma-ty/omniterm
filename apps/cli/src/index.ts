#!/usr/bin/env node

import { createInterface } from "node:readline/promises";
import os from "node:os";
import process from "node:process";
import {
  buildBlueprint,
  buildMissionPlan,
  capabilityAreas,
  executionLoop,
  formatBlueprint,
  northStar,
  productPrinciples,
} from "@omniterm/core";

function printHelp() {
  console.log(`OmniTerm commands

help            Show available commands
vision          Print the product north star
blueprint       Print the full product blueprint
capabilities    List the critical capability areas
loop            Print the execution loop
plan <goal>     Draft a mission plan for a goal
doctor          Print local environment details
json            Print the blueprint as JSON
repl            Start the interactive concept console
`);
}

function printVision() {
  console.log(`${northStar.title}
${northStar.statement}
${northStar.operatingModel}`);
}

function printCapabilities() {
  capabilityAreas.forEach((capability, index) => {
    console.log(
      `${index + 1}. ${capability.name}\n   outcome: ${capability.outcome}\n   primitives: ${capability.primitives.join(
        ", ",
      )}\n`,
    );
  });
}

function printLoop() {
  executionLoop.forEach((stage, index) => {
    console.log(`${index + 1}. ${stage.name}: ${stage.description}`);
  });
}

function printPlan(goal: string) {
  const plan = buildMissionPlan(goal);
  console.log(`Mission plan for: ${goal || "ship the next meaningful engineering outcome"}\n`);
  plan.forEach((step, index) => console.log(`${index + 1}. ${step}`));
}

function printDoctor() {
  console.log(`platform: ${os.platform()} ${os.release()}`);
  console.log(`node: ${process.version}`);
  console.log(`cwd: ${process.cwd()}`);
  console.log(`principles loaded: ${productPrinciples.length}`);
  console.log(`capabilities loaded: ${capabilityAreas.length}`);
}

async function startRepl() {
  const rl = createInterface({
    input: process.stdin,
    output: process.stdout,
  });

  console.log("OmniTerm concept console");
  console.log("Type help for commands. Type exit to leave.\n");

  while (true) {
    const raw = (await rl.question("omniterm> ")).trim();

    if (!raw) {
      continue;
    }

    if (raw === "exit" || raw === "quit") {
      break;
    }

    const [command, ...rest] = raw.split(/\s+/);
    const payload = rest.join(" ");

    switch (command) {
      case "help":
        printHelp();
        break;
      case "vision":
        printVision();
        break;
      case "blueprint":
        console.log(formatBlueprint());
        break;
      case "capabilities":
        printCapabilities();
        break;
      case "loop":
        printLoop();
        break;
      case "plan":
        printPlan(payload);
        break;
      case "doctor":
        printDoctor();
        break;
      case "json":
        console.log(JSON.stringify(buildBlueprint(), null, 2));
        break;
      default:
        console.log(`Unknown command: ${command}`);
        console.log("Try: help");
    }

    console.log("");
  }

  rl.close();
}

async function main() {
  const [command, ...rest] = process.argv.slice(2);
  const payload = rest.join(" ");

  switch (command) {
    case undefined:
    case "repl":
      await startRepl();
      return;
    case "help":
      printHelp();
      return;
    case "vision":
      printVision();
      return;
    case "blueprint":
      console.log(formatBlueprint());
      return;
    case "capabilities":
      printCapabilities();
      return;
    case "loop":
      printLoop();
      return;
    case "plan":
      printPlan(payload);
      return;
    case "doctor":
      printDoctor();
      return;
    case "json":
      console.log(JSON.stringify(buildBlueprint(), null, 2));
      return;
    default:
      console.error(`Unknown command: ${command}`);
      printHelp();
      process.exitCode = 1;
  }
}

void main();
