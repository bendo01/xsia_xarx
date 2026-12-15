import { describe, expect, it } from 'vitest';

import {
  MAX_IDEAL_LECTURER_STUDENT_RATIO,
  computeExecutiveInsights,
  enrollmentVsGpaSpec,
  facultyStudentsVsGpaSpec,
  gpaTierDistribution,
  groupProgramsByEducation,
  groupProgramsByFaculty,
  isIdealLecturerStudentRatio,
  programCoursesCreditsSpec,
  programRatioSpec,
  programResourcesSpec,
  programStudentsVsGpaSpec,
  seriesTotals,
  yoyGrowthSpec,
  type ProgramMetrics,
} from './institution-analytics';
import type { LineData } from './unit-dashboard';

const makeProgram = (over: Partial<ProgramMetrics> = {}): ProgramMetrics => ({
  id: 'p1',
  name: 'Informatika',
  code: 'IF',
  education: 'S1',
  parent: 'Fakultas Teknik',
  active: true,
  feederSynced: true,
  loaded: true,
  students: 400,
  courses: 60,
  credits: 144,
  curricula: 2,
  staff: 3,
  gpa: 3.55,
  gpaPrev: 3.45,
  lecturers: 20,
  studentLecturerRatio: 20,
  ...over,
});

const SAMPLE: ProgramMetrics[] = [
  makeProgram({ id: 'p1', name: 'Informatika', code: 'IF', education: 'S1', parent: 'Fakultas Teknik', students: 400, lecturers: 20, studentLecturerRatio: 20, courses: 60, credits: 144, gpa: 3.6 }),
  makeProgram({ id: 'p2', name: 'Sistem Informasi', code: 'SI', education: 'S1', parent: 'Fakultas Teknik', students: 200, lecturers: 5, studentLecturerRatio: 40, courses: 50, credits: 140, gpa: 3.2 }),
  makeProgram({ id: 'p3', name: 'Manajemen', code: 'MN', education: 'D3', parent: 'Fakultas Ekonomi', students: 300, lecturers: 10, studentLecturerRatio: 30, courses: 40, credits: 110, gpa: 2.8, feederSynced: false }),
  makeProgram({ id: 'p4', name: 'Akuntansi', code: 'AK', education: 'S2', parent: '', active: false, feederSynced: false, students: 50, lecturers: 0, studentLecturerRatio: null, courses: 20, credits: 42, gpa: 2.3 }),
];

describe('groupProgramsByFaculty & groupProgramsByEducation', () => {
  it('rolls up totals, student-weighted GPA, and student-lecturer ratio per faculty', () => {
    const facs = groupProgramsByFaculty(SAMPLE, 'Unassigned');
    expect(facs.map((f) => f.name)).toEqual(['Fakultas Teknik', 'Fakultas Ekonomi', 'Unassigned']);
    const ft = facs[0];
    expect(ft.programs).toBe(2);
    expect(ft.students).toBe(600);
    expect(ft.lecturers).toBe(25);
    expect(ft.ratio).toBe(24);
    // Weighted GPA = (400 * 3.6 + 200 * 3.2) / 600 = 2080 / 600 = 3.4667
    expect(ft.weightedGpa).toBeCloseTo(2080 / 600, 4);
    expect(facs[2].ratio).toBeNull();
  });

  it('rolls up totals per education level', () => {
    const eds = groupProgramsByEducation(SAMPLE, 'Other');
    expect(eds.map((e) => [e.name, e.programs, e.students])).toEqual([
      ['S1', 2, 600],
      ['D3', 1, 300],
      ['S2', 1, 50],
    ]);
  });
});

describe('seriesTotals & gpaTierDistribution & computeExecutiveInsights', () => {
  it('sums named series across periods and drops empty series', () => {
    const line: LineData = {
      categories: ['20231', '20241'],
      series: [
        { name: 'Male', values: [120, 150] },
        { name: 'Female', values: [180, 210] },
        { name: 'Empty', values: [0, 0] },
      ],
    };
    expect(seriesTotals(line)).toEqual([
      { name: 'Female', value: 390 },
      { name: 'Male', value: 270 },
    ]);
    expect(seriesTotals(null)).toEqual([]);
  });

  it('buckets programs into four GPA tiers', () => {
    const tiers = gpaTierDistribution(SAMPLE, {
      cumLaude: '>=3.50',
      veryGood: '3.00-3.49',
      good: '2.50-2.99',
      needsAttention: '<2.50',
    });
    expect(tiers).toEqual([
      { name: '>=3.50', value: 1 },
      { name: '3.00-3.49', value: 1 },
      { name: '2.50-2.99', value: 1 },
      { name: '<2.50', value: 1 },
    ]);
  });

  it('computes executive highlights accurately', () => {
    const insights = computeExecutiveInsights(SAMPLE, {
      programs: 4,
      active: 3,
      feederSynced: 2,
      students: 950,
      courses: 170,
      credits: 436,
    });
    expect(insights.largestProgram).toEqual({ name: 'Informatika', students: 400, sharePct: 42.1 });
    expect(insights.highestGpaProgram).toEqual({ name: 'Informatika', gpa: 3.6 });
    expect(insights.highestRatioProgram).toEqual({ name: 'Sistem Informasi', ratio: 40, students: 200, lecturers: 5 });
    expect(insights.avgCreditsPerCourse).toBe(2.6);
    expect(insights.activeRatePct).toBe(75);
    expect(insights.feederSyncPct).toBe(50);

    // When activeStudents differs from total students, highestRatioProgram reports activeStudents
    const activeInsights = computeExecutiveInsights(
      [makeProgram({ id: 'p5', name: 'Teknik Keselamatan', students: 465, activeStudents: 210, lecturers: 10, studentLecturerRatio: 21 })],
      { programs: 1, active: 1, feederSynced: 1, students: 465, courses: 60, credits: 144 },
    );
    expect(activeInsights.highestRatioProgram).toEqual({
      name: 'Teknik Keselamatan',
      ratio: 21,
      students: 210,
      lecturers: 10,
    });
  });
});

describe('ChartSpec builders', () => {
  const fmt = (n: number) => String(n);

  it('builds dual-axis enrollment vs GPA combo spec aligned by period', () => {
    const st: LineData = {
      categories: ['20221', '20231', '20241'],
      series: [
        { name: 'Active', values: [300, 350, 400] },
        { name: 'Leave', values: [20, 10, 15] },
      ],
    };
    const gp: LineData = {
      categories: ['20221', '20231', '20241'],
      series: [{ name: 'IPK', values: [3.2, 3.35, 3.48] }],
    };
    const spec = enrollmentVsGpaSpec(st, gp, 'Students', 'GPA', fmt, fmt);
    expect(spec).not.toBeNull();
    expect(spec!.labels).toEqual(['2022/1', '2023/1', '2024/1']);
    expect(spec!.datasets[0].data).toEqual([320, 360, 415]);
    expect(spec!.datasets[1].axis).toBe('y1');
    expect(spec!.datasets[1].type).toBe('line');
    expect(spec!.datasets[1].data).toEqual([3.2, 3.35, 3.48]);
    expect(spec!.y1Max).toBe(4);
  });

  it('builds YoY enrollment growth percentage bars', () => {
    const st: LineData = {
      categories: ['20221', '20231', '20241'],
      series: [{ name: 'Total', values: [100, 125, 100] }],
    };
    const spec = yoyGrowthSpec(st, 'Growth');
    expect(spec).not.toBeNull();
    expect(spec!.labels).toEqual(['2023/1', '2024/1']);
    expect(spec!.datasets[0].data).toEqual([25, -20]);
    expect(spec!.format?.(25)).toBe('+25%');
    expect(spec!.format?.(-20)).toBe('-20%');
  });

  it('builds program and faculty dual-axis, ratio, courses/credits, and resources specs', () => {
    const progCombo = programStudentsVsGpaSpec(SAMPLE, 'Students', 'GPA', fmt, fmt);
    expect(progCombo?.datasets).toHaveLength(2);
    expect(progCombo?.datasets[0].data[0]).toBe(400);

    const facs = groupProgramsByFaculty(SAMPLE, 'Unassigned');
    const facCombo = facultyStudentsVsGpaSpec(facs, 'Students', 'GPA', fmt, fmt);
    expect(facCombo?.labels).toEqual(['Fakultas Teknik', 'Fakultas Ekonomi', 'Unassigned']);

    const ratio = programRatioSpec(SAMPLE, 'Ratio');
    expect(ratio?.labels).toEqual(['Sistem Informasi', 'Manajemen', 'Informatika']);
    expect(ratio?.datasets[0].data).toEqual([40, 30, 20]);
    expect(ratio?.datasets[0].colors).toEqual(['#ef4444', '#10b981', '#10b981']);
    expect(ratio?.format?.(40)).toBe('1 : 40');
    expect(MAX_IDEAL_LECTURER_STUDENT_RATIO).toBe(30);
    expect(isIdealLecturerStudentRatio(30)).toBe(true);
    expect(isIdealLecturerStudentRatio(30.1)).toBe(false);

    const cc = programCoursesCreditsSpec(SAMPLE, 'Courses', 'Credits', fmt);
    expect(cc?.datasets).toHaveLength(2);
    expect(cc?.labels[0]).toBe('Informatika');

    const res = programResourcesSpec(SAMPLE, 'Curricula', 'Staff', fmt);
    expect(res?.datasets).toHaveLength(2);
  });
});
