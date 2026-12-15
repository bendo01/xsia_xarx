import { renderToString } from '@solidjs/web';
import { describe, expect, it, vi } from 'vitest';

vi.mock('@solidjs/router', () => ({
  useNavigate: () => vi.fn(),
}));

import type { getInstitutionAnalytics } from '../../lib/institution-data';
import type { InstitutionDemographics } from '../../server/institution';
import InstitutionDashboard from './InstitutionDashboard';

type AnalyticsData = Awaited<ReturnType<typeof getInstitutionAnalytics>>;

const MOCK_ANALYTICS: AnalyticsData = {
  institutionName: 'Institut Nusantara',
  failed: 0,
  totals: {
    programs: 1,
    active: 1,
    feederSynced: 1,
    students: 170,
    activeStudents: 145,
    courses: 64,
    credits: 144,
    curricula: 2,
    staff: 4,
    lecturers: 14,
    studentLecturerRatio: 10.4,
    gpa: 3.45,
    weightedGpa: 3.45,
  },
  studentTrend: { categories: ['20221', '20231'], series: [{ name: 'Aktif', values: [120, 145] }] },
  registrantTrend: {
    categories: ['20221', '20231'],
    series: [
      { name: 'Perempuan', values: [80, 95] },
      { name: 'Laki-laki', values: [60, 75] },
    ],
  },
  gpaTrend: { categories: ['20221', '20231'], series: [{ name: 'IPK', values: [3.35, 3.45] }] },
  religionTrend: {
    categories: ['20221', '20231'],
    series: [
      { name: 'Islam', values: [110, 130] },
      { name: 'Kristen', values: [30, 40] },
    ],
  },
  studentRegions: [{ name: 'Kota Bandung', value: 90 }],
  lecturerGroups: [{ name: 'Lektor', value: 8 }],
  lecturerRanks: [{ name: 'III/c', value: 9 }],
  courseCategories: [{ name: 'Wajib', value: 50 }],
  programs: [
    {
      id: '8c13311c-5d4b-4840-a71f-ed0dd732e170',
      name: 'Informatika',
      code: 'IF',
      education: 'S1',
      parent: 'Fakultas Teknik',
      active: true,
      feederSynced: true,
      loaded: true,
      students: 170,
      activeStudents: 145,
      latestStudents: 145,
      courses: 64,
      credits: 144,
      curricula: 2,
      staff: 4,
      gpa: 3.45,
      gpaPrev: 3.35,
      lecturers: 14,
      studentLecturerRatio: 10.4,
    },
  ],
};

const MOCK_DEMOGRAPHICS: InstitutionDemographics = {
  totalStudents: 170,
  fetchedStudents: 170,
  feederSyncedStudents: 162,
  registeredStudents: 168,
  nisnStudents: 150,
  demographicSample: { sampled: 120, total: 170, isSampled: true },
  maritalStatus: [
    { name: 'Belum Kawin', value: 108 },
    { name: 'Kawin', value: 12 },
  ],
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
  religion: [
    { name: 'Islam', value: 96 },
    { name: 'Kristen', value: 24 },
  ],
  religionByGender: {
    categories: ['Islam', 'Kristen'],
    series: [
      { name: 'Perempuan', values: [55, 14] },
      { name: 'Laki-laki', values: [41, 10] },
    ],
  },
  gender: [
    { name: 'Perempuan', value: 69 },
    { name: 'Laki-laki', value: 51 },
  ],
  age: {
    buckets: [
      { name: '19–21', value: 72 },
      { name: '22–24', value: 38 },
      { name: '25–29', value: 10 },
    ],
    average: 21.4,
    median: 21,
    min: 19,
    max: 28,
    knownCount: 120,
  },
  ageClassification: [{ name: 'Dewasa Muda', value: 110 }],
  education: [
    { name: 'SMA / Sederajat', value: 95 },
    { name: 'SMK', value: 25 },
  ],
  occupation: [
    { name: 'Pelajar / Mahasiswa', value: 102 },
    { name: 'Karyawan Swasta', value: 18 },
  ],
  profession: [
    { name: 'Pelajar', value: 100 },
    { name: 'Teknisi', value: 20 },
  ],
  income: [{ name: 'Rp 2.000.000 - Rp 4.999.999', value: 60 }],
  identificationType: [{ name: 'KTP', value: 120 }],
  residenceProvince: [{ name: 'Jawa Barat', value: 70 }],
  flags: { specialNeed: 2, kipKps: 28, deceased: 0 },
  completeness: {
    items: [
      { key: 'maritalStatus', pct: 100, known: 120, total: 120 },
      { key: 'religion', pct: 100, known: 120, total: 120 },
    ],
    overallPct: 100,
  },
};

describe('InstitutionDashboard SSR', () => {
  it('renders student person-reference charts (marital status, religion, profession, age, etc.)', () => {
    const html = renderToString(() => (
      <InstitutionDashboard
        institutionId="11111111-1111-4111-8111-111111111111"
        data={MOCK_ANALYTICS}
        statuses={[{ name: 'Aktif', value: 145 }]}
        demographics={MOCK_DEMOGRAPHICS}
        query=""
        selectedId=""
      />
    ));
    expect(html).toContain('Status Pernikahan Mahasiswa');
    expect(html).toContain('Belum Kawin');
    expect(html).toContain('Status Pernikahan Menurut Jenis Kelamin');
    expect(html).toContain('Status Pernikahan per Angkatan');
    expect(html).toContain('Komposisi Agama Mahasiswa');
    expect(html).toContain('Agama Mahasiswa Menurut Jenis Kelamin');
    expect(html).toContain('Distribusi Usia Mahasiswa');
    expect(html).toContain('Klasifikasi Usia');
    expect(html).toContain('Latar Belakang Pendidikan');
    expect(html).toContain('Pekerjaan Mahasiswa');
    expect(html).toContain('Profesi Mahasiswa');
    expect(html).toContain('Kelompok Penghasilan');
    expect(html).toContain('Jenis Dokumen Identitas');
    expect(html).toContain('Kelengkapan Data Demografi (%)');
    expect(html).toContain('Sampel terstratifikasi');
    expect(html).not.toContain('Ringkasan Fakultas &amp; Jenjang Pendidikan');
    expect(html).not.toContain('id="faculties"');
  });

  it('shows demographic loading placeholder while person-reference stats are pending', () => {
    const html = renderToString(() => (
      <InstitutionDashboard
        institutionId="11111111-1111-4111-8111-111111111111"
        data={MOCK_ANALYTICS}
        statuses={[]}
        demographicsLoading
        query=""
        selectedId=""
      />
    ));
    expect(html).toContain('Memuat demografi mahasiswa');
  });
});
