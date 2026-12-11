import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.hoisted(() => {
  process.env.SESSION_SECRET = 'test-secret-test-secret-test-secret-12';
});

const U1 = '11111111-1111-4111-8111-111111111111';
const U2 = '22222222-2222-4222-8222-222222222222';
const U_REKTORAT = '44444444-4444-4444-8444-444444444444';
const U_FAKULTAS = '55555555-5555-4555-8555-555555555555';
const PRODI = { code: 5, name: 'Program Studi Perguruan Tinggi' };
const counts = { units: 0, activities: 0 };
let failActivities = false;

vi.mock('./api', () => ({
  apiFetch: vi.fn(async (path: string) => {
    if (path === 'academic/campaign/transaction/activities') {
      counts.activities += 1;
      if (failActivities) throw new Error('down');
      return [{ id: 'a1', name: '2024/2025 Ganjil' }];
    }
    throw new Error(`unexpected ${path}`);
  }),
  apiPaginated: vi.fn(async (path: string, query?: Record<string, unknown>) => {
    if (path === 'institution/master/units') {
      counts.units += 1;
      return {
        data: [
          { id: U2, name: 'Gizi', institution_id: 'i1', unit_type: PRODI },
          { id: U1, name: 'Akuntansi', institution_id: 'i1', unit_type: PRODI },
          { id: U_REKTORAT, name: 'Rektorat Tritunas', institution_id: 'i1', unit_type: { code: 7, name: 'Rektorat Perguruan Tinggi' } },
          { id: U_FAKULTAS, name: 'Fakultas Kesehatan', institution_id: 'i1', unit_type: { code: 4, name: 'FAKULTAS-UNIT PENGELOLA PROGRAM STUDI' } },
          { id: '33333333-3333-4333-8333-333333333333', name: 'Lain', institution_id: 'other', unit_type: PRODI },
        ],
        pagination: { page: 1, per_page: 200, total_page: 1, total_data: 5 },
      };
    }
    if (path === 'academic/campaign/transaction/teaches') {
      if (query?.activity_id === 'a1') {
        return {
          data: [{ id: 't1', name: 'Kelas ARS', class_code: { id: 'cc1', name: 'A', unit_id: U1 }, course: { id: 'c1', code: 'ARS1', name: 'Manajemen RS', unit_id: U1 } }],
          pagination: { page: 1, per_page: 200, total_page: 1, total_data: 1 },
        };
      }
      // Simulates an API process that ignores `unit_id` and returns another unit's rows on page 1.
      return {
        data: [{ id: 't-other', name: 'Kelas Lain', class_code: { id: 'cc2', name: 'B', unit_id: U2 }, course: { id: 'c2', code: 'GZ1', name: 'Gizi', unit_id: U2 } }],
        pagination: { page: 1, per_page: 20, total_page: 1, total_data: 99 },
      };
    }
    throw new Error(`unexpected ${path}`);
  }),
}));

import { loadInstitutionUnitOptions, resetUnitOptionsCache, resolveInstitutionUnit } from './institution';
import { loadUnitActivityOptions, loadUnitTeaches, resetActivityOptionsCache } from './unit';

describe('unit options of the institution', () => {
  beforeEach(() => {
    counts.units = 0;
    resetUnitOptionsCache();
  });

  it('asks the API once per institution, sorted, and only for its own study-program units', async () => {
    const a = await loadInstitutionUnitOptions('i1');
    const b = await loadInstitutionUnitOptions('i1');
    expect(a.map((u) => u.name)).toEqual(['Akuntansi', 'Gizi']);
    expect(b).toBe(a);
    expect(counts.units).toBe(1);
    await loadInstitutionUnitOptions('i2');
    expect(counts.units).toBe(2);
  });

  it('resolving the chosen unit reuses the cached list and rejects foreign and non-prodi units', async () => {
    await resolveInstitutionUnit('i1', '');
    await expect(resolveInstitutionUnit('i1', '33333333-3333-4333-8333-333333333333')).rejects.toThrow('Unit not found'); // another institution's unit
    await expect(resolveInstitutionUnit('i1', U_REKTORAT)).rejects.toThrow('Unit not found'); // non-study-program unit
    await expect(resolveInstitutionUnit('i1', U_FAKULTAS)).rejects.toThrow('Unit not found'); // faculty, not study program
    expect((await resolveInstitutionUnit('i1', U1)).unitId).toBe(U1);
    expect((await resolveInstitutionUnit('i1', '')).unitId).toBe(U1); // none chosen: the first, A-Z
    expect(counts.units).toBe(1);
  });
});

describe('activity options of a unit', () => {
  beforeEach(() => {
    counts.activities = 0;
    failActivities = false;
    resetActivityOptionsCache();
  });

  it('asks the API once per unit', async () => {
    const a = await loadUnitActivityOptions('u1');
    expect(await loadUnitActivityOptions('u1')).toBe(a);
    expect(counts.activities).toBe(1);
    await loadUnitActivityOptions('u2');
    expect(counts.activities).toBe(2);
  });

  it('does not keep a failure', async () => {
    failActivities = true;
    expect(await loadUnitActivityOptions('u1')).toEqual([]);
    failActivities = false;
    expect(await loadUnitActivityOptions('u1')).toHaveLength(1);
    expect(counts.activities).toBe(2);
  });

  it('falls back to loading teaches per unit activity when the API ignores unit_id', async () => {
    const res = await loadUnitTeaches(U1, { page: 1, search: '', activityId: '', lock: '' }, 20);
    expect(res.data.map((r) => r.id)).toEqual(['t1']);
    expect(res.pagination.total_data).toBe(1);
  });
});
