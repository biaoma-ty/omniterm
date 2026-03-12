import {
  applyDashboardAction,
  createDashboardState,
  type DashboardAction,
  type DashboardState,
} from "@omniterm/core";

export class DashboardStore {
  private state: DashboardState = createDashboardState();

  getState(): DashboardState {
    return this.state;
  }

  dispatch(action: DashboardAction): DashboardState {
    this.state = applyDashboardAction(this.state, action);
    return this.state;
  }
}

export const dashboardStore = new DashboardStore();
