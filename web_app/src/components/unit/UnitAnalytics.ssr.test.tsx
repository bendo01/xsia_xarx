import { renderToString } from '@solidjs/web';
import { describe, expect, it } from 'vitest';

import type { UnitDeepAnalytics } from '../../lib/unit-analytics';
import UnitAnalytics from './UnitAnalytics';

const MOCK_UNIT = {
  id: '8c13311c-5d4b-4840-a71f-ed0dd732e170',
  name: 'Informatika',
  code: 'IF',
  active: true,
  education_level: { name: 'S1' },
  unit_type: { name: 'Program Studi' },
  total_curriculum: 2,
  total_course: 64,
  total_credit: 144,
  staffes: [{ id: 'st1', code: 'STF-01', name: 'Dr. Budi', decree_number: 'SK-01/2024', start_date: '2024-01-01', end_date: null }],
  student_academic_year_chart: {
    xAxis: { data: ['20221', '20231'] },
    series: [
      { name: 'Aktif', data: [120, 145] },
      { name: 'Lulus', data: [20, 25] },
    ],
  },
  registered_student_academic_year_chart: {
    xAxis: { data: ['20221', '20231'] },
    series: [
      { name: 'Perempuan', data: [80, 95] },
      { name: 'Laki-laki', data: [60, 75] },
    ],
  },
  student_religion_distribution: {
    xAxis: { data: ['20221', '20231'] },
    series: [
      { name: 'Islam', data: [110, 130] },
      { name: 'Kristen', data: [30, 40] },
    ],
  },
  student_regency_distribution: {
    dataset: { source: [['total', 'regency'], [90, 'Kota Bandung'], [50, 'Kab. Sleman']] },
    series: [{ encode: { x: 'amount', y: 'product' } }],
  },
  average_gpa_trend: {
    xAxis: { data: ['20221', '20231'] },
    series: [{ name: 'GPA', data: [3.35, 3.52] }],
  },
  course_category_distribution: {
    series: [{ data: [{ name: 'Wajib', value: 50 }, { name: 'Pilihan', value: 14 }] }],
  },
  lecturer_academic_group_distribution: {
    series: [{ data: [{ name: 'Lektor', value: 8 }, { name: 'Asisten Ahli', value: 6 }] }],
  },
  lecturer_academic_rank_distribution: {
    series: [{ data: [{ name: 'III/c', value: 9 }] }],
  },
};

const MOCK_DEEP: UnitDeepAnalytics = {
  totalStudents: 170,
  fetchedStudents: 170,
  feederSyncedStudents: 162,
  registeredStudents: 168,
  nisnStudents: 150,
  byStatus: [{ name: 'Aktif', value: 145 }, { name: 'Lulus', value: 25 }],
  byCohort: [{ name: '20221', value: 80 }, { name: '20231', value: 90 }],
  bySelectionType: [{ name: 'SNBP', value: 95 }, { name: 'Mandiri', value: 75 }],
  byRegistrationType: [{ name: 'Peserta Didik Baru', value: 160 }, { name: 'Pindahan', value: 10 }],
  byCurriculum: [{ name: 'Kurikulum 2023', value: 170 }],
  demographicSample: { sampled: 120, total: 170, isSampled: true },
  maritalStatus: [{ name: 'Belum Kawin', value: 108 }, { name: 'Kawin', value: 12 }],
  maritalStatusByGender: {
    categories: ['Belum Kawin', 'Kawin'],
    series: [
      { name: 'Perempuan', values: [64, 5] },
      { name: 'Laki-laki', values: [44, 7] },
    ],
  },
  maritalStatusByCohort: {
    categories: ['20221', '20231'],
    series: [
      { name: 'Belum Kawin', values: [50, 58] },
      { name: 'Kawin', values: [8, 4] },
    ],
  },
  religion: [{ name: 'Islam', value: 96 }, { name: 'Kristen', value: 24 }],
  religionByGender: {
    categories: ['Islam', 'Kristen'],
    series: [
      { name: 'Perempuan', values: [55, 14] },
      { name: 'Laki-laki', values: [41, 10] },
    ],
  },
  gender: [{ name: 'Perempuan', value: 69 }, { name: 'Laki-laki', value: 51 }],
  age: {
    buckets: [{ name: '19–21', value: 72 }, { name: '22–24', value: 38 }, { name: '25–29', value: 10 }],
    average: 21.4,
    median: 21,
    min: 19,
    max: 28,
    knownCount: 120,
  },
  ageClassification: [{ name: 'Dewasa Muda', value: 110 }],
  education: [{ name: 'SMA / Sederajat', value: 95 }, { name: 'SMK', value: 25 }],
  occupation: [{ name: 'Pelajar / Mahasiswa', value: 102 }, { name: 'Karyawan Swasta', value: 18 }],
  profession: [{ name: 'Pelajar', value: 100 }, { name: 'Teknisi', value: 20 }],
  income: [{ name: 'Rp 2.000.000 - Rp 4.999.999', value: 60 }],
  identificationType: [{ name: 'KTP', value: 120 }],
  residenceProvince: [{ name: 'Jawa Barat', value: 70 }, { name: 'DI Yogyakarta', value: 50 }],
  flags: { specialNeed: 2, kipKps: 28, deceased: 0 },
  completeness: {
    items: [
      { key: 'maritalStatus', pct: 100, known: 120, total: 120 },
      { key: 'religion', pct: 100, known: 120, total: 120 },
    ],
    overallPct: 100,
  },
  activityStatus: [{ name: 'Aktif', value: 150 }],
  financing: [{ name: 'Mandiri', value: 120 }, { name: 'Beasiswa Penuh', value: 30 }],
  gpa: {
    tiers: [
      { key: 'cumLaude', value: 65 },
      { key: 'veryGood', value: 55 },
      { key: 'good', value: 20 },
      { key: 'atRisk', value: 5 },
    ],
    meanIpk: 3.44,
    medianIpk: 3.5,
    minIpk: 1.85,
    maxIpk: 3.98,
    cumLaudePct: 44.8,
    atRiskPct: 3.4,
    recordedStudents: 145,
    meanSemesterSks: 20.4,
    meanCumulativeSks: 86.2,
    sksBuckets: [{ name: '18–20 SKS', value: 80 }, { name: '21–24 SKS', value: 65 }],
    ipsVsIpkTrend: {
      categories: ['20221', '20231'],
      series: [
        { name: 'IPS', values: [3.38, 3.51] },
        { name: 'IPK', values: [3.35, 3.44] },
      ],
    },
  },
  courses: {
    totalCourses: 64,
    totalCredits: 144,
    avgCreditsPerCourse: 2.3,
    byCreditWeight: [{ name: '2 SKS', value: 30 }, { name: '3 SKS', value: 34 }],
    creditMix: [{ key: 'lecture', value: 112 }, { key: 'practice', value: 32 }],
    readiness: [
      { key: 'syllabus', pct: 95, count: 61 },
      { key: 'feeder', pct: 100, count: 64 },
    ],
    feederSynced: 64,
    feederSyncPct: 100,
  },
  operations: {
    totalCampaigns: 4,
    totalClasses: 32,
    lockedClasses: 28,
    openClasses: 4,
    totalClassEnrolled: 920,
    funnel: { target: 200, candidates: 340, passed: 210, enrolled: 170, transfer: 8 },
  },
  lecturers: {
    homebaseCount: 14,
    byContract: [{ name: 'Tetap', value: 12 }, { name: 'Tidak Tetap', value: 2 }],
    byStatus: [{ name: 'Aktif', value: 14 }],
  },
};

describe('UnitAnalytics (server render)', () => {
  it('renders all 7 analytical sections with deep student religion & marital status data', () => {
    const html = renderToString(() => <UnitAnalytics unit={MOCK_UNIT} deep={MOCK_DEEP} />);
    expect(html).toContain('id="overview"');
    expect(html).toContain('id="trends"');
    expect(html).toContain('id="demographics"');
    expect(html).toContain('id="performance"');
    expect(html).toContain('id="cohorts"');
    expect(html).toContain('id="curriculum"');
    expect(html).toContain('id="lecturers"');
    expect(html).toContain('Belum Kawin');
    expect(html).toContain('Kawin');
    expect(html).toContain('Islam');
    expect(html).toContain('Kristen');
    expect(html).toContain('SNBP');
    expect(html).toContain('Kota Bandung');
    expect(html).toContain('Dr. Budi');
  });

  it('renders cleanly in loading state and base-only fallback mode', () => {
    const loadingHtml = renderToString(() => <UnitAnalytics unit={MOCK_UNIT} deepLoading />);
    expect(loadingHtml).toContain('animate-pulse');
    expect(loadingHtml).toContain('id="demographics"');

    const baseHtml = renderToString(() => <UnitAnalytics unit={MOCK_UNIT} />);
    expect(baseHtml).toContain('id="overview"');
    expect(baseHtml).toContain('id="trends"');
    expect(baseHtml).toContain('Islam');
    expect(baseHtml).toContain('Identitas &amp; Metadata Program Studi');
  });

  it('hides the identity & metadata card when hideIdentity is set', () => {
    const html = renderToString(() => (
      <UnitAnalytics unit={MOCK_UNIT} activeStudents={210} homebaseLecturers={10} hideIdentity />
    ));
    expect(html).not.toContain('Identitas &amp; Metadata Program Studi');
    expect(html).toContain('id="lecturers"');
    expect(html).toContain('1 : 21,0');
  });
});
