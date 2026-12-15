// Pure analytics helpers and ChartSpec builders for the rectorat institution dashboard.
import { periodLabel, totalsPerCategory } from './analytics';
import type { ChartSpec } from './chartjs';
import type { LineData, Slice } from './unit-dashboard';

/** Standard maximum ideal lecturer-to-student ratio (1 lecturer : 30 active students). */
export const MAX_IDEAL_LECTURER_STUDENT_RATIO = 30;

export const isIdealLecturerStudentRatio = (ratio: number) => ratio <= MAX_IDEAL_LECTURER_STUDENT_RATIO;

export interface ProgramMetrics {
  id: string;
  name: string;
  code: string;
  education: string;
  parent: string;
  active: boolean;
  feederSynced: boolean;
  loaded: boolean;
  students: number;
  /** Active student headcount used for lecturer-to-student ratio (defaults to `students` when omitted). */
  activeStudents?: number;
  courses: number;
  credits: number;
  curricula: number;
  staff: number;
  gpa: number | null;
  gpaPrev: number | null;
  lecturers: number;
  studentLecturerRatio: number | null;
}

export interface FacultyRollup {
  name: string;
  programs: number;
  students: number;
  lecturers: number;
  courses: number;
  credits: number;
  weightedGpa: number | null;
  ratio: number | null;
}

export interface EducationRollup {
  name: string;
  programs: number;
  students: number;
  lecturers: number;
  courses: number;
  credits: number;
  weightedGpa: number | null;
}

export interface ExecutiveInsights {
  largestProgram: { name: string; students: number; sharePct: number } | null;
  highestGpaProgram: { name: string; gpa: number } | null;
  highestRatioProgram: { name: string; ratio: number; students: number; lecturers: number } | null;
  avgCreditsPerCourse: number | null;
  activeRatePct: number;
  feederSyncPct: number;
}

const round1 = (n: number) => Math.round(n * 10) / 10;

function computeWeightedGpa(rows: ProgramMetrics[]): number | null {
  let num = 0;
  let den = 0;
  let simpleSum = 0;
  let simpleCount = 0;
  for (const r of rows) {
    if (r.gpa === null || r.gpa <= 0) continue;
    simpleSum += r.gpa;
    simpleCount++;
    if (r.students > 0) {
      num += r.gpa * r.students;
      den += r.students;
    }
  }
  if (den > 0) return num / den;
  return simpleCount > 0 ? simpleSum / simpleCount : null;
}

/** Rolls up study programs by their parent unit (Faculty), sorted by student headcount. */
export function groupProgramsByFaculty(programs: ProgramMetrics[], fallbackLabel: string): FacultyRollup[] {
  const by = new Map<string, ProgramMetrics[]>();
  for (const p of programs) {
    const key = p.parent.trim() || fallbackLabel;
    const list = by.get(key);
    if (list) list.push(p);
    else by.set(key, [p]);
  }
  return [...by.entries()]
    .map(([name, rows]) => {
      const students = rows.reduce((s, r) => s + r.students, 0);
      const activeStudents = rows.reduce((s, r) => s + (r.activeStudents ?? r.students), 0);
      const lecturers = rows.reduce((s, r) => s + r.lecturers, 0);
      return {
        name,
        programs: rows.length,
        students,
        lecturers,
        courses: rows.reduce((s, r) => s + r.courses, 0),
        credits: rows.reduce((s, r) => s + r.credits, 0),
        weightedGpa: computeWeightedGpa(rows),
        ratio: lecturers > 0 && activeStudents > 0 ? round1(activeStudents / lecturers) : null,
      };
    })
    .sort((a, b) => b.students - a.students || b.programs - a.programs || a.name.localeCompare(b.name));
}

/** Rolls up study programs by their education level (Jenjang: S1, D3, S2, etc.), sorted by students. */
export function groupProgramsByEducation(programs: ProgramMetrics[], fallbackLabel: string): EducationRollup[] {
  const by = new Map<string, ProgramMetrics[]>();
  for (const p of programs) {
    const key = p.education.trim() || fallbackLabel;
    const list = by.get(key);
    if (list) list.push(p);
    else by.set(key, [p]);
  }
  return [...by.entries()]
    .map(([name, rows]) => ({
      name,
      programs: rows.length,
      students: rows.reduce((s, r) => s + r.students, 0),
      lecturers: rows.reduce((s, r) => s + r.lecturers, 0),
      courses: rows.reduce((s, r) => s + r.courses, 0),
      credits: rows.reduce((s, r) => s + r.credits, 0),
      weightedGpa: computeWeightedGpa(rows),
    }))
    .sort((a, b) => b.students - a.students || b.programs - a.programs || a.name.localeCompare(b.name));
}

/** Sums each named series across all periods in a LineData (e.g. total registrants per gender). */
export function seriesTotals(line: LineData | null): Slice[] {
  if (!line) return [];
  return line.series
    .map((s) => ({
      name: s.name,
      value: s.values.reduce((acc, v) => acc + (v > 0 ? v : 0), 0),
    }))
    .filter((s) => s.value > 0)
    .sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));
}

export interface GpaTierLabels {
  cumLaude: string;
  veryGood: string;
  good: string;
  needsAttention: string;
}

/** Groups study programs with recorded GPA into four academic excellence tiers. */
export function gpaTierDistribution(programs: ProgramMetrics[], labels: GpaTierLabels): Slice[] {
  let cumLaude = 0;
  let veryGood = 0;
  let good = 0;
  let needsAttention = 0;
  for (const p of programs) {
    if (p.gpa === null || p.gpa <= 0) continue;
    if (p.gpa >= 3.5) cumLaude++;
    else if (p.gpa >= 3.0) veryGood++;
    else if (p.gpa >= 2.5) good++;
    else needsAttention++;
  }
  return [
    { name: labels.cumLaude, value: cumLaude },
    { name: labels.veryGood, value: veryGood },
    { name: labels.good, value: good },
    { name: labels.needsAttention, value: needsAttention },
  ].filter((s) => s.value > 0);
}

/** Computes executive highlight cards from per-program metrics and institution totals. */
export function computeExecutiveInsights(
  programs: ProgramMetrics[],
  totals: { programs: number; active: number; feederSynced: number; students: number; courses: number; credits: number },
): ExecutiveInsights {
  const byStudents = [...programs].filter((p) => p.students > 0).sort((a, b) => b.students - a.students);
  const topStudent = byStudents[0] ?? null;
  const largestProgram = topStudent
    ? {
        name: topStudent.name,
        students: topStudent.students,
        sharePct: totals.students > 0 ? round1((topStudent.students / totals.students) * 100) : 0,
      }
    : null;

  const byGpa = [...programs].filter((p) => p.gpa !== null && p.gpa > 0).sort((a, b) => (b.gpa as number) - (a.gpa as number));
  const topGpa = byGpa[0] ?? null;
  const highestGpaProgram = topGpa ? { name: topGpa.name, gpa: topGpa.gpa as number } : null;

  const byRatio = [...programs]
    .filter((p) => p.studentLecturerRatio !== null && p.studentLecturerRatio > 0)
    .sort((a, b) => (b.studentLecturerRatio as number) - (a.studentLecturerRatio as number));
  const topRatio = byRatio[0] ?? null;
  const highestRatioProgram = topRatio
    ? {
        name: topRatio.name,
        ratio: topRatio.studentLecturerRatio as number,
        students: topRatio.activeStudents ?? topRatio.students,
        lecturers: topRatio.lecturers,
      }
    : null;

  return {
    largestProgram,
    highestGpaProgram,
    highestRatioProgram,
    avgCreditsPerCourse: totals.courses > 0 ? round1(totals.credits / totals.courses) : null,
    activeRatePct: totals.programs > 0 ? round1((totals.active / totals.programs) * 100) : 0,
    feederSyncPct: totals.programs > 0 ? round1((totals.feederSynced / totals.programs) * 100) : 0,
  };
}

/** Dual-axis combo chart: total enrollment bars (`y`) overlaid with average GPA line (`y1`, 0..4). */
export function enrollmentVsGpaSpec(
  studentTrend: LineData | null,
  gpaTrend: LineData | null,
  studentsLabel: string,
  gpaLabel: string,
  formatCount: (n: number) => string,
  formatGpa: (n: number) => string,
): ChartSpec | null {
  if (!studentTrend || !gpaTrend) return null;
  const studentTotals = totalsPerCategory(studentTrend);
  const gpaSeries = gpaTrend.series[0]?.values ?? [];
  const studentMap = new Map(studentTrend.categories.map((c, i) => [c, studentTotals[i] ?? 0]));
  const gpaMap = new Map(gpaTrend.categories.map((c, i) => [c, gpaSeries[i] ?? 0]));

  const categories = [...new Set([...studentTrend.categories, ...gpaTrend.categories])]
    .sort()
    .filter((c) => (studentMap.get(c) ?? 0) > 0 || (gpaMap.get(c) ?? 0) > 0);
  if (categories.length < 2) return null;

  const studentData = categories.map((c) => studentMap.get(c) ?? 0);
  const gpaData = categories.map((c) => {
    const v = gpaMap.get(c) ?? 0;
    return v > 0 ? Math.round(v * 100) / 100 : null;
  });
  if (!studentData.some((v) => v > 0) || !gpaData.some((v) => v !== null)) return null;

  return {
    kind: 'bar',
    labels: categories.map(periodLabel),
    datasets: [
      { label: studentsLabel, data: studentData, color: '#6366f1', axis: 'y' },
      { label: gpaLabel, data: gpaData, type: 'line', color: '#0d9488', axis: 'y1', fill: false },
    ],
    format: formatCount,
    format1: formatGpa,
    precision: 0,
    precision1: 2,
    y1Min: 0,
    y1Max: 4,
  };
}

/** Period-over-period enrollment growth rate (%) across non-zero periods. */
export function yoyGrowthSpec(line: LineData | null, label: string): ChartSpec | null {
  if (!line) return null;
  const totals = totalsPerCategory(line);
  const pairs = line.categories
    .map((c, i) => ({ cat: c, total: totals[i] ?? 0 }))
    .filter((p) => p.total > 0);
  if (pairs.length < 2) return null;

  const labels: string[] = [];
  const data: number[] = [];
  for (let i = 1; i < pairs.length; i++) {
    const prev = pairs[i - 1].total;
    const curr = pairs[i].total;
    labels.push(periodLabel(pairs[i].cat));
    data.push(round1(((curr - prev) / prev) * 100));
  }
  return {
    kind: 'bar',
    labels,
    datasets: [{ label, data, color: '#0ea5e9' }],
    noLegend: true,
    precision: 1,
    format: (n) => `${n > 0 ? '+' : ''}${n}%`,
  };
}

/** Dual-axis comparison across top study programs: Students (bars) vs Average GPA (line on 0..4). */
export function programStudentsVsGpaSpec(
  programs: ProgramMetrics[],
  studentsLabel: string,
  gpaLabel: string,
  formatCount: (n: number) => string,
  formatGpa: (n: number) => string,
  limit = 12,
): ChartSpec | null {
  const rows = programs
    .filter((p) => p.students > 0 || (p.gpa !== null && p.gpa > 0))
    .sort((a, b) => b.students - a.students || a.name.localeCompare(b.name))
    .slice(0, limit);
  if (rows.length < 2 || !rows.some((r) => r.gpa !== null && r.gpa > 0)) return null;

  return {
    kind: 'bar',
    labels: rows.map((r) => (r.name.length > 22 ? `${r.name.slice(0, 21)}…` : r.name)),
    datasets: [
      { label: studentsLabel, data: rows.map((r) => r.students), color: '#6366f1', axis: 'y' },
      { label: gpaLabel, data: rows.map((r) => (r.gpa !== null && r.gpa > 0 ? Math.round(r.gpa * 100) / 100 : null)), type: 'line', color: '#f59e0b', axis: 'y1', fill: false },
    ],
    format: formatCount,
    format1: formatGpa,
    precision: 0,
    precision1: 2,
    y1Min: 0,
    y1Max: 4,
  };
}

/** Dual-axis comparison across faculties: Students (bars) vs Weighted GPA (line on 0..4). */
export function facultyStudentsVsGpaSpec(
  faculties: FacultyRollup[],
  studentsLabel: string,
  gpaLabel: string,
  formatCount: (n: number) => string,
  formatGpa: (n: number) => string,
): ChartSpec | null {
  if (faculties.length < 2 || !faculties.some((f) => f.weightedGpa !== null)) return null;
  return {
    kind: 'bar',
    labels: faculties.map((f) => (f.name.length > 26 ? `${f.name.slice(0, 25)}…` : f.name)),
    datasets: [
      { label: studentsLabel, data: faculties.map((f) => f.students), color: '#6366f1', axis: 'y' },
      {
        label: gpaLabel,
        data: faculties.map((f) => (f.weightedGpa !== null ? Math.round(f.weightedGpa * 100) / 100 : null)),
        type: 'line',
        color: '#0d9488',
        axis: 'y1',
        fill: false,
      },
    ],
    format: formatCount,
    format1: formatGpa,
    precision: 0,
    precision1: 2,
    y1Min: 0,
    y1Max: 4,
  };
}

/** Horizontal bars ranking study programs by Lecturer-to-Student Ratio (highest load first; green <= 1:30, red > 1:30). */
export function programRatioSpec(programs: ProgramMetrics[], label: string, limit = 14): ChartSpec | null {
  const rows = programs
    .filter((p) => p.studentLecturerRatio !== null && p.studentLecturerRatio > 0)
    .sort((a, b) => (b.studentLecturerRatio as number) - (a.studentLecturerRatio as number) || a.name.localeCompare(b.name))
    .slice(0, limit);
  if (rows.length === 0) return null;
  return {
    kind: 'bar',
    horizontal: true,
    labels: rows.map((r) => r.name),
    datasets: [
      {
        label,
        data: rows.map((r) => r.studentLecturerRatio as number),
        color: '#f59e0b',
        colors: rows.map((r) =>
          isIdealLecturerStudentRatio(r.studentLecturerRatio as number) ? '#10b981' : '#ef4444',
        ),
      },
    ],
    noLegend: true,
    precision: 1,
    format: (n) => `1 : ${n}`,
  };
}

/** Grouped horizontal bars comparing Courses (MK) vs Credits (SKS) per study program. */
export function programCoursesCreditsSpec(
  programs: ProgramMetrics[],
  coursesLabel: string,
  creditsLabel: string,
  formatCount: (n: number) => string,
  limit = 12,
): ChartSpec | null {
  const rows = programs
    .filter((p) => p.courses > 0 || p.credits > 0)
    .sort((a, b) => b.credits - a.credits || b.courses - a.courses || a.name.localeCompare(b.name))
    .slice(0, limit);
  if (rows.length === 0) return null;
  return {
    kind: 'bar',
    horizontal: true,
    labels: rows.map((r) => r.name),
    datasets: [
      { label: coursesLabel, data: rows.map((r) => r.courses), color: '#6366f1' },
      { label: creditsLabel, data: rows.map((r) => r.credits), color: '#0ea5e9' },
    ],
    format: formatCount,
  };
}

/** Grouped horizontal bars comparing Curricula vs Unit Staff across study programs. */
export function programResourcesSpec(
  programs: ProgramMetrics[],
  curriculaLabel: string,
  staffLabel: string,
  formatCount: (n: number) => string,
  limit = 12,
): ChartSpec | null {
  const rows = programs
    .filter((p) => p.curricula > 0 || p.staff > 0)
    .sort((a, b) => b.curricula + b.staff - (a.curricula + a.staff) || a.name.localeCompare(b.name))
    .slice(0, limit);
  if (rows.length === 0) return null;
  return {
    kind: 'bar',
    horizontal: true,
    labels: rows.map((r) => r.name),
    datasets: [
      { label: curriculaLabel, data: rows.map((r) => r.curricula), color: '#0d9488' },
      { label: staffLabel, data: rows.map((r) => r.staff), color: '#8b5cf6' },
    ],
    format: formatCount,
  };
}
