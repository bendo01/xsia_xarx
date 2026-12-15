import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiMocks = vi.hoisted(() => ({
  apiFetch: vi.fn(),
  apiPaginated: vi.fn(),
}));

vi.mock('./api', () => apiMocks);

import type { AuthState } from './auth';
import {
  countActiveHomebaseLecturers,
  isInactiveLecturerStatus,
  isStudyProgram,
  isStudyProgramType,
  loadInstitutionActivityDetail,
  loadInstitutionAnalytics,
  loadInstitutionClassCodeDetail,
  loadInstitutionCourseDetail,
  loadInstitutionCurriculumDetail,
  loadInstitutionDemographics,
  loadInstitutionPrograms,
  loadInstitutionTeachDetail,
  loadInstitutionUnitOptions,
  resetInstitutionDemographicsCache,
  resetUnitOptionsCache,
  resolveMyInstitution,
  sumActiveStudentsFromTrend,
} from './institution';

const MINE = '11111111-1111-4111-8111-111111111111';
const OTHER = '22222222-2222-4222-8222-222222222222';
const UNIT = '33333333-3333-4333-8333-333333333333';
const CUR = '44444444-4444-4444-8444-444444444444';
const ACT = '66666666-6666-4666-8666-666666666666';
const TEACH = '77777777-7777-4777-8777-777777777777';
const CC = '88888888-8888-4888-8888-888888888888';
const COURSE = '99999999-9999-4999-8999-999999999999';
const SEM1 = '55555555-5555-4555-8555-555555555551';
const SEM2 = '55555555-5555-4555-8555-555555555552';

const auth = (over: Partial<AuthState> = {}) =>
  ({ activeRole: 'rectorat', activeRoleItem: { id: 'r', name: 'Rektor', institution_id: MINE }, ...over }) as AuthState;

beforeEach(() => {
  apiMocks.apiFetch.mockReset();
  apiMocks.apiPaginated.mockReset();
  resetUnitOptionsCache();
  resetInstitutionDemographicsCache();
});

describe('resolveMyInstitution', () => {
  it('resolves a placeholder to the role institution', () => {
    expect(resolveMyInstitution(auth(), '[id]')).toBe(MINE);
    expect(resolveMyInstitution(auth(), '')).toBe(MINE);
  });
  it('falls back to the configured default', () => {
    expect(resolveMyInstitution(auth({ activeRoleItem: null, defaultInstitutionId: OTHER }), '[id]')).toBe(OTHER);
  });
  it('accepts its own id and rejects another institution', () => {
    expect(resolveMyInstitution(auth(), MINE)).toBe(MINE);
    expect(() => resolveMyInstitution(auth(), OTHER)).toThrow('Institution not found');
  });
  it('rejects other roles', () => {
    expect(() => resolveMyInstitution(auth({ activeRole: 'student' }), MINE)).toThrow('Forbidden');
  });
});

describe('isStudyProgram / isStudyProgramType', () => {
  it('accepts study program types and rejects faculties, bureaus, and rectorates', () => {
    expect(isStudyProgram('Program Studi Perguruan Tinggi')).toBe(true);
    expect(isStudyProgram('Prodi')).toBe(true);
    expect(isStudyProgram('Study Program')).toBe(true);
    expect(isStudyProgram('FAKULTAS-UNIT PENGELOLA PROGRAM STUDI')).toBe(false);
    expect(isStudyProgram('Rektorat Perguruan Tinggi')).toBe(false);
    expect(isStudyProgram('Biro Administrasi Umum')).toBe(false);
    expect(isStudyProgram('Jurusan Perguruan Tinggi')).toBe(false);

    expect(isStudyProgramType({ code: 5, name: 'Program Studi Perguruan Tinggi' })).toBe(true);
    expect(isStudyProgramType({ code: 4, name: 'FAKULTAS-UNIT PENGELOLA PROGRAM STUDI' })).toBe(false);
    expect(isStudyProgramType({ code: 7, name: 'Rektorat Perguruan Tinggi' })).toBe(false);
    expect(isStudyProgramType(null)).toBe(false);
  });
});

describe('loadInstitutionCurriculumDetail', () => {
  function mockUnitsAndSemesters() {
    apiMocks.apiPaginated.mockImplementation(async (path: string) => {
      if (path === 'institution/master/units') {
        return { data: [{ id: UNIT, name: 'Prodi A', institution_id: MINE, unit_type: { code: 5 } }], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 } };
      }
      if (path === 'academic/course/reference/semesters') {
        return { data: [{ id: SEM2, code: 2, name: 'Semester 2' }, { id: SEM1, code: 1, name: 'Semester 1' }], pagination: { page: 1, per_page: 100, total_page: 1, total_data: 2 } };
      }
      return { data: [], pagination: { page: 1, per_page: 20, total_page: 1, total_data: 0 } };
    });
  }

  it('loads curriculum with semester names and sorts courses by semester code then course code', async () => {
    mockUnitsAndSemesters();
    apiMocks.apiFetch.mockResolvedValue({
      id: CUR,
      name: 'Kurikulum 2024',
      unit_id: UNIT,
      curriculum_details: [
        { id: 'd1', semester_id: SEM2, credit: 3, course: { code: 'MK201', name: 'Lanjutan' } },
        { id: 'd2', semester_id: SEM1, credit: 2, course: { code: 'MK102', name: 'Dasar B' } },
        { id: 'd3', semester_id: SEM1, credit: 2, course: { code: 'MK101', name: 'Dasar A' } },
      ],
    });
    const res = await loadInstitutionCurriculumDetail(MINE, CUR);
    expect(res.curriculum.name).toBe('Kurikulum 2024');
    expect(res.details.map((d) => [d.semester_name, d.course.code])).toEqual([
      ['Semester 1', 'MK101'],
      ['Semester 1', 'MK102'],
      ['Semester 2', 'MK201'],
    ]);
  });

  it('rejects curricula belonging to another institution and malformed ids', async () => {
    mockUnitsAndSemesters();
    apiMocks.apiFetch.mockResolvedValue({ id: CUR, name: 'Foreign', unit_id: OTHER, curriculum_details: [] });
    await expect(loadInstitutionCurriculumDetail(MINE, CUR)).rejects.toThrow('Not found');
    await expect(loadInstitutionCurriculumDetail(MINE, '../bad')).rejects.toThrow('Not found');
  });
});

describe('loadInstitutionActivityDetail', () => {
  function mockActivityDeps() {
    apiMocks.apiPaginated.mockImplementation(async (path: string) => {
      if (path === 'institution/master/units') {
        return { data: [{ id: UNIT, name: 'Prodi A', institution_id: MINE, unit_type: { code: 5 } }], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 } };
      }
      if (path === 'academic/campaign/transaction/teach-decrees') {
        return {
          data: [
            { id: 'dec-1', decree_number: 'SK-01', decree_date: '2024-08-01', activity_id: ACT },
            { id: 'dec-other', decree_number: 'SK-99', decree_date: '2024-08-01', activity_id: OTHER },
          ],
          pagination: { page: 1, per_page: 100, total_page: 1, total_data: 2 },
        };
      }
      if (path === 'academic/campaign/transaction/teaches') {
        return {
          data: [
            { id: 't2', activity_id: ACT, course: { code: 'MK200', name: 'B' } },
            { id: 't1', activity_id: ACT, course: { code: 'MK100', name: 'A' } },
            { id: 't-other', activity_id: OTHER, course: { code: 'MK999', name: 'X' } },
          ],
          pagination: { page: 1, per_page: 200, total_page: 1, total_data: 3 },
        };
      }
      return { data: [], pagination: { page: 1, per_page: 20, total_page: 1, total_data: 0 } };
    });
  }

  it('loads activity metadata, filtered decrees, and sorted classes', async () => {
    mockActivityDeps();
    apiMocks.apiFetch.mockResolvedValue({ id: ACT, name: 'Aktivitas 2024/1', unit_id: UNIT });
    const res = await loadInstitutionActivityDetail(MINE, ACT);
    expect(res.activity.name).toBe('Aktivitas 2024/1');
    expect(res.unitName).toBe('Prodi A');
    expect(res.decrees.map((d) => d.id)).toEqual(['dec-1']);
    expect(res.teaches.map((t) => t.course.code)).toEqual(['MK100', 'MK200']);
  });

  it('rejects activities outside the institution and malformed ids', async () => {
    mockActivityDeps();
    apiMocks.apiFetch.mockResolvedValue({ id: ACT, name: 'Foreign', unit_id: OTHER });
    await expect(loadInstitutionActivityDetail(MINE, ACT)).rejects.toThrow('Not found');
    await expect(loadInstitutionActivityDetail(MINE, 'not-a-uuid')).rejects.toThrow('Not found');
  });
});

describe('loadInstitutionTeachDetail', () => {
  function mockTeachDeps(schedules: Record<string, any>[] = []) {
    apiMocks.apiPaginated.mockImplementation(async (path: string) => {
      if (path === 'institution/master/units') {
        return { data: [{ id: UNIT, name: 'Prodi A', institution_id: MINE, unit_type: { code: 5 } }], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 } };
      }
      if (path === 'academic/campaign/transaction/schedules') {
        return { data: schedules, pagination: { page: 1, per_page: 100, total_page: 1, total_data: schedules.length } };
      }
      return { data: [], pagination: { page: 1, per_page: 20, total_page: 1, total_data: 0 } };
    });
  }

  it('loads teach metadata, filtered schedules, and weekday/room names', async () => {
    mockTeachDeps([
      { id: 's1', teach_id: TEACH, weekday_id: 'wd-1', room_id: 'rm-1', start_hour: '08:00:00', end_hour: '09:40:00' },
      { id: 's-other', teach_id: OTHER, weekday_id: 'wd-1', room_id: 'rm-1', start_hour: '10:00:00', end_hour: '11:40:00' },
    ]);
    apiMocks.apiFetch.mockImplementation(async (path: string) => {
      if (path === `academic/campaign/transaction/teaches/${TEACH}`) {
        return {
          id: TEACH,
          name: 'Algoritma',
          course: { code: 'IF101', name: 'Algoritma', unit_id: UNIT },
          class_code: { name: 'A', unit_id: UNIT },
          activity: { id: ACT, name: 'Aktivitas 2024/1', unit_id: UNIT },
          teach_lecturers: [{ id: 'tl1', lecturer_id: 'l1', name: 'Dr. Budi' }],
          detail_activities: [{ id: 'da1', student_nim: '2024001', student_name: 'Ani' }],
          teach_evaluations: [{ id: 'te1', thread: 1, name: 'UTS', evaluation_weight: 50 }],
        };
      }
      if (path === 'general/reference/weekdays') return [{ id: 'wd-1', name: 'Senin' }];
      if (path === 'building/master/rooms') return [{ id: 'rm-1', alphabet_code: 'R101', name: 'Lab 1', unit_id: UNIT }];
      return null;
    });

    const res = await loadInstitutionTeachDetail(MINE, TEACH);
    expect(res.unitId).toBe(UNIT);
    expect(res.unitName).toBe('Prodi A');
    expect(res.teach.course.code).toBe('IF101');
    expect(res.schedules.map((s) => s.id)).toEqual(['s1']);
    expect(res.scheduleNames).toEqual({
      weekday: { 'wd-1': 'Senin' },
      room: { 'rm-1': 'R101 · Lab 1' },
    });
  });

  it('rejects teaching classes outside the institution and malformed ids', async () => {
    mockTeachDeps([]);
    apiMocks.apiFetch.mockResolvedValue({
      id: TEACH,
      name: 'Foreign',
      course: { unit_id: OTHER },
      class_code: { unit_id: OTHER },
      activity: { unit_id: OTHER },
    });
    await expect(loadInstitutionTeachDetail(MINE, TEACH)).rejects.toThrow('Not found');
    await expect(loadInstitutionTeachDetail(MINE, 'not-a-uuid')).rejects.toThrow('Not found');
  });
});

describe('loadInstitutionClassCodeDetail', () => {
  function mockClassCodeDeps() {
    apiMocks.apiPaginated.mockImplementation(async (path: string) => {
      if (path === 'institution/master/units') {
        return { data: [{ id: UNIT, name: 'Prodi A', institution_id: MINE, unit_type: { code: 5 } }], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 } };
      }
      if (path === 'academic/campaign/transaction/teaches') {
        return {
          data: [
            { id: 't2', class_code_id: CC, course: { code: 'IF201', name: 'Struktur Data' } },
            { id: 't1', class_code_id: CC, course: { code: 'IF101', name: 'Algoritma' } },
            { id: 't-other', class_code_id: OTHER, course: { code: 'IF999', name: 'Lain' } },
          ],
          pagination: { page: 1, per_page: 200, total_page: 1, total_data: 3 },
        };
      }
      return { data: [], pagination: { page: 1, per_page: 20, total_page: 1, total_data: 0 } };
    });
  }

  it('loads class code metadata, resolves its activity, and sorts scheduled teaches', async () => {
    mockClassCodeDeps();
    apiMocks.apiFetch.mockImplementation(async (path: string) => {
      if (path === `academic/campaign/transaction/class-codes/${CC}`) {
        return { id: CC, name: 'Kelas A', alphabet_code: 'A', code: 1, capacity: 40, unit_id: UNIT, activity_id: ACT };
      }
      if (path === `academic/campaign/transaction/activities/${ACT}`) {
        return { id: ACT, name: 'Aktivitas 2024/1', unit_id: UNIT };
      }
      return null;
    });

    const res = await loadInstitutionClassCodeDetail(MINE, CC);
    expect(res.unitId).toBe(UNIT);
    expect(res.unitName).toBe('Prodi A');
    expect(res.classCode.name).toBe('Kelas A');
    expect(res.classCode.activity.name).toBe('Aktivitas 2024/1');
    expect(res.teaches.map((t) => t.course.code)).toEqual(['IF101', 'IF201']);
  });

  it('rejects class codes outside the institution and malformed ids', async () => {
    mockClassCodeDeps();
    apiMocks.apiFetch.mockResolvedValue({ id: CC, name: 'Foreign', unit_id: OTHER });
    await expect(loadInstitutionClassCodeDetail(MINE, CC)).rejects.toThrow('Not found');
    await expect(loadInstitutionClassCodeDetail(MINE, 'not-a-uuid')).rejects.toThrow('Not found');
  });
});

describe('loadInstitutionCourseDetail', () => {
  function mockCourseDeps() {
    apiMocks.apiPaginated.mockImplementation(async (path: string) => {
      if (path === 'institution/master/units') {
        return { data: [{ id: UNIT, name: 'Prodi A', institution_id: MINE, unit_type: { code: 5 } }], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 } };
      }
      if (path === 'academic/course/master/course-learn-plannings') {
        return {
          data: [
            { id: 'lp2', course_id: COURSE, code: 2, name: 'Pertemuan 2' },
            { id: 'lp1', course_id: COURSE, code: 1, name: 'Pertemuan 1' },
            { id: 'lp-other', course_id: OTHER, code: 1, name: 'Lain' },
          ],
          pagination: { page: 1, per_page: 100, total_page: 1, total_data: 3 },
        };
      }
      if (path === 'academic/course/master/course-evaluation-plannings') {
        return {
          data: [
            { id: 'ep1', course_id: COURSE, code: 1, name: 'UTS', percentage: 40, evaluation_type_id: 'et-1' },
            { id: 'ep2', course_id: COURSE, code: 2, name: 'UAS', percentage: 60, evaluation_type_id: 'et-2' },
          ],
          pagination: { page: 1, per_page: 100, total_page: 1, total_data: 2 },
        };
      }
      if (path === 'academic/campaign/transaction/teaches') {
        return {
          data: [
            { id: 't1', course_id: COURSE, activity: { id: ACT, name: '2024/1' }, class_code: { id: CC, name: 'A' }, enrolled_count: 30 },
            { id: 't-other', course_id: OTHER, activity: { id: ACT, name: '2024/1' }, class_code: { id: CC, name: 'Z' } },
          ],
          pagination: { page: 1, per_page: 200, total_page: 1, total_data: 2 },
        };
      }
      if (path === 'academic/course/reference/varieties') return { data: [{ id: 'v-1', name: 'Wajib' }], pagination: { page: 1, per_page: 100, total_page: 1, total_data: 1 } };
      if (path === 'academic/course/reference/groups') return { data: [{ id: 'g-1', name: 'MKK' }], pagination: { page: 1, per_page: 100, total_page: 1, total_data: 1 } };
      if (path === 'academic/course/reference/competences') return { data: [{ id: 'c-1', name: 'Utama' }], pagination: { page: 1, per_page: 100, total_page: 1, total_data: 1 } };
      if (path === 'academic/course/reference/evaluation-types') {
        return {
          data: [{ id: 'et-1', name: 'Ujian Tengah' }, { id: 'et-2', name: 'Ujian Akhir' }],
          pagination: { page: 1, per_page: 100, total_page: 1, total_data: 2 },
        };
      }
      return { data: [], pagination: { page: 1, per_page: 20, total_page: 1, total_data: 0 } };
    });
  }

  it('loads course with reference names, sorted learn/eval plannings, and teaches', async () => {
    mockCourseDeps();
    apiMocks.apiFetch.mockResolvedValue({
      id: COURSE,
      code: 'IF101',
      name: 'Algoritma',
      total_credit: 3,
      unit_id: UNIT,
      variety_id: 'v-1',
      group_id: 'g-1',
      competence_id: 'c-1',
    });

    const res = await loadInstitutionCourseDetail(MINE, COURSE);
    expect(res.unitId).toBe(UNIT);
    expect(res.unitName).toBe('Prodi A');
    expect(res.course.variety_name).toBe('Wajib');
    expect(res.course.group_name).toBe('MKK');
    expect(res.course.competence_name).toBe('Utama');
    expect(res.learnPlannings.map((lp) => lp.id)).toEqual(['lp1', 'lp2']);
    expect(res.evaluationPlannings.map((ep) => [ep.name, ep.evaluation_type_name])).toEqual([
      ['UTS', 'Ujian Tengah'],
      ['UAS', 'Ujian Akhir'],
    ]);
    expect(res.teaches.map((t) => t.id)).toEqual(['t1']);
  });

  it('rejects courses outside the institution and malformed ids', async () => {
    mockCourseDeps();
    apiMocks.apiFetch.mockResolvedValue({ id: COURSE, code: 'X', name: 'Foreign', unit_id: OTHER });
    await expect(loadInstitutionCourseDetail(MINE, COURSE)).rejects.toThrow('Not found');
    await expect(loadInstitutionCourseDetail(MINE, 'not-a-uuid')).rejects.toThrow('Not found');
  });
});

describe('loadInstitutionDemographics', () => {
  const IND1 = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1';
  const IND2 = 'aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2';

  it('deduplicates student individuals, aggregates person references, and caches by scope', async () => {
    apiMocks.apiPaginated.mockResolvedValueOnce({
      data: [
        { id: 's1', individual_id: IND1, unit_id: UNIT, academic_year_name: '20231', registered: true, nisn: '123', id_mahasiswa: 'f1' },
        { id: 's2', individual_id: IND1, unit_id: UNIT, academic_year_name: '20231', registered: true }, // duplicate individual
        { id: 's3', individual_id: IND2, unit_id: UNIT, academic_year_name: '20241', registered: false },
      ],
      pagination: { page: 1, per_page: 200, total_page: 1, total_data: 3 },
    });
    apiMocks.apiFetch.mockImplementation(async (path: string) => {
      if (path === `person/master/individual/${IND1}`) {
        return {
          individual: { birth_date: '2004-01-10', is_special_need: false, is_social_protection_card_recipient: true, is_deceased: false },
          gender: { name: 'Perempuan' },
          religion: { name: 'Islam' },
          marital_status: { name: 'Belum Kawin' },
          education: { name: 'SMA' },
          occupation: { name: 'Mahasiswa' },
          profession: { name: 'Pelajar' },
          income: { name: '< 2 Juta' },
          identification_type: { name: 'KTP' },
          age_classification: { name: 'Dewasa Muda' },
          residences: [{ province_name: 'Jawa Barat' }],
        };
      }
      if (path === `person/master/individual/${IND2}`) {
        return {
          individual: { birth_date: '2000-02-20', is_special_need: true, is_social_protection_card_recipient: false, is_deceased: false },
          gender: { name: 'Laki-laki' },
          religion: { name: 'Kristen' },
          marital_status: { name: 'Kawin' },
          education: { name: 'SMK' },
          occupation: { name: 'Karyawan' },
          profession: { name: 'Teknisi' },
          income: { name: '2 - 5 Juta' },
          identification_type: { name: 'KTP' },
          age_classification: { name: 'Dewasa' },
          residences: [{ province_name: 'DKI Jakarta' }],
        };
      }
      return null;
    });

    const first = await loadInstitutionDemographics(MINE, 'role-1');
    expect(first.totalStudents).toBe(3);
    expect(first.demographicSample.sampled).toBe(2);
    expect(first.maritalStatus).toEqual([
      { name: 'Belum Kawin', value: 1 },
      { name: 'Kawin', value: 1 },
    ]);
    expect(first.religion).toEqual([
      { name: 'Islam', value: 1 },
      { name: 'Kristen', value: 1 },
    ]);
    expect(first.profession).toEqual([
      { name: 'Pelajar', value: 1 },
      { name: 'Teknisi', value: 1 },
    ]);
    expect(first.flags).toEqual({ specialNeed: 1, kipKps: 1, deceased: 0 });
    expect(apiMocks.apiFetch.mock.calls.filter(([p]) => String(p).startsWith('person/master/individual/'))).toHaveLength(2);

    // Cached for the same scope + institution
    const second = await loadInstitutionDemographics(MINE, 'role-1');
    expect(second).toBe(first);
    expect(apiMocks.apiPaginated).toHaveBeenCalledTimes(1);
  });
});

describe('loadInstitutionPrograms deduplication and caching', () => {
  it('coalesces concurrent program and unit-option loads into a single API call and does not cache failures', async () => {
    apiMocks.apiPaginated.mockRejectedValueOnce(new Error('pool timeout'));
    await expect(loadInstitutionPrograms(MINE)).rejects.toThrow('pool timeout');

    let resolveUnits!: (value: unknown) => void;
    apiMocks.apiPaginated.mockImplementationOnce(
      () => new Promise((resolve) => { resolveUnits = resolve; }),
    );

    const p1 = loadInstitutionPrograms(MINE);
    const p2 = loadInstitutionPrograms(MINE);
    const p3 = loadInstitutionUnitOptions(MINE);

    expect(apiMocks.apiPaginated).toHaveBeenCalledTimes(2);
    resolveUnits({
      data: [{ id: UNIT, name: 'Prodi A', code: 'PA', institution_id: MINE, unit_type: { code: 5 } }],
      pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 },
    });

    const [programs1, programs2, options] = await Promise.all([p1, p2, p3]);
    expect(programs1).toEqual(programs2);
    expect(options).toEqual([{ id: UNIT, name: 'Prodi A' }]);
    expect(apiMocks.apiPaginated).toHaveBeenCalledTimes(2);
  });
});

describe('loadInstitutionAnalytics lecturer-to-student ratio', () => {
  it('computes ratio from active students and unique active homebase lecturers (not staff academic groups)', async () => {
    const ST_ACTIVE = 'st-active';
    const ST_GRAD = 'st-grad';
    const LEC_ACTIVE = 'lec-active';
    const LEC_RETIRED = 'lec-retired';

    apiMocks.apiPaginated.mockImplementation(async (path: string, q: Record<string, any> = {}) => {
      if (path === 'institution/master/units') {
        return {
          data: [{ id: UNIT, name: 'Teknik Keselamatan', code: 'TK', institution_id: MINE, unit_type: { code: 5 } }],
          pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 },
        };
      }
      if (path === 'academic/student/reference/statuses') {
        return {
          data: [
            { id: ST_ACTIVE, name: 'Aktif' },
            { id: ST_GRAD, name: 'Lulus' },
            { id: 'st-inactive', name: 'Non-Aktif' },
          ],
          pagination: { page: 1, per_page: 100, total_page: 1, total_data: 3 },
        };
      }
      if (path === 'academic/lecturer/reference/statuses') {
        return {
          data: [
            { id: LEC_ACTIVE, name: 'Aktif' },
            { id: LEC_RETIRED, name: 'Pensiun' },
          ],
          pagination: { page: 1, per_page: 100, total_page: 1, total_data: 2 },
        };
      }
      if (path === 'academic/student/master/students') {
        // 465 total students across all cohorts, but only 210 currently Aktif
        const total = q.status_ids === ST_ACTIVE ? 210 : 465;
        return { data: [], pagination: { page: 1, per_page: 1, total_page: total, total_data: total } };
      }
      if (path === 'academic/lecturer/transaction/homebases') {
        // 10 unique active homebase lecturers (1 duplicate + 1 retired + 1 foreign unit filtered out)
        const activeRows = Array.from({ length: 10 }, (_, i) => ({
          id: `hb-${i}`,
          lecturer_id: `lec-${i}`,
          unit_id: UNIT,
          status_id: LEC_ACTIVE,
        }));
        return {
          data: [
            ...activeRows,
            { id: 'hb-dup', lecturer_id: 'lec-0', unit_id: UNIT, status_id: LEC_ACTIVE },
            { id: 'hb-ret', lecturer_id: 'lec-ret', unit_id: UNIT, status_id: LEC_RETIRED },
            { id: 'hb-other', lecturer_id: 'lec-other', unit_id: OTHER, status_id: LEC_ACTIVE },
          ],
          pagination: { page: 1, per_page: 500, total_page: 1, total_data: 13 },
        };
      }
      return { data: [], pagination: { page: 1, per_page: 20, total_page: 1, total_data: 0 } };
    });

    apiMocks.apiFetch.mockImplementation(async (path: string) => {
      if (path === `institution/master/units/${UNIT}/dashboard`) {
        return {
          id: UNIT,
          name: 'Teknik Keselamatan',
          institution: { name: 'Institut Nusantara' },
          // Only 1 staff member has an academic_group record — must NOT be used as lecturer count
          lecturer_academic_group_distribution: { series: [{ data: [{ name: 'Lektor', value: 1 }] }] },
        };
      }
      return null;
    });

    const analytics = await loadInstitutionAnalytics(MINE, 'role-rectorat');
    expect(analytics.programs).toHaveLength(1);
    const tk = analytics.programs[0];
    expect(tk.students).toBe(465);
    expect(tk.activeStudents).toBe(210);
    expect(tk.lecturers).toBe(10);
    expect(tk.studentLecturerRatio).toBe(21);
    expect(analytics.totals.students).toBe(465);
    expect(analytics.totals.activeStudents).toBe(210);
    expect(analytics.totals.lecturers).toBe(10);
    expect(analytics.totals.studentLecturerRatio).toBe(21);
  });

  it('helper functions classify inactive lecturer statuses, deduplicate homebases, and sum active trend series', () => {
    expect(isInactiveLecturerStatus('Aktif')).toBe(false);
    expect(isInactiveLecturerStatus('Tugas Belajar')).toBe(false);
    expect(isInactiveLecturerStatus('Non-Aktif')).toBe(true);
    expect(isInactiveLecturerStatus('Tidak Aktif')).toBe(true);
    expect(isInactiveLecturerStatus('Pensiun')).toBe(true);
    expect(isInactiveLecturerStatus('Keluar')).toBe(true);

    expect(
      countActiveHomebaseLecturers(
        [
          { lecturer_id: 'l1', unit_id: UNIT, status_id: 'ok' },
          { lecturer_id: 'l1', unit_id: UNIT, status_id: 'ok' },
          { lecturer_id: 'l2', unit_id: UNIT, status_id: 'bad' },
          { lecturer_id: 'l3', unit_id: UNIT, status_name: 'Non-Aktif' },
          { lecturer_id: 'l4', unit_id: OTHER, status_id: 'ok' },
        ],
        UNIT,
        new Set(['bad']),
      ),
    ).toBe(1);

    expect(
      sumActiveStudentsFromTrend({
        categories: ['20221', '20231'],
        series: [
          { name: 'Aktif', values: [100, 110] },
          { name: 'Lulus', values: [200, 55] },
          { name: 'Non-Aktif', values: [10, 5] },
        ],
      }),
    ).toBe(210);
  });
});
