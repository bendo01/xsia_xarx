import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.hoisted(() => {
  process.env.SESSION_SECRET = 'test-secret-test-secret-test-secret-12';
});

const PRODI_TYPE_ID = '019759fd-36e8-4f43-80ed-4f687a48145d';
const REKTORAT_TYPE_ID = '349d435e-0272-4230-bbd1-5729aca8e356';
const FAKULTAS_TYPE_ID = 'dff15e51-c42d-450d-8650-2afe2994998d';

vi.mock('./api', () => ({
  apiFetch: vi.fn(async () => ({})),
  apiPaginated: vi.fn(async (path: string) => {
    if (path === 'institution/reference/unit-types') {
      return {
        data: [
          { id: FAKULTAS_TYPE_ID, code: 4, name: 'FAKULTAS-UNIT PENGELOLA PROGRAM STUDI' },
          { id: PRODI_TYPE_ID, code: 5, name: 'Program Studi Perguruan Tinggi' },
          { id: REKTORAT_TYPE_ID, code: 7, name: 'Rektorat Perguruan Tinggi' },
        ],
        pagination: { page: 1, per_page: 200, total_page: 1, total_data: 3 },
      };
    }
    if (path === 'institution/master/units') {
      return {
        data: [
          { id: 'u1', code: '13211', name: 'Gizi', unit_type_id: PRODI_TYPE_ID },
          { id: 'u2', code: 'REKTORAT', name: 'Rektorat Tritunas', unit_type_id: REKTORAT_TYPE_ID },
          { id: 'u3', code: 'FK', name: 'Fakultas Kesehatan', unit_type_id: FAKULTAS_TYPE_ID },
        ],
        pagination: { page: 1, per_page: 200, total_page: 1, total_data: 3 },
      };
    }
    return { data: [], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 0 } };
  }),
}));

import { listAdminRecords, loadAdminForm, loadAdminRecord, redact, removeAdminRecord, saveAdminRecord, searchOptions } from './admin-crud';
import type { AuthState } from './auth';
import { resetUnitOptionsCache } from './institution';

const ID = '11111111-1111-4111-8111-111111111111';
const as = (activeRole: string) => ({ activeRole }) as AuthState;

beforeEach(() => {
  resetUnitOptionsCache();
});

describe('admin crud guards', () => {
  it('rejects every non-administrator role before touching the API', async () => {
    for (const role of ['rectorat', 'student', 'lecturer', 'course_department', 'guest']) {
      await expect(listAdminRecords(as(role), 'unit', 1, '', 20)).rejects.toThrow('Forbidden');
      await expect(loadAdminForm(as(role), 'unit', '')).rejects.toThrow('Forbidden');
      await expect(saveAdminRecord(as(role), 'unit', null, {})).rejects.toThrow('Forbidden');
      await expect(removeAdminRecord(as(role), 'unit', ID)).rejects.toThrow('Forbidden');
    }
  });
  it('rejects unknown resources and bad ids for an administrator', async () => {
    await expect(listAdminRecords(as('administrator'), 'nope', 1, '', 20)).rejects.toThrow('Not found');
    await expect(loadAdminForm(as('administrator'), 'unit', 'not-a-uuid')).rejects.toThrow('Not found');
    await expect(removeAdminRecord(as('administrator'), 'unit', 'x')).rejects.toThrow('Not found');
  });
  it('returns field errors without calling the API when the form is invalid', async () => {
    const res = await saveAdminRecord(as('administrator'), 'unit', null, { name: '' });
    expect(res).toMatchObject({ ok: false, errors: { name: 'required' } });
  });
});

describe('loadAdminForm unit options', () => {
  it('only populates unit dropdown options with study-program units', async () => {
    const form = await loadAdminForm(as('administrator'), 'staff', '');
    expect(form.options.unit).toEqual([{ id: 'u1', name: '13211 · Gizi' }]);
  });
});

describe('searchOptions', () => {
  it('is administrator-only and limited to the resource\'s own lookup sources', async () => {
    await expect(searchOptions(as('rectorat'), 'staff', 'employee', 'x')).rejects.toThrow('Forbidden');
    await expect(searchOptions(as('administrator'), 'staff', 'user', 'x')).rejects.toThrow('Not found');
    await expect(searchOptions(as('administrator'), 'staff', 'employee', '  ')).resolves.toEqual([]);
  });
});

describe('loadAdminRecord', () => {
  it('is administrator-only and rejects unknown resources and bad ids', async () => {
    await expect(loadAdminRecord(as('student'), 'unit', ID)).rejects.toThrow('Forbidden');
    await expect(loadAdminRecord(as('administrator'), 'nope', ID)).rejects.toThrow('Not found');
    await expect(loadAdminRecord(as('administrator'), 'unit', 'x')).rejects.toThrow('Not found');
  });
});

describe('redact', () => {
  it('drops password hashes, api keys and one-time tokens but keeps the data', () => {
    const row = { id: ID, name: 'A', email: 'a@x.id', password: 'hash', api_key: 'k', reset_token: 't', email_verification_token: 'v', magic_link_token: 'm', magic_link_expiration: 'd', is_active: true };
    expect(redact(row)).toEqual({ id: ID, name: 'A', email: 'a@x.id', is_active: true });
  });
  it('refuses to create users here', async () => {
    await expect(saveAdminRecord(as('administrator'), 'auth-user', null, { name: 'x', email: 'x@y.id' })).rejects.toThrow('Not found');
  });
});
