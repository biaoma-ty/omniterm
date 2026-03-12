import cors from "@fastify/cors";
import Fastify from "fastify";
import type { DashboardAction } from "@omniterm/core";
import { dashboardStore } from "./store.js";

const allowedActions: DashboardAction[] = [
  "generate-tests",
  "start-debug",
  "stop-debug",
  "run-all-tests",
  "apply-fix",
  "reset",
];

function isDashboardAction(value: string): value is DashboardAction {
  return allowedActions.includes(value as DashboardAction);
}

export function buildServer() {
  const app = Fastify({
    logger: true,
  });

  void app.register(cors, {
    origin: true,
  });

  app.get("/health", async () => ({
    status: "ok",
    service: "omniterm-api",
  }));

  app.get("/api/dashboard", async () => dashboardStore.getState());

  app.post<{ Params: { action: string } }>(
    "/api/dashboard/actions/:action",
    async (request, reply) => {
      const { action } = request.params;
      if (!isDashboardAction(action)) {
        return reply.code(404).send({
          message: `Unknown dashboard action: ${action}`,
        });
      }

      const state = dashboardStore.dispatch(action);
      return {
        state,
      };
    },
  );

  return app;
}
