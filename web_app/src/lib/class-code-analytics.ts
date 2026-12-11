// Pure analytics helpers for a single class code (`class-code`) and its teaching classes.
import type { Slice } from './unit-dashboard';

type Raw = Record<string, any>;

export interface ClassCodeSummary {
  teachCount: number;
  lockedCount: number;
  openCount: number;
  capacity: number | null;
  totalEnrolled: number;
  avgEnrolled: number | null;
  avgOccupancyPct: number | null;
  totalCredits: number;
  activityCount: number;
  lockStatus: Slice[];
  enrolledByCourse: Slice[];
  byActivity: Slice[];
  creditsByCourse: Slice[];
}

function num(v: unknown): number {
  if (v === null || v === undefined || v === '') return 0;
  const n = Number(v);
  return Number.isFinite(n) ? n : 0;
}

/** Derive KPIs and chart slices from a class code record and its scheduled teaching classes. */
export function summarizeClassCode(
  classCode: Raw,
  teaches: Raw[],
  labels: { locked: string; open: string },
): ClassCodeSummary {
  const teachCount = teaches.length;
  const rawCap = num(classCode.capacity);
  const capacity = rawCap > 0 ? rawCap : null;

  let lockedCount = 0;
  let totalEnrolled = 0;
  let totalCredits = 0;

  const enrolledByCourse: Slice[] = [];
  const creditsByCourse: Slice[] = [];
  const activityMap = new Map<string, number>();

  for (const t of teaches) {
    if (t.is_lock) lockedCount += 1;
    const enrolled = num(t.enrolled_count);
    const credit = num(t.course?.total_credit);
    totalEnrolled += enrolled;
    totalCredits += credit;

    const courseName = [t.course?.code, t.course?.name ?? t.name].filter(Boolean).join(' ') || '-';
    if (enrolled > 0) enrolledByCourse.push({ name: courseName, value: enrolled });
    if (credit > 0) creditsByCourse.push({ name: courseName, value: credit });

    const actName = String(t.activity?.name ?? '').trim();
    if (actName) activityMap.set(actName, (activityMap.get(actName) ?? 0) + 1);
  }

  const openCount = teachCount - lockedCount;
  const avgEnrolled = teachCount > 0 ? Math.round((totalEnrolled / teachCount) * 10) / 10 : null;
  const avgOccupancyPct = capacity && avgEnrolled !== null && avgEnrolled > 0 ? Math.round((avgEnrolled / capacity) * 100) : null;

  const lockStatus: Slice[] =
    teachCount > 0
      ? [
          { name: labels.locked, value: lockedCount },
          { name: labels.open, value: openCount },
        ].filter((s) => s.value > 0)
      : [];

  enrolledByCourse.sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));
  creditsByCourse.sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));
  const byActivity = [...activityMap.entries()]
    .map(([name, value]) => ({ name, value }))
    .sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));

  return {
    teachCount,
    lockedCount,
    openCount,
    capacity,
    totalEnrolled,
    avgEnrolled,
    avgOccupancyPct,
    totalCredits,
    activityCount: activityMap.size,
    lockStatus,
    enrolledByCourse,
    byActivity,
    creditsByCourse,
  };
}
