// Pure analytics and ChartSpec helpers for a single teaching class (`teach`).
import type { ChartSpec } from './chartjs';
import type { Slice } from './unit-dashboard';

type Raw = Record<string, any>;

export interface TeachSummary {
  enrolled: number;
  capacity: number | null;
  occupancyPct: number | null;
  gradedCount: number;
  avgMark: number | null;
  minMark: number | null;
  maxMark: number | null;
  plannedSessions: number;
  realizedSessions: number;
  sessionPct: number | null;
  totalWeight: number;
  gradeDistribution: Slice[];
  markBuckets: { labels: string[]; counts: number[] } | null;
  evaluationWeights: Slice[];
  lecturerSessions: { labels: string[]; planned: number[]; realized: number[] } | null;
  componentAverages: Slice[];
}

const MARK_BUCKET_LABELS = ['< 40', '40–54', '55–69', '70–84', '85–100'] as const;

function toFinite(v: unknown): number | null {
  if (v === null || v === undefined || v === '') return null;
  const n = Number(v);
  return Number.isFinite(n) ? n : null;
}

function bucketIndex(mark: number): number {
  if (mark < 40) return 0;
  if (mark < 55) return 1;
  if (mark < 70) return 2;
  if (mark < 85) return 3;
  return 4;
}

/** Derive KPIs and chart datasets from a single teaching class payload. */
export function summarizeTeach(teach: Raw, opts: { ungradedLabel: string }): TeachSummary {
  const students = (Array.isArray(teach.detail_activities) ? teach.detail_activities : []) as Raw[];
  const lecturers = (Array.isArray(teach.teach_lecturers) ? teach.teach_lecturers : []) as Raw[];
  const evals = (Array.isArray(teach.teach_evaluations) ? teach.teach_evaluations : []) as Raw[];
  const components = (Array.isArray(teach.detail_activity_evaluation_components) ? teach.detail_activity_evaluation_components : []) as Raw[];
  const plannings = (Array.isArray(teach.course_evaluation_plannings) ? teach.course_evaluation_plannings : []) as Raw[];

  const enrolled = toFinite(teach.enrolled_count) ?? students.length;
  const rawCapacity = toFinite(teach.max_member);
  const capacity = rawCapacity !== null && rawCapacity > 0 ? rawCapacity : null;
  const occupancyPct = capacity ? Math.round((enrolled / capacity) * 100) : null;

  // Student marks & letter grades
  const marks: number[] = [];
  const gradeMap = new Map<string, { name: string; count: number; weight: number }>();
  let ungraded = 0;

  for (const s of students) {
    const m = toFinite(s.mark);
    if (m !== null) marks.push(m);
    const label = String(s.grade?.alphabet_code ?? s.grade?.name ?? '').trim();
    if (label) {
      const weight = toFinite(s.grade?.grade) ?? -1;
      const hit = gradeMap.get(label);
      if (hit) hit.count += 1;
      else gradeMap.set(label, { name: label, count: 1, weight });
    } else {
      ungraded += 1;
    }
  }

  const gradedCount = marks.length;
  const avgMark = gradedCount > 0 ? marks.reduce((sum, m) => sum + m, 0) / gradedCount : null;
  const minMark = gradedCount > 0 ? Math.min(...marks) : null;
  const maxMark = gradedCount > 0 ? Math.max(...marks) : null;

  const sortedGrades: Slice[] = [...gradeMap.values()]
    .sort((a, b) => b.weight - a.weight || a.name.localeCompare(b.name))
    .map((g) => ({ name: g.name, value: g.count }));
  const gradeDistribution: Slice[] =
    sortedGrades.length > 0 && ungraded > 0
      ? [...sortedGrades, { name: opts.ungradedLabel, value: ungraded }]
      : sortedGrades;

  let markBuckets: { labels: string[]; counts: number[] } | null = null;
  if (gradedCount > 0) {
    const counts = [0, 0, 0, 0, 0];
    for (const m of marks) counts[bucketIndex(m)] += 1;
    markBuckets = { labels: [...MARK_BUCKET_LABELS], counts };
  }

  // Evaluation weights
  const sortedEvals = evals.slice().sort((a, b) => (Number(a.thread) || 0) - (Number(b.thread) || 0));
  const totalWeight = sortedEvals.reduce((sum, e) => sum + (toFinite(e.evaluation_weight) ?? 0), 0);
  const evaluationWeights: Slice[] = sortedEvals
    .map((e) => ({ name: String(e.name ?? '-'), value: toFinite(e.evaluation_weight) ?? 0 }))
    .filter((e) => e.value > 0);

  // Lecturer planned vs realized sessions
  const plannedSessions = lecturers.reduce((sum, l) => sum + (toFinite(l.planning) ?? 0), 0);
  const realizedSessions = lecturers.reduce((sum, l) => sum + (toFinite(l.realization) ?? 0), 0);
  const sessionPct = plannedSessions > 0 ? Math.round((realizedSessions / plannedSessions) * 100) : null;
  const lecturerSessions =
    lecturers.length > 0 && (plannedSessions > 0 || realizedSessions > 0)
      ? {
          labels: lecturers.map((l) => String(l.name ?? l.code ?? '-')),
          planned: lecturers.map((l) => toFinite(l.planning) ?? 0),
          realized: lecturers.map((l) => toFinite(l.realization) ?? 0),
        }
      : null;

  // Average score per evaluation component (when recorded)
  const planNameById = new Map<string, string>();
  for (const p of plannings) {
    if (p?.id && p?.name) planNameById.set(String(p.id), String(p.name));
  }
  const compStats = new Map<string, { sum: number; count: number }>();
  for (const c of components) {
    const m = toFinite(c.mark);
    if (m === null) continue;
    const name = String(c.name ?? (c.course_evaluation_planning_id ? planNameById.get(String(c.course_evaluation_planning_id)) : '') ?? '').trim();
    if (!name) continue;
    const hit = compStats.get(name);
    if (hit) {
      hit.sum += m;
      hit.count += 1;
    } else {
      compStats.set(name, { sum: m, count: 1 });
    }
  }
  const componentAverages: Slice[] = [...compStats.entries()].map(([name, { sum, count }]) => ({
    name,
    value: Math.round((sum / count) * 10) / 10,
  }));

  return {
    enrolled,
    capacity,
    occupancyPct,
    gradedCount,
    avgMark,
    minMark,
    maxMark,
    plannedSessions,
    realizedSessions,
    sessionPct,
    totalWeight,
    gradeDistribution,
    markBuckets,
    evaluationWeights,
    lecturerSessions,
    componentAverages,
  };
}

/** Vertical bar histogram for student score ranges. */
export function markBucketsSpec(
  buckets: { labels: string[]; counts: number[] },
  label: string,
  format: (n: number) => string,
): ChartSpec {
  return {
    kind: 'bar',
    labels: buckets.labels,
    datasets: [{ label, data: buckets.counts }],
    noLegend: true,
    precision: 0,
    format,
  };
}

/** Grouped bar chart comparing planned vs realized sessions per lecturer. */
export function lecturerSessionsSpec(
  sessions: { labels: string[]; planned: number[]; realized: number[] },
  plannedLabel: string,
  realizedLabel: string,
  format: (n: number) => string,
): ChartSpec {
  return {
    kind: 'bar',
    horizontal: sessions.labels.length > 3,
    labels: sessions.labels,
    datasets: [
      { label: plannedLabel, data: sessions.planned },
      { label: realizedLabel, data: sessions.realized },
    ],
    precision: 0,
    format,
  };
}
