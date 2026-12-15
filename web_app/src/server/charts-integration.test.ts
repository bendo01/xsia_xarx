import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiMocks = vi.hoisted(() => ({
  apiFetch: vi.fn(),
  apiPaginated: vi.fn(),
}));

vi.mock('./api', () => ({
  apiFetch: apiMocks.apiFetch,
  apiPaginated: apiMocks.apiPaginated,
}));

import {
  loadAdministratorCounts,
  loadAdministratorSystemAnalytics,
  loadPersonStatistics,
  resetAdministratorChartCache,
} from './administrator';
import type { AuthState } from './auth';
import {
  loadInstitutionAnalytics,
  loadInstitutionDemographics,
  loadInstitutionSummary,
  resetInstitutionDemographicsCache,
  resetUnitOptionsCache,
} from './institution';
import { loadLecturerRecord } from './lecturer';
import { loadStudentProfile } from './student';
import { loadUnitDashboard, loadUnitDeepAnalytics, resetUnitDeepAnalyticsCache } from './unit';

const INST = '11111111-1111-4111-8111-111111111111';
const UNIT = '22222222-2222-4222-8222-222222222222';
const LEC = '33333333-3333-4333-8333-333333333333';
const IND = '44444444-4444-4444-8444-444444444444';
const STU = '55555555-5555-4555-8555-555555555555';

const adminAuth = {
  activeRole: 'administrator',
  activeRoleId: 'role-admin',
  activeRoleItem: { id: 'role-admin', name: 'Administrator', institution_id: INST },
} as AuthState;

beforeEach(() => {
  apiMocks.apiFetch.mockReset();
  apiMocks.apiPaginated.mockReset();
  resetAdministratorChartCache();
  resetUnitOptionsCache();
  resetInstitutionDemographicsCache();
  resetUnitDeepAnalyticsCache();
});

describe('optimized charts/* endpoint integration', () => {
  it('coalesces administrator counts, system analytics, and person statistics into ONE charts/administrator request', async () => {
    apiMocks.apiFetch.mockResolvedValueOnce({
      counts: {
        users: 50, roles: 60, permissions: 120, individuals: 500, institutions: 1, units: 10,
        employees: 40, staff: 12, students: 400, lecturers: 30, candidates: 80, courses: 200,
        curriculums: 15, teaches: 100, studentActivities: 900, detailActivities: 5000,
        submissions: 25, surveyConducts: 5, archives: 10, buildings: 3, rooms: 20,
      },
      system: {
        institutions: [{ id: INST, name: 'Univ A', code: 'UA', active: true }],
        units: { byType: [{ name: 'Program Studi', value: 10 }], active: 10, inactive: 0 },
        totalUnits: 10,
        feederParity: [{ name: 'Mahasiswa', app: 400, feeder: 400, diff: 0, coveragePct: 100 }],
        knowledge: { items: [], totalChunks: 0, indexedDocs: 0, unindexedDocs: 0, queueLength: 0, doclingAvailable: false },
      },
      personStatistics: {
        total: 500,
        deceased: 2,
        special_need: 1,
        social_protection_card_recipient: 15,
        distributions: [{ key: 'gender', label: 'Jenis Kelamin', items: [{ name: 'Perempuan', count: 260 }] }],
        age_groups: [{ name: '17-24', count: 380 }],
      },
    });

    const [counts, system, stats] = await Promise.all([
      loadAdministratorCounts(),
      loadAdministratorSystemAnalytics(adminAuth),
      loadPersonStatistics(adminAuth),
    ]);

    expect(apiMocks.apiFetch).toHaveBeenCalledTimes(1);
    expect(apiMocks.apiFetch).toHaveBeenCalledWith('charts/administrator');
    expect(apiMocks.apiPaginated).not.toHaveBeenCalled();
    expect(counts.students).toBe(400);
    expect(system.totalUnits).toBe(10);
    expect(stats.total).toBe(500);
  });

  it('coalesces institution summary, analytics, and demographics into ONE charts/institution/{id} request', async () => {
    apiMocks.apiFetch.mockResolvedValueOnce({
      institutionId: INST,
      institutionName: 'Institut Nusantara',
      failed: 0,
      summary: {
        units: 4,
        students: 300,
        activities: 800,
        candidates: 90,
        studentsByUnit: [{ name: 'Informatika', value: 300 }],
        studentsByStatus: [{ name: 'Aktif', value: 250 }],
      },
      totals: {
        programs: 1, active: 1, feederSynced: 1, students: 300, activeStudents: 250,
        courses: 45, credits: 144, curricula: 2, staff: 3, lecturers: 12,
        studentLecturerRatio: 20.8, gpa: 3.45, weightedGpa: 3.45,
      },
      studentTrend: { categories: ['20241'], series: [{ name: 'Aktif', values: [250] }] },
      registrantTrend: null,
      gpaTrend: null,
      religionTrend: null,
      studentRegions: [{ name: 'Kota Bandung', value: 120 }],
      lecturerGroups: [],
      lecturerRanks: [],
      courseCategories: [],
      programs: [{ id: UNIT, name: 'Informatika', code: 'IF', education: 'S1', parent: 'FT', active: true, feederSynced: true, loaded: true, students: 300, activeStudents: 250, latestStudents: 80, courses: 45, credits: 144, curricula: 2, staff: 3, gpa: 3.45, gpaPrev: 3.4, lecturers: 12, studentLecturerRatio: 20.8 }],
      demographics: {
        totalStudents: 300, fetchedStudents: 300, feederSyncedStudents: 280, registeredStudents: 300, nisnStudents: 290,
        demographicSample: { sampled: 300, total: 300, isSampled: false },
        maritalStatus: [{ name: 'Belum Kawin', value: 295 }],
        maritalStatusByGender: null, maritalStatusByCohort: null,
        religion: [{ name: 'Islam', value: 270 }], religionByGender: null,
        gender: [{ name: 'Laki-laki', value: 180 }],
        age: { buckets: [], average: 20.5, median: 20, min: 18, max: 25, knownCount: 300 },
        ageClassification: [], education: [], occupation: [], profession: [], income: [],
        identificationType: [], residenceProvince: [],
        flags: { specialNeed: 0, kipKps: 45, deceased: 0 },
        completeness: { items: [], overallPct: 95 },
      },
    });

    const [summary, analytics, demo] = await Promise.all([
      loadInstitutionSummary(INST, 'role-rectorat'),
      loadInstitutionAnalytics(INST, 'role-rectorat'),
      loadInstitutionDemographics(INST, 'role-rectorat'),
    ]);

    expect(apiMocks.apiFetch).toHaveBeenCalledTimes(1);
    expect(apiMocks.apiFetch).toHaveBeenCalledWith(`charts/institution/${INST}`);
    expect(apiMocks.apiPaginated).not.toHaveBeenCalled();
    expect(summary.students).toBe(300);
    expect(analytics.totals.studentLecturerRatio).toBe(20.8);
    expect(demo.demographicSample.isSampled).toBe(false);
  });

  it('coalesces unit dashboard and deep analytics into ONE charts/unit/{id} request', async () => {
    apiMocks.apiFetch.mockResolvedValueOnce({
      dashboard: { id: UNIT, name: 'Teknik Informatika', total_curriculum: 2 },
      deep: {
        totalStudents: 200, fetchedStudents: 200, feederSyncedStudents: 190, registeredStudents: 200, nisnStudents: 195,
        byStatus: [{ name: 'Aktif', value: 180 }], byCohort: [], bySelectionType: [], byRegistrationType: [], byCurriculum: [],
        demographicSample: { sampled: 200, total: 200, isSampled: false },
        maritalStatus: [], maritalStatusByGender: null, maritalStatusByCohort: null,
        religion: [], religionByGender: null, gender: [],
        age: { buckets: [], average: null, median: null, min: null, max: null, knownCount: 0 },
        ageClassification: [], education: [], occupation: [], profession: [], income: [],
        identificationType: [], residenceProvince: [],
        flags: { specialNeed: 0, kipKps: 10, deceased: 0 },
        completeness: { items: [], overallPct: 90 },
        activityStatus: [], financing: [],
        gpa: { tiers: [], meanIpk: 3.4, medianIpk: 3.45, minIpk: 2.5, maxIpk: 3.98, cumLaudePct: 35, atRiskPct: 2, recordedStudents: 180, meanSemesterSks: 20, meanCumulativeSks: 90, sksBuckets: [], ipsVsIpkTrend: null },
        courses: { totalCourses: 40, totalCredits: 144, avgCreditsPerCourse: 3.6, byCreditWeight: [], creditMix: [], readiness: [], feederSynced: 40, feederSyncPct: 100 },
        operations: { totalCampaigns: 8, totalClasses: 60, lockedClasses: 50, openClasses: 10, totalClassEnrolled: 1200, funnel: null },
        lecturers: { homebaseCount: 10, byContract: [], byStatus: [] },
      },
    });

    const [dash, deep] = await Promise.all([
      loadUnitDashboard(UNIT, 'scope-1'),
      loadUnitDeepAnalytics(UNIT, 'scope-1'),
    ]);

    expect(apiMocks.apiFetch).toHaveBeenCalledTimes(1);
    expect(apiMocks.apiFetch).toHaveBeenCalledWith(`charts/unit/${UNIT}`);
    expect(apiMocks.apiPaginated).not.toHaveBeenCalled();
    expect(dash.id).toBe(UNIT);
    expect(deep.totalStudents).toBe(200);
    expect(deep.gpa.meanIpk).toBe(3.4);
  });

  it('attaches pre-aggregated charts/lecturer/{id} onto lecturer record', async () => {
    apiMocks.apiFetch.mockImplementation(async (path: string) => {
      if (path === `academic/lecturer/master/lecturers/${LEC}`) {
        return { id: LEC, code: 'D01', name: 'Dr. Budi', individual_id: IND, assigned_teaches: [{ teach_id: 't1', lecturer_id: LEC, course_id: 'c1', planning: 16, realization: 15, credit: 3 }] };
      }
      if (path === `charts/lecturer/${LEC}`) {
        return {
          lecturerId: LEC,
          code: 'D01',
          nidn: '001122',
          name: 'Dr. Budi',
          totals: { classes: 12, credits: 36, planned: 192, realized: 180, completionRate: 94, coursesTaught: 4, academicAdvisees: 15, finalAssignmentAdvisees: 3 },
          yearlyTrend: [{ yearId: 'ay1', yearName: '2024/2025 Ganjil', yearCode: 20241, credits: 12, classes: 4, planned: 64, realized: 60 }],
          classesByCredit: [{ credit: 3, classes: 12 }],
          mostTaughtCourses: [{ name: 'Algoritma', value: 5 }],
        };
      }
      return null;
    });

    const rec = await loadLecturerRecord(LEC);
    expect(rec.chart?.totals.completionRate).toBe(94);
    expect(rec.chart?.yearlyTrend).toHaveLength(1);
  });

  it('uses charts/student/{id} and skips per-semester detail-activities N+1 calls', async () => {
    apiMocks.apiFetch.mockImplementation(async (path: string) => {
      if (path === `person/master/individual/${IND}`) {
        return { id: IND, name: 'Siti', students: [{ id: STU, code: '2023001' }] };
      }
      if (path === `academic/student/master/students/${STU}`) {
        return { id: STU, code: '2023001', individual_id: IND };
      }
      if (path === 'academic/student/campaign/student-activities') {
        return [{ id: 'a1', academic_year: { name: '2023 / 1' }, total_credit: 20, cumulative_index: 3.5 }];
      }
      if (path === 'academic/student/adviser/counsellors') {
        return [];
      }
      if (path === `charts/student/${STU}`) {
        return {
          studentId: STU,
          code: '2023001',
          name: 'Siti',
          totals: { latestIpk: 3.65, latestIps: 3.65, cumulativeSks: 20, latestSemesterSks: 20, semesterCount: 1, adviserCount: 0, bestSemesterIps: 3.65, bestSemesterLabel: '2023 / 1' },
          trend: [{ id: 'a1', label: '2023 / 1', ips: 3.65, ipk: 3.65, sks: 20, totalSks: 20 }],
        };
      }
      throw new Error(`Unexpected API call: ${path}`);
    });

    const profile = await loadStudentProfile(IND, { studentId: STU });
    expect(profile.trend).toEqual([{ id: 'a1', label: '2023 / 1', ips: 3.65, ipk: 3.65, sks: 20, totalSks: 20 }]);
    expect(apiMocks.apiFetch).not.toHaveBeenCalledWith('academic/student/campaign/detail-activities', expect.anything());
  });
});
