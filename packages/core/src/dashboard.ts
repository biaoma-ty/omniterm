export type TaskStatus = "done" | "running" | "queued";
export type TaskAgent =
  | "Architect"
  | "Frontend"
  | "Backend"
  | "Stylist"
  | "Tester"
  | "DevOps";

export interface TaskGitInfo {
  branch: string;
  merged?: boolean;
  review?: boolean;
}

export interface TaskTestSnapshot {
  pass: number;
  fail: number;
  cov: number;
}

export interface TaskLiveMetric {
  label: string;
  value: string;
  color: string;
  spark?: number[];
}

export interface DashboardTask {
  id: string;
  x: number;
  y: number;
  w?: number;
  nh?: number;
  title: string;
  desc: string;
  status: TaskStatus;
  agent: TaskAgent;
  progress?: number;
  targetProgress?: number;
  git?: TaskGitInfo;
  ts?: TaskTestSnapshot;
  live?: TaskLiveMetric[];
}

export type ConnectionState = "done" | "active" | "pending";

export interface DashboardConnection {
  from: string;
  to: string;
  state: ConnectionState;
}

export interface TestCodeLine {
  n: number;
  t: string;
  hl?: boolean;
}

export type TestStatus = "pass" | "fail" | "pending";

export interface DashboardTest {
  id: number;
  name: string;
  status: TestStatus;
  duration?: string;
  file: string;
  code?: TestCodeLine[];
  error?: string;
  aiAnalysis?: string;
  fix?: string;
  asserts?: string[];
}

export interface CodeLine {
  num: number;
  code: string;
  covered: boolean | null;
  added?: boolean;
  removed?: boolean;
  highlight?: boolean;
}

export interface DebugFrame {
  fn: string;
  file: string;
  line: number;
}

export interface DebugVariable {
  name: string;
  value: string;
  type: string;
  changed?: boolean;
}

export interface DebugScope {
  name: string;
  vars: DebugVariable[];
}

export type ConsoleLineType = "input" | "result" | "warn" | "error";

export interface DebugConsoleLine {
  type: ConsoleLineType;
  text: string;
}

export interface DebugSession {
  active: boolean;
  sourceFile: string;
  pausedLine: number;
  frames: DebugFrame[];
  scopes: DebugScope[];
  consoleLines: DebugConsoleLine[];
}

export interface CoverageFile {
  name: string;
  cov: number;
  map: Array<0 | 1 | null>;
  uncov?: string;
}

export interface CoverageAnalysisItem {
  line: string;
  desc: string;
  priority: "high" | "medium";
}

export interface CoverageSummary {
  statements: number;
  branches: number;
  functions: number;
  lines: number;
  files: CoverageFile[];
  analysis: CoverageAnalysisItem[];
}

export interface ReviewItem {
  id: string;
  file: string;
  line: number;
  severity: "critical" | "suggestion";
  comment: string;
  fix: string;
  resolved?: boolean;
}

export type PipelineStepStatus = "pass" | "warn" | "running" | "queued";

export interface PipelineStep {
  name: string;
  status: PipelineStepStatus;
  time: string;
  icon: string;
  detail?: string;
}

export interface PipelineSummary {
  runNumber: number;
  steps: PipelineStep[];
  totals: {
    total: number;
    passed: number;
    failed: number;
    coverage: number;
  };
  deployUrl: string;
  deployAge: string;
}

export interface DetailPanelState {
  title: string;
  branch: string;
  addedLines: number;
  removedLines: number;
  codeFile: string;
  codeCoverage: number;
  tests: DashboardTest[];
  generatedTests: string[];
  generatedTestsVisible: boolean;
  codeLines: CodeLine[];
  debugSession: DebugSession;
  coverage: CoverageSummary;
  reviewer: string;
  reviews: ReviewItem[];
  pipeline: PipelineSummary;
}

export interface DashboardSummary {
  done: number;
  running: number;
  passed: number;
  total: number;
  failed: number;
  coverage: number;
}

export interface DashboardState {
  productName: string;
  badgeLabel: string;
  spendLabel: string;
  elapsedSeconds: number;
  environmentLabel: string;
  modelLabel: string;
  summary: DashboardSummary;
  selectedTaskId: string;
  tasks: DashboardTask[];
  connections: DashboardConnection[];
  detail: DetailPanelState;
}

export type DashboardAction =
  | "generate-tests"
  | "start-debug"
  | "stop-debug"
  | "run-all-tests"
  | "apply-fix"
  | "reset";

function cloneState(state: DashboardState): DashboardState {
  return JSON.parse(JSON.stringify(state)) as DashboardState;
}

function buildTasks(): DashboardTask[] {
  return [
    {
      id: "analyze",
      x: 30,
      y: 110,
      w: 200,
      nh: 105,
      title: "Analyze",
      desc: "Parse requirements",
      status: "done",
      agent: "Architect",
      git: { branch: "main", merged: true },
    },
    {
      id: "scaffold",
      x: 270,
      y: 95,
      w: 200,
      nh: 115,
      title: "Scaffold",
      desc: "Next.js + Tailwind init",
      status: "done",
      agent: "Backend",
      git: { branch: "feat/scaffold", merged: true },
    },
    {
      id: "sidebar",
      x: 510,
      y: 10,
      w: 200,
      nh: 145,
      title: "Sidebar",
      desc: "Navigation + collapse",
      status: "done",
      agent: "Frontend",
      git: { branch: "feat/sidebar", merged: true },
      ts: { pass: 8, fail: 0, cov: 84 },
    },
    {
      id: "layout",
      x: 510,
      y: 175,
      w: 200,
      nh: 130,
      title: "Layout",
      desc: "Grid + responsive",
      status: "done",
      agent: "Frontend",
      git: { branch: "feat/layout", merged: true },
      ts: { pass: 6, fail: 0, cov: 78 },
    },
    {
      id: "api",
      x: 510,
      y: 325,
      w: 200,
      nh: 130,
      title: "API Layer",
      desc: "Typed endpoints + mock data",
      status: "done",
      agent: "Backend",
      git: { branch: "feat/api", merged: true },
      ts: { pass: 12, fail: 0, cov: 91 },
    },
    {
      id: "cards",
      x: 750,
      y: 30,
      w: 210,
      nh: 195,
      title: "Metric Cards",
      desc: "KPI cards + sparkline",
      status: "running",
      agent: "Frontend",
      targetProgress: 78,
      progress: 72,
      git: { branch: "feat/metric-cards", review: true },
      ts: { pass: 5, fail: 1, cov: 76 },
      live: [
        {
          label: "Lines",
          value: "89",
          color: "#00f0d0",
          spark: [12, 25, 38, 45, 56, 62, 71, 78, 84, 89],
        },
        {
          label: "Tokens",
          value: "2.4k",
          color: "#8e78ff",
          spark: [100, 350, 600, 900, 1200, 1500, 1800, 2000, 2200, 2400],
        },
      ],
    },
    {
      id: "charts",
      x: 750,
      y: 245,
      w: 210,
      nh: 175,
      title: "Charts",
      desc: "Revenue + Users graphs",
      status: "running",
      agent: "Frontend",
      targetProgress: 55,
      progress: 49,
      git: { branch: "feat/charts" },
      ts: { pass: 3, fail: 0, cov: 62 },
      live: [
        {
          label: "Lines",
          value: "67",
          color: "#00f0d0",
          spark: [8, 15, 22, 30, 38, 44, 50, 55, 60, 67],
        },
      ],
    },
    {
      id: "table",
      x: 750,
      y: 440,
      w: 210,
      nh: 155,
      title: "Data Table",
      desc: "Transactions + sort/filter",
      status: "running",
      agent: "Frontend",
      targetProgress: 32,
      progress: 26,
      git: { branch: "feat/table" },
      live: [
        {
          label: "Lines",
          value: "41",
          color: "#00f0d0",
          spark: [5, 10, 15, 20, 25, 28, 32, 35, 38, 41],
        },
      ],
    },
    {
      id: "polish",
      x: 1000,
      y: 200,
      w: 200,
      nh: 100,
      title: "Polish",
      desc: "Animation + theme",
      status: "queued",
      agent: "Stylist",
      git: { branch: "feat/polish" },
    },
    {
      id: "test",
      x: 1000,
      y: 320,
      w: 200,
      nh: 100,
      title: "E2E Test",
      desc: "End-to-end suite",
      status: "queued",
      agent: "Tester",
      git: { branch: "feat/e2e" },
    },
    {
      id: "deploy",
      x: 1240,
      y: 255,
      w: 200,
      nh: 100,
      title: "Deploy",
      desc: "Vercel preview",
      status: "queued",
      agent: "DevOps",
      git: { branch: "main" },
    },
  ];
}

function buildConnections(): DashboardConnection[] {
  return [
    { from: "analyze", to: "scaffold", state: "done" },
    { from: "scaffold", to: "sidebar", state: "done" },
    { from: "scaffold", to: "layout", state: "done" },
    { from: "scaffold", to: "api", state: "done" },
    { from: "layout", to: "cards", state: "active" },
    { from: "api", to: "cards", state: "active" },
    { from: "layout", to: "charts", state: "active" },
    { from: "api", to: "charts", state: "active" },
    { from: "api", to: "table", state: "active" },
    { from: "cards", to: "polish", state: "pending" },
    { from: "charts", to: "polish", state: "pending" },
    { from: "table", to: "polish", state: "pending" },
    { from: "polish", to: "test", state: "pending" },
    { from: "test", to: "deploy", state: "pending" },
  ];
}

function buildTests(): DashboardTest[] {
  return [
    {
      id: 0,
      name: "renders card with correct value",
      status: "pass",
      duration: "12ms",
      file: "MetricCard.test.tsx",
      code: [
        { n: 4, t: 'it("renders card with correct value", () => {' },
        { n: 5, t: "  render(<MetricCard metric={mock} />);" },
        { n: 6, t: '  expect(screen.getByText("12,847"))' },
        { n: 7, t: "    .toBeInTheDocument();" },
        { n: 8, t: "});" },
      ],
      asserts: [
        "Renders without crashing",
        "Shows formatted '12,847'",
        "Correct label 'Revenue'",
      ],
    },
    {
      id: 1,
      name: "negative trend shows red indicator",
      status: "fail",
      duration: "8ms",
      file: "MetricCard.test.tsx",
      code: [
        { n: 10, t: 'it("negative trend shows red", () => {' },
        { n: 11, t: "  const m = { ...mock, trend: -5.2 };" },
        { n: 12, t: "  render(<MetricCard metric={m} />);" },
        { n: 13, t: "  const el = screen.getByTestId(", hl: true },
        { n: 14, t: '    "trend-indicator"', hl: true },
        { n: 15, t: "  );" },
        { n: 16, t: '  expect(el).toHaveClass("text-red-500");' },
        { n: 17, t: "});" },
      ],
      error: `TestingLibraryElementError: Unable to find element
  by: [data-testid="trend-indicator"]

<body>
  <div class="group relative p-4">
    <p class="text-xs">Revenue</p>
    <span class="text-2xl">12,847</span>
    <span class="text-sm">-5.2%</span>
              ↑ missing testid here
  </div>
</body>`,
      aiAnalysis:
        "The trend indicator span exists but is missing the data-testid attribute. The component renders trend text correctly, but the test cannot locate it. This is a component bug, not a test bug.",
      fix: `// MetricCard.tsx line 22:
// Before:
<span className={cn(...)}>

// After:
<span
  data-testid="trend-indicator"
  className={cn(...)}
>`,
    },
    {
      id: 2,
      name: "sparkline renders data points",
      status: "pass",
      duration: "15ms",
      file: "Sparkline.test.tsx",
      asserts: ["SVG has correct viewBox", "Polyline has 10 points", "Gradient fill applied"],
    },
    {
      id: 3,
      name: "handles empty data gracefully",
      status: "pass",
      duration: "4ms",
      file: "MetricCard.test.tsx",
      asserts: ["No crash on empty metric", "Fallback '—' displayed"],
    },
    {
      id: 4,
      name: "hover tooltip shows details",
      status: "pass",
      duration: "22ms",
      file: "MetricCard.test.tsx",
      asserts: ["Tooltip visible on hover", "Full number shown", "Disappears on leave"],
    },
    {
      id: 5,
      name: "responsive at mobile breakpoint",
      status: "pass",
      duration: "18ms",
      file: "MetricCard.test.tsx",
      asserts: ["Full width at <640px", "Sparkline hidden on mobile"],
    },
  ];
}

function buildCodeLines(): CodeLine[] {
  return [
    { num: 1, code: "// MetricCard component", covered: null },
    { num: 2, code: "// Renders a single KPI card with sparkline", covered: null },
    { num: 3, code: "", covered: null },
    { num: 4, code: "interface MetricCardProps {", covered: null },
    { num: 5, code: "  metric: Metric;", covered: null },
    { num: 6, code: "}", covered: null },
    { num: 7, code: "", covered: null },
    { num: 8, code: "export function MetricCard({ metric }: MetricCardProps) {", covered: true, added: true },
    { num: 9, code: "  const trend = metric.trend;", covered: true, added: true },
    { num: 10, code: "  const isPositive = trend >= 0;", covered: true, added: true },
    { num: 11, code: "", covered: null },
    { num: 12, code: "  return (", covered: true, added: true },
    { num: 13, code: '    <div className="group relative p-4 rounded-xl"', covered: true, added: true },
    { num: 14, code: '         border bg-card hover:border-primary/50">', covered: true, added: true },
    { num: 15, code: '      <p className="text-xs text-muted">', covered: true, added: true },
    { num: 16, code: "        {metric.label}", covered: true, added: true },
    { num: 17, code: "      </p>", covered: true },
    { num: 18, code: '      <div className="mt-1 flex items-end gap-2">', covered: true, added: true },
    { num: 19, code: '        <span className="text-2xl font-semibold">', covered: true, added: true },
    { num: 20, code: "          {formatNumber(metric.value)}", covered: true, added: true },
    { num: 21, code: "        </span>", covered: true },
    { num: 22, code: "        <span", covered: true, added: true, highlight: true },
    { num: 23, code: '          className={cn("text-sm",', covered: true, highlight: true },
    { num: 24, code: '            isPositive ? "text-green" : "text-red"', covered: false, highlight: true },
    { num: 25, code: "          )}", covered: false },
    { num: 26, code: "        >", covered: true },
    { num: 27, code: '          {isPositive ? "↑" : "↓"} {Math.abs(trend)}%', covered: false },
    { num: 28, code: "        </span>", covered: true },
    { num: 29, code: "      </div>", covered: true },
    { num: 30, code: '      <div className="mt-3">', covered: true, added: true },
    { num: 31, code: "        <Sparkline data={metric.sparkData} />", covered: true, added: true },
    { num: 32, code: "      </div>", covered: true },
    { num: 33, code: "    </div>", covered: true },
    { num: 34, code: "  );", covered: true },
    { num: 35, code: "}", covered: true },
  ];
}

function buildDebugSession(): DebugSession {
  return {
    active: false,
    sourceFile: "MetricCard.tsx",
    pausedLine: 24,
    frames: [
      { fn: "MetricCard", file: "MetricCard.tsx", line: 24 },
      { fn: "renderWithHooks", file: "react-dom.js", line: 1042 },
      { fn: "mountIndeterminate", file: "react-dom.js", line: 1588 },
    ],
    scopes: [
      {
        name: "Local",
        vars: [
          {
            name: "metric",
            value: '{ label: "Revenue", value: 12847, trend: -5.2 }',
            type: "Metric",
          },
          { name: "trend", value: "-5.2", type: "number", changed: true },
          { name: "isPositive", value: "false", type: "boolean", changed: true },
        ],
      },
      {
        name: "Props",
        vars: [
          {
            name: "metric",
            value: "Metric { label, value, trend, sparkData }",
            type: "Props",
          },
        ],
      },
    ],
    consoleLines: [
      { type: "input", text: "metric.trend" },
      { type: "result", text: "-5.2" },
      { type: "input", text: "isPositive" },
      { type: "result", text: "false" },
      { type: "input", text: "document.querySelector('[data-testid]')" },
      { type: "result", text: "null  // missing testid attribute" },
      { type: "warn", text: "No element with data-testid found" },
    ],
  };
}

function buildCoverage(): CoverageSummary {
  return {
    statements: 82,
    branches: 68,
    functions: 91,
    lines: 76,
    files: [
      {
        name: "MetricCard.tsx",
        cov: 76,
        map: [1, 1, null, null, null, null, null, 1, 1, 1, null, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 0, 1, 1, 1, 1, 1, 1, 1, 1],
        uncov: "L24-25, L27",
      },
      {
        name: "Sparkline.tsx",
        cov: 88,
        map: [1, 1, 1, null, null, 1, 1, 1, 1, 1, 1, 1, 0, 0, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
        uncov: "L13-14 (error boundary)",
      },
    ],
    analysis: [
      {
        line: "L24",
        desc: "negative trend className branch",
        priority: "high",
      },
      {
        line: "L27",
        desc: "trend arrow direction conditional",
        priority: "high",
      },
      {
        line: "L13-14",
        desc: "Sparkline empty data boundary",
        priority: "medium",
      },
    ],
  };
}

function buildReviews(): ReviewItem[] {
  return [
    {
      id: "trend-testid",
      file: "MetricCard.tsx",
      line: 22,
      severity: "critical",
      comment: "Trend span missing data-testid, causing test failure.",
      fix: 'Add data-testid="trend-indicator" to <span>.',
    },
    {
      id: "spark-memo",
      file: "Sparkline.tsx",
      line: 8,
      severity: "suggestion",
      comment: "SVG path recalculates every render. Wrap path generation in useMemo.",
      fix: "const pathD = useMemo(() => calcPath(data), [data]);",
    },
  ];
}

function buildPipeline(): PipelineSummary {
  return {
    runNumber: 17,
    steps: [
      { name: "Install deps", status: "pass", time: "4.2s", icon: "pkg" },
      { name: "TypeScript", status: "pass", time: "2.1s", icon: "ts" },
      { name: "ESLint", status: "pass", time: "1.8s", icon: "lint" },
      { name: "Unit tests", status: "warn", time: "3.4s", icon: "test", detail: "5/6 · 1 fail" },
      { name: "Build", status: "pass", time: "8.7s", icon: "build" },
      { name: "Visual snapshot", status: "running", time: "—", icon: "visual" },
      { name: "Deploy preview", status: "queued", time: "—", icon: "deploy" },
    ],
    totals: {
      total: 6,
      passed: 5,
      failed: 1,
      coverage: 76,
    },
    deployUrl: "saas-dash-feat-cards-a1b2c3.vercel.app",
    deployAge: "12s ago",
  };
}

function buildDetail(): DetailPanelState {
  return {
    title: "Metric Cards",
    branch: "feat/metric-cards",
    addedLines: 89,
    removedLines: 0,
    codeFile: "MetricCard.tsx",
    codeCoverage: 76,
    tests: buildTests(),
    generatedTests: [
      "trend arrow direction matches sign",
      "number countUp animation on change",
      "aria-label present on metric value",
      "visual snapshot regression test",
    ],
    generatedTestsVisible: false,
    codeLines: buildCodeLines(),
    debugSession: buildDebugSession(),
    coverage: buildCoverage(),
    reviewer: "Sonnet",
    reviews: buildReviews(),
    pipeline: buildPipeline(),
  };
}

function deriveSummary(state: DashboardState): DashboardSummary {
  const done = state.tasks.filter((task) => task.status === "done").length;
  const running = state.tasks.filter((task) => task.status === "running").length;
  const passed = state.detail.tests.filter((test) => test.status === "pass").length;
  const total = state.detail.tests.length;
  return {
    done,
    running,
    passed,
    total,
    failed: total - passed,
    coverage: state.detail.coverage.lines,
  };
}

function withDerivedState(state: DashboardState): DashboardState {
  const next = cloneState(state);
  next.summary = deriveSummary(next);
  next.detail.pipeline.totals = {
    total: next.summary.total,
    passed: next.summary.passed,
    failed: next.summary.failed,
    coverage: next.summary.coverage,
  };
  next.detail.codeCoverage = next.summary.coverage;
  return next;
}

export function createDashboardState(): DashboardState {
  return withDerivedState({
    productName: "NEXUS",
    badgeLabel: "TEST + DEBUG",
    spendLabel: "$0.42",
    elapsedSeconds: 47,
    environmentLabel: "Frontend",
    modelLabel: "Opus",
    summary: {
      done: 0,
      running: 0,
      passed: 0,
      total: 0,
      failed: 0,
      coverage: 0,
    },
    selectedTaskId: "cards",
    tasks: buildTasks(),
    connections: buildConnections(),
    detail: buildDetail(),
  });
}

export function generateMissingTests(state: DashboardState): DashboardState {
  const next = cloneState(state);
  next.detail.generatedTestsVisible = true;
  return withDerivedState(next);
}

export function startDebugSession(state: DashboardState): DashboardState {
  const next = cloneState(state);
  next.detail.debugSession.active = true;
  return withDerivedState(next);
}

export function stopDebugSession(state: DashboardState): DashboardState {
  const next = cloneState(state);
  next.detail.debugSession.active = false;
  return withDerivedState(next);
}

export function applyTrendIndicatorFix(state: DashboardState): DashboardState {
  const next = cloneState(state);
  const failingTest = next.detail.tests.find((test) => test.id === 1);
  if (failingTest) {
    const resolvedTest: DashboardTest = {
      ...failingTest,
      status: "pass",
      aiAnalysis: "Resolved. The span now exposes a stable test id and the selector passes.",
      asserts: [
        "Negative trend uses the red utility class",
        'Selector can target `data-testid="trend-indicator"`',
        "Arrow direction flips for negative values",
      ],
    };
    delete resolvedTest.error;
    delete resolvedTest.fix;
    next.detail.tests = next.detail.tests.map((test) => (test.id === failingTest.id ? resolvedTest : test));
  }

  const cardsTask = next.tasks.find((task) => task.id === "cards");
  if (cardsTask?.ts) {
    cardsTask.ts.pass = 6;
    cardsTask.ts.fail = 0;
    cardsTask.ts.cov = 84;
    cardsTask.progress = 78;
  }

  next.detail.codeLines = next.detail.codeLines.map((line) => {
    switch (line.num) {
      case 22:
        return {
          ...line,
          code: '        <span data-testid="trend-indicator"',
          highlight: false,
        };
      case 24:
      case 23:
      case 25:
      case 27:
        return { ...line, covered: true, highlight: false };
      default:
        return line;
    }
  });

  next.detail.coverage = {
    ...next.detail.coverage,
    statements: 87,
    branches: 82,
    functions: 91,
    lines: 84,
    files: next.detail.coverage.files.map((file) => {
      if (file.name !== "MetricCard.tsx") {
        return file;
      }
      const { uncov: _uncov, ...rest } = file;
      const map = [...file.map];
      map[23] = 1;
      map[24] = 1;
      map[26] = 1;
      return {
        ...rest,
        cov: 84,
        map,
      };
    }),
    analysis: next.detail.coverage.analysis.filter((item) => item.line !== "L24" && item.line !== "L27"),
  };

  next.detail.reviews = next.detail.reviews.map((review) =>
    review.id === "trend-testid" ? { ...review, resolved: true } : review,
  );

  next.detail.pipeline.steps = next.detail.pipeline.steps.map((step) => {
    if (step.name === "Unit tests") {
      return { ...step, status: "pass", detail: "6/6 · all green", time: "2.9s" };
    }
    if (step.name === "Visual snapshot") {
      return { ...step, status: "pass", time: "4.1s" };
    }
    if (step.name === "Deploy preview") {
      return { ...step, status: "running", time: "starting" };
    }
    return step;
  });

  next.detail.pipeline.deployAge = "just now";
  return withDerivedState(next);
}

export function runAllTests(state: DashboardState): DashboardState {
  const next = cloneState(state);
  next.detail.pipeline.runNumber += 1;
  next.detail.pipeline.steps = next.detail.pipeline.steps.map((step) => {
    if (step.name === "Unit tests") {
      const failed = next.detail.tests.some((test) => test.status === "fail");
      return {
        ...step,
        status: failed ? "warn" : "pass",
        detail: failed ? "5/6 · 1 fail" : "6/6 · all green",
        time: failed ? "3.4s" : "2.9s",
      };
    }
    return step;
  });
  return withDerivedState(next);
}

export function applyDashboardAction(
  state: DashboardState,
  action: DashboardAction,
): DashboardState {
  switch (action) {
    case "generate-tests":
      return generateMissingTests(state);
    case "start-debug":
      return startDebugSession(state);
    case "stop-debug":
      return stopDebugSession(state);
    case "run-all-tests":
      return runAllTests(state);
    case "apply-fix":
      return applyTrendIndicatorFix(state);
    case "reset":
      return createDashboardState();
    default:
      return state;
  }
}
