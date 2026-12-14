import { describe, expect, it } from 'vitest';

import {
  UNKNOWN_KEY,
  admissionFunnelSpec,
  ageDistributionSpec,
  buildCohortRows,
  computeAgeYears,
  crossTabSpec,
  ipsVsIpkSpec,
  isUnknownLabel,
  localizeLine,
  localizeSlices,
  percentageBarsSpec,
  pickStratifiedSample,
  sksLoadSpec,
  summarizeCourses,
  summarizeHomebases,
  summarizeIndividualDemographics,
  summarizeOperations,
  summarizeStudentActivities,
  summarizeUnitStudents,
} from './unit-analytics';
import type { LineData } from './unit-dashboard';

describe('label localization & age helpers', () => {
  it('identifies unknown sentinel labels and localizes slices & cross-tabs', () => {
    expect(isUnknownLabel(UNKNOWN_KEY)).toBe(true);
    expect(isUnknownLabel('  ')).toBe(true);
    expect(isUnknownLabel('Tidak Diketahui')).toBe(true);
    expect(isUnknownLabel('Islam')).toBe(false);

    const slices = [
      { name: 'Islam', value: 12 },
      { name: UNKNOWN_KEY, value: 3 },
      { name: 'Zero', value: 0 },
    ];
    expect(localizeSlices(slices, 'Not recorded')).toEqual([
      { name: 'Islam', value: 12 },
      { name: 'Not recorded', value: 3 },
    ]);
    expect(localizeSlices(slices, 'Not recorded', { dropUnknown: true })).toEqual([{ name: 'Islam', value: 12 }]);

    const line: LineData = {
      categories: ['Belum Kawin', UNKNOWN_KEY],
      series: [
        { name: 'Laki-laki', values: [4, 1] },
        { name: UNKNOWN_KEY, values: [0, 2] },
      ],
    };
    expect(localizeLine(line, 'Unknown')).toEqual({
      categories: ['Belum Kawin', 'Unknown'],
      series: [
        { name: 'Laki-laki', values: [4, 1] },
        { name: 'Unknown', values: [0, 2] },
      ],
    });
    expect(localizeLine(null, 'Unknown')).toBeNull();
  });

  it('computes realistic student age in years accurately across birthdays', () => {
    const now = new Date(Date.UTC(2026, 4, 15)); // 2026-05-15
    expect(computeAgeYears('2004-05-15', now)).toBe(22);
    expect(computeAgeYears('2004-05-16', now)).toBe(21);
    expect(computeAgeYears('2004-01-01T00:00:00Z', now)).toBe(22);
    expect(computeAgeYears('2022-01-01', now)).toBeNull(); // < 10
    expect(computeAgeYears('1900-01-01', now)).toBeNull(); // > 100
    expect(computeAgeYears('not-a-date', now)).toBeNull();
    expect(computeAgeYears(null, now)).toBeNull();
  });

  it('stratifies sampling deterministically across cohorts without dropping small groups', () => {
    const items = [
      ...Array.from({ length: 80 }, (_, i) => ({ id: `a${i}`, cohort: '2022' })),
      ...Array.from({ length: 15 }, (_, i) => ({ id: `b${i}`, cohort: '2023' })),
      ...Array.from({ length: 5 }, (_, i) => ({ id: `c${i}`, cohort: '2024' })),
    ];
    const sample = pickStratifiedSample(items, 20, (x) => x.cohort);
    expect(sample).toHaveLength(20);
    const counts = sample.reduce<Record<string, number>>((acc, x) => {
      acc[x.cohort] = (acc[x.cohort] ?? 0) + 1;
      return acc;
    }, {});
    expect(counts['2022']).toBe(16);
    expect(counts['2023']).toBe(3);
    expect(counts['2024']).toBe(1);
    // Deterministic across repeated runs
    expect(pickStratifiedSample(items, 20, (x) => x.cohort)).toEqual(sample);
    // Full census when under maxCount
    expect(pickStratifiedSample(items, 100, (x) => x.cohort)).toHaveLength(100);
  });
});

describe('summarizeUnitStudents', () => {
  it('aggregates entry pathways, registration types, curricula, statuses, and Feeder sync flags', () => {
    const students = [
      {
        id_mahasiswa: 'f1',
        registered: true,
        nisn: '001234',
        status_name: 'Aktif',
        academic_year_name: '20231',
        selection_type_name: 'SNBP',
        registration_name: 'Peserta Didik Baru',
        curriculum_name: 'Kurikulum 2023',
      },
      {
        id_registrasi_mahasiswa: 'r2',
        registered: true,
        nisn: '',
        status: { name: 'Aktif' },
        academic_year: { name: '20221' },
        selection_type: { name: 'Mandiri' },
        registration: { name: 'Peserta Didik Baru' },
        curriculum: { name: 'Kurikulum 2023' },
      },
      {
        registered: false,
        status_name: 'Lulus',
        academic_year_name: '20221',
        selection_type_name: null,
        registration_name: 'Pindahan',
        curriculum_name: 'Kurikulum 2020',
      },
    ];

    const out = summarizeUnitStudents(students, 50);
    expect(out.totalStudents).toBe(50);
    expect(out.fetchedStudents).toBe(3);
    expect(out.feederSyncedStudents).toBe(2);
    expect(out.registeredStudents).toBe(2);
    expect(out.nisnStudents).toBe(1);
    expect(out.byStatus).toEqual([
      { name: 'Aktif', value: 2 },
      { name: 'Lulus', value: 1 },
    ]);
    expect(out.byCohort).toEqual([
      { name: '20221', value: 2 },
      { name: '20231', value: 1 },
    ]);
    expect(out.bySelectionType).toEqual([
      { name: 'Mandiri', value: 1 },
      { name: 'SNBP', value: 1 },
      { name: UNKNOWN_KEY, value: 1 },
    ]);
    expect(out.byCurriculum).toEqual([
      { name: 'Kurikulum 2023', value: 2 },
      { name: 'Kurikulum 2020', value: 1 },
    ]);
  });
});

describe('summarizeIndividualDemographics', () => {
  it('computes marital status, religion, cross-tabs, ages, socioeconomic fields, flags, and completeness', () => {
    const now = new Date(Date.UTC(2026, 6, 1));
    const records = [
      {
        cohort: '20221',
        detail: {
          individual: {
            birth_date: '2004-01-10',
            is_special_need: false,
            is_social_protection_card_recipient: true,
            is_deceased: false,
          },
          gender: { name: 'Perempuan' },
          religion: { name: 'Islam' },
          marital_status: { name: 'Belum Kawin' },
          age_classification: { name: 'Dewasa Muda' },
          education: { name: 'SMA / Sederajat' },
          occupation: { name: 'Pelajar / Mahasiswa' },
          profession: { name: 'Pelajar' },
          income: { name: 'Rp 2.000.000 - Rp 4.999.999' },
          identification_type: { name: 'KTP' },
          residences: [{ province_name: 'Jawa Barat' }],
        },
      },
      {
        cohort: '20221',
        detail: {
          individual: {
            birth_date: '2000-03-01',
            is_special_need: true,
            is_social_protection_card_recipient: false,
            is_deceased: false,
          },
          gender: { name: 'Laki-laki' },
          religion: { name: 'Islam' },
          marital_status: { name: 'Kawin' },
          age_classification: { name: 'Dewasa' },
          education: { name: 'SMA / Sederajat' },
          occupation: { name: 'Karyawan Swasta' },
          profession: { name: 'Teknisi' },
          income: { name: 'Rp 5.000.000 - Rp 20.000.000' },
          identification_type: { name: 'KTP' },
          residences: [{ province: { name: 'DKI Jakarta' } }],
        },
      },
      {
        cohort: '20231',
        detail: {
          individual: {
            birth_date: '2005-05-01',
            is_special_need: false,
            is_social_protection_card_recipient: true,
            is_deceased: true,
          },
          gender: { name: 'Perempuan' },
          religion: { name: 'Kristen' },
          marital_status: { name: 'Belum Kawin' },
          education: { name: 'SMK' },
          occupation: null,
          income: null,
          identification_type: null,
          residences: [{ province_name: 'Jawa Barat' }],
        },
      },
    ];

    const demo = summarizeIndividualDemographics(records, 300, now);
    expect(demo.demographicSample).toEqual({ sampled: 3, total: 300, isSampled: true });
    expect(demo.maritalStatus).toEqual([
      { name: 'Belum Kawin', value: 2 },
      { name: 'Kawin', value: 1 },
    ]);
    expect(demo.religion).toEqual([
      { name: 'Islam', value: 2 },
      { name: 'Kristen', value: 1 },
    ]);
    expect(demo.gender).toEqual([
      { name: 'Perempuan', value: 2 },
      { name: 'Laki-laki', value: 1 },
    ]);
    expect(demo.maritalStatusByGender).toEqual({
      categories: ['Belum Kawin', 'Kawin'],
      series: [
        { name: 'Perempuan', values: [2, 0] },
        { name: 'Laki-laki', values: [0, 1] },
      ],
    });
    expect(demo.maritalStatusByCohort).toEqual({
      categories: ['20221', '20231'],
      series: [
        { name: 'Belum Kawin', values: [1, 1] },
        { name: 'Kawin', values: [1, 0] },
      ],
    });
    expect(demo.religionByGender).toEqual({
      categories: ['Islam', 'Kristen'],
      series: [
        { name: 'Perempuan', values: [1, 1] },
        { name: 'Laki-laki', values: [1, 0] },
      ],
    });
    // Ages at 2026-07-01: 22, 26, 21 -> sorted: 21, 22, 26
    expect(demo.age.min).toBe(21);
    expect(demo.age.median).toBe(22);
    expect(demo.age.max).toBe(26);
    expect(demo.age.average).toBe(23);
    expect(demo.age.knownCount).toBe(3);
    expect(demo.flags).toEqual({ specialNeed: 1, kipKps: 2, deceased: 1 });
    expect(demo.residenceProvince).toEqual([
      { name: 'Jawa Barat', value: 2 },
      { name: 'DKI Jakarta', value: 1 },
    ]);
    expect(demo.profession).toEqual([
      { name: 'Pelajar', value: 1 },
      { name: 'Teknisi', value: 1 },
      { name: '__unknown__', value: 1 },
    ]);
    // Completeness: 5 fields at 100%, 3 fields (occupation, income, identificationType) at 66.7%
    expect(demo.completeness.items).toHaveLength(8);
    expect(demo.completeness.items[0].pct).toBe(66.7);
    expect(demo.completeness.overallPct).toBe(87.5);
  });
});

describe('summarizeStudentActivities', () => {
  it('computes latest IPK tiers per student, IPS vs IPK trend, SKS load buckets, status, and financing', () => {
    const acts = [
      {
        student_id: 's1',
        academic_year_name: '20231',
        status_name: 'Aktif',
        finance_name: 'Mandiri',
        cumulative_index: 3.6,
        grand_cumulative_index: 3.55,
        total_credit: 20,
        grand_total_credit: 60,
      },
      {
        student_id: 's1',
        academic_year_name: '20232',
        status_name: 'Aktif',
        finance_name: 'Mandiri',
        cumulative_index: 3.8,
        grand_cumulative_index: 3.7,
        total_credit: 22,
        grand_total_credit: 82,
      },
      {
        student_id: 's2',
        academic_year_name: '20231',
        status_name: 'Aktif',
        finance_name: 'Beasiswa Penuh',
        cumulative_index: 3.1,
        grand_cumulative_index: 3.1,
        total_credit: 18,
        grand_total_credit: 54,
      },
      {
        student_id: 's3',
        academic_year_name: '20232',
        status_name: 'Cuti',
        finance_name: 'Mandiri',
        cumulative_index: 1.8,
        grand_cumulative_index: 1.9,
        total_credit: 10,
        grand_total_credit: 30,
      },
    ];

    const out = summarizeStudentActivities(acts);
    expect(out.activityStatus).toEqual([
      { name: 'Aktif', value: 3 },
      { name: 'Cuti', value: 1 },
    ]);
    expect(out.financing).toEqual([
      { name: 'Mandiri', value: 3 },
      { name: 'Beasiswa Penuh', value: 1 },
    ]);
    // Latest IPK per student: s1=3.70 (cumLaude), s2=3.10 (veryGood), s3=1.90 (atRisk)
    expect(out.gpa.recordedStudents).toBe(3);
    expect(out.gpa.tiers).toEqual([
      { key: 'cumLaude', value: 1 },
      { key: 'veryGood', value: 1 },
      { key: 'atRisk', value: 1 },
    ]);
    expect(out.gpa.meanIpk).toBe(2.9);
    expect(out.gpa.medianIpk).toBe(3.1);
    expect(out.gpa.minIpk).toBe(1.9);
    expect(out.gpa.maxIpk).toBe(3.7);
    expect(out.gpa.cumLaudePct).toBe(33.3);
    expect(out.gpa.atRiskPct).toBe(33.3);
    expect(out.gpa.meanSemesterSks).toBe(17.5);
    expect(out.gpa.ipsVsIpkTrend).toEqual({
      categories: ['20231', '20232'],
      series: [
        { name: 'IPS', values: [3.35, 2.8] },
        { name: 'IPK', values: [3.33, 2.8] },
      ],
    });
  });
});

describe('summarizeCourses, summarizeOperations, summarizeHomebases, buildCohortRows', () => {
  it('summarizes course credits, weight buckets, and documentation/Feeder readiness', () => {
    const out = summarizeCourses([
      {
        total_credit: 3,
        lecture_credit: 2,
        practice_credit: 1,
        field_practice_credit: 0,
        simulation_credit: 0,
        has_syllabus: true,
        has_material: true,
        has_practice: true,
        has_dictation: false,
        has_unit: true,
        feeder_course_id: 'fc1',
      },
      {
        total_credit: 2,
        lecture_credit: 2,
        practice_credit: 0,
        field_practice_credit: 0,
        simulation_credit: 0,
        has_syllabus: true,
        has_material: false,
        has_practice: false,
        has_dictation: false,
        has_unit: false,
        feeder_course_id: null,
      },
    ]);

    expect(out.totalCourses).toBe(2);
    expect(out.totalCredits).toBe(5);
    expect(out.avgCreditsPerCourse).toBe(2.5);
    expect(out.feederSynced).toBe(1);
    expect(out.feederSyncPct).toBe(50);
    expect(out.byCreditWeight).toEqual([
      { name: '2 SKS', value: 1 },
      { name: '3 SKS', value: 1 },
    ]);
    expect(out.creditMix).toEqual([
      { key: 'lecture', value: 4 },
      { key: 'practice', value: 1 },
    ]);
    expect(out.readiness.find((r) => r.key === 'syllabus')?.pct).toBe(100);
    expect(out.readiness.find((r) => r.key === 'feeder')?.pct).toBe(50);
  });

  it('summarizes admission funnel, class lock status, and deduplicated homebases', () => {
    const ops = summarizeOperations(
      [
        { student_target: 100, candidate: 140, candidate_pass: 95, became_student: 80, transfer: 5 },
        { student_target: 100, candidate: 160, candidate_pass: 105, became_student: 90, transfer: 3 },
      ],
      [
        { is_lock: true, total_member: 35 },
        { is_lock: false, student_count: 25 },
      ],
    );
    expect(ops).toEqual({
      totalCampaigns: 2,
      totalClasses: 2,
      lockedClasses: 1,
      openClasses: 1,
      totalClassEnrolled: 60,
      funnel: { target: 200, candidates: 300, passed: 200, enrolled: 170, transfer: 8 },
    });

    const lec = summarizeHomebases([
      { lecturer_id: 'l1', contract_name: 'Tetap', status_name: 'Aktif' },
      { lecturer_id: 'l1', contract_name: 'Tetap', status_name: 'Aktif' }, // duplicate
      { lecturer_id: 'l2', contract: { name: 'Tidak Tetap' }, status: { name: 'Cuti' } },
    ]);
    expect(lec.homebaseCount).toBe(2);
    expect(lec.byContract).toEqual([
      { name: 'Tetap', value: 1 },
      { name: 'Tidak Tetap', value: 1 },
    ]);
    expect(lec.byStatus).toEqual([
      { name: 'Aktif', value: 1 },
      { name: 'Cuti', value: 1 },
    ]);
  });

  it('builds cohort breakdown rows with YoY growth, top status, gender split, top religion, and GPA delta', () => {
    const statusLine: LineData = {
      categories: ['20221', '20231'],
      series: [
        { name: 'Aktif', values: [80, 100] },
        { name: 'Lulus', values: [20, 25] },
      ],
    };
    const genderLine: LineData = {
      categories: ['20221', '20231'],
      series: [
        { name: 'Perempuan', values: [60, 75] },
        { name: 'Laki-laki', values: [40, 50] },
      ],
    };
    const religionLine: LineData = {
      categories: ['20221', '20231'],
      series: [
        { name: 'Islam', values: [90, 110] },
        { name: 'Kristen', values: [10, 15] },
      ],
    };
    const gpaLine: LineData = {
      categories: ['20221', '20231'],
      series: [{ name: 'GPA', values: [3.2, 3.45] }],
    };

    const rows = buildCohortRows(statusLine, genderLine, religionLine, gpaLine);
    expect(rows).toHaveLength(2);
    expect(rows[0]).toMatchObject({
      code: '20221',
      total: 100,
      yoyPct: null,
      topStatus: { name: 'Aktif', count: 80 },
      topReligion: { name: 'Islam', count: 90 },
      gpa: 3.2,
      gpaDiff: null,
    });
    expect(rows[1]).toMatchObject({
      code: '20231',
      total: 125,
      yoyPct: 25,
      topStatus: { name: 'Aktif', count: 100 },
      topReligion: { name: 'Islam', count: 110 },
      gpa: 3.45,
      gpaDiff: 0.25,
    });
  });
});

describe('ChartSpec builders', () => {
  const fmt = (n: number) => String(n);

  it('builds specs and returns null for empty inputs', () => {
    expect(ageDistributionSpec([{ name: '19–21', value: 0 }], 'Students', fmt)).toBeNull();
    expect(ageDistributionSpec([{ name: '19–21', value: 12 }], 'Students', fmt)?.kind).toBe('bar');

    expect(crossTabSpec(null, fmt)).toBeNull();
    const ct = crossTabSpec(
      {
        categories: ['Belum Kawin', 'Kawin'],
        series: [
          { name: 'Perempuan', values: [10, 2] },
          { name: 'Empty', values: [0, 0] },
        ],
      },
      fmt,
      { stacked: true },
    );
    expect(ct?.stacked).toBe(true);
    expect(ct?.datasets).toHaveLength(1);

    expect(percentageBarsSpec([], 'Pct')).toBeNull();
    expect(percentageBarsSpec([{ name: 'Religion', value: 92 }], 'Pct')?.yMax).toBe(100);

    expect(ipsVsIpkSpec(null, 'IPS', 'IPK', fmt)).toBeNull();
    const trendSpec = ipsVsIpkSpec(
      {
        categories: ['20221', '20231'],
        series: [
          { name: 'IPS', values: [3.2, 3.4] },
          { name: 'IPK', values: [3.1, 3.3] },
        ],
      },
      'IPS',
      'IPK',
      fmt,
    );
    expect(trendSpec?.kind).toBe('line');
    expect(trendSpec?.yMax).toBe(4);

    expect(sksLoadSpec([{ name: '18–20 SKS', value: 15 }], 'Records', fmt)?.kind).toBe('bar');

    const funnel = admissionFunnelSpec(
      { target: 100, candidates: 120, passed: 90, enrolled: 80, transfer: 0 },
      { target: 'Target', candidates: 'Applicants', passed: 'Admitted', enrolled: 'Enrolled', transfer: 'Transfer' },
      fmt,
    );
    expect(funnel?.labels).toEqual(['Target', 'Applicants', 'Admitted', 'Enrolled']);
  });
});
