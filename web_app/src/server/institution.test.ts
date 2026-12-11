import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiMocks = vi.hoisted(() => ({
  apiFetch: vi.fn(),
  apiPaginated: vi.fn(),
}));

vi.mock('./api', () => apiMocks);

import type { AuthState } from './auth';
import { isStudyProgram, isStudyProgramType, loadInstitutionCurriculumDetail, resetUnitOptionsCache, resolveMyInstitution } from './institution';

const MINE = '11111111-1111-4111-8111-111111111111';
const OTHER = '22222222-2222-4222-8222-222222222222';
const UNIT = '33333333-3333-4333-8333-333333333333';
const CUR = '44444444-4444-4444-8444-444444444444';
const SEM1 = '55555555-5555-4555-8555-555555555551';
const SEM2 = '55555555-5555-4555-8555-555555555552';

const auth = (over: Partial<AuthState> = {}) =>
  ({ activeRole: 'rectorat', activeRoleItem: { id: 'r', name: 'Rektor', institution_id: MINE }, ...over }) as AuthState;

beforeEach(() => {
  apiMocks.apiFetch.mockReset();
  apiMocks.apiPaginated.mockReset();
  resetUnitOptionsCache();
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
