// Pure analytics and ChartSpec helpers for a single semester campaign activity.
import type { ChartSpec } from './chartjs';
import type { Slice } from './unit-dashboard';

type Raw = Record<string, any>;

export interface ActivitySummary {
  teachCount: number;
  lockedCount: number;
  openCount: number;
  lockedPct: number | null;
  totalEnrolled: number;
  totalCapacity: number | null;
  occupancyPct: number | null;
  totalCredits: number;
  studentTarget: number | null;
  becameStudent: number;
  targetPct: number | null;
  funnel: { labels: string[]; values: number[] } | null;
  lockStatus: Slice[];
  topEnrolled: Slice[];
  byClassCode: Slice[];
}

export interface ActivityLabels {
  target: string;
  candidates: string;
  passed: string;
  enrolled: string;
  transfer: string;
  locked: string;
  open: string;
}

function num(v: unknown): number {
  if (v === null || v === undefined || v === '') return 0;
  const n = Number(v);
  return Number.isFinite(n) ? n : 0;
}

/** Derive KPIs and chart datasets from a unit campaign activity and its teaching classes. */
export function summarizeActivity(activity: Raw, teaches: Raw[], labels: ActivityLabels): ActivitySummary {
  const teachCount = teaches.length;
  let lockedCount = 0;
  let totalEnrolled = 0;
  let capacitySum = 0;
  let totalCredits = 0;

  const enrolledItems: Slice[] = [];
  const classCodeMap = new Map<string, number>();

  for (const t of teaches) {
    if (t.is_lock) lockedCount += 1;
    const enrolled = num(t.enrolled_count);
    const cap = num(t.max_member);
    totalEnrolled += enrolled;
    if (cap > 0) capacitySum += cap;
    totalCredits += num(t.course?.total_credit);

    if (enrolled > 0) {
      const courseText = [t.course?.code, t.course?.name ?? t.name].filter(Boolean).join(' ') || '-';
      const cc = t.class_code?.name ? ` (${t.class_code.name})` : '';
      enrolledItems.push({ name: `${courseText}${cc}`, value: enrolled });
    }

    const ccName = String(t.class_code?.name ?? '').trim();
    if (ccName) {
      classCodeMap.set(ccName, (classCodeMap.get(ccName) ?? 0) + 1);
    }
  }

  const openCount = teachCount - lockedCount;
  const lockedPct = teachCount > 0 ? Math.round((lockedCount / teachCount) * 100) : null;
  const totalCapacity = capacitySum > 0 ? capacitySum : null;
  const occupancyPct = totalCapacity ? Math.round((totalEnrolled / totalCapacity) * 100) : null;

  // Admission & campaign funnel
  const rawTarget = num(activity.student_target);
  const studentTarget = rawTarget > 0 ? rawTarget : null;
  const candidates = num(activity.candidate_number);
  const passed = num(activity.candidate_pass);
  const becameStudent = num(activity.became_student);
  const transfer = num(activity.transfer_student);
  const targetPct = studentTarget ? Math.round((becameStudent / studentTarget) * 100) : null;

  const hasFunnel = rawTarget > 0 || candidates > 0 || passed > 0 || becameStudent > 0 || transfer > 0;
  let funnel: { labels: string[]; values: number[] } | null = null;
  if (hasFunnel) {
    const fl = [labels.target, labels.candidates, labels.passed, labels.enrolled];
    const fv = [rawTarget, candidates, passed, becameStudent];
    if (transfer > 0) {
      fl.push(labels.transfer);
      fv.push(transfer);
    }
    funnel = { labels: fl, values: fv };
  }

  const lockStatus: Slice[] =
    teachCount > 0
      ? [
          { name: labels.locked, value: lockedCount },
          { name: labels.open, value: openCount },
        ].filter((s) => s.value > 0)
      : [];

  const topEnrolled = enrolledItems.sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));
  const byClassCode = [...classCodeMap.entries()]
    .map(([name, value]) => ({ name, value }))
    .sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));

  return {
    teachCount,
    lockedCount,
    openCount,
    lockedPct,
    totalEnrolled,
    totalCapacity,
    occupancyPct,
    totalCredits,
    studentTarget,
    becameStudent,
    targetPct,
    funnel,
    lockStatus,
    topEnrolled,
    byClassCode,
  };
}

/** Vertical bar chart for the activity's admission/campaign conversion funnel. */
export function funnelSpec(
  funnel: { labels: string[]; values: number[] },
  datasetLabel: string,
  format: (n: number) => string,
): ChartSpec {
  return {
    kind: 'bar',
    labels: funnel.labels,
    datasets: [{ label: datasetLabel, data: funnel.values }],
    noLegend: true,
    precision: 0,
    format,
  };
}
