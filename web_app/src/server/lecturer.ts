// Aggregates what the lecturer pages need. The lecturer "show" endpoint eagerly loads
// homebases, ranks, groups and assigned classes, so one call replaces the old client's
// five sequential browser requests; the token never leaves the server.
import { markSafeError } from '@solidjs/web';

import { apiFetch } from './api';
import type { AuthState } from './auth';
import { isUnitLecturer, resolveMyUnit } from './unit';
import { asList, resolveIndividualId, shapeIndividual } from '../lib/student-select';
import type { AssignedTeach, LecturerChartData, LecturerRecord } from '../lib/lecturer-types';

const enc = encodeURIComponent;
const ZERO = '00000000-0000-0000-0000-000000000000';
type Raw = Record<string, any>;

const newestFirst = <T extends Raw>(list: T[], ...keys: string[]) =>
  list.slice().sort((a, b) => {
    const ts = (x: T) => new Date(keys.map((k) => x[k]).find(Boolean) || 0).getTime();
    return ts(b) - ts(a);
  });

export function shapeLecturer(raw: Raw): LecturerRecord {
  return {
    id: String(raw.id ?? ''),
    code: String(raw.code ?? ''),
    nidn: raw.nidn ?? null,
    nuptk: raw.nuptk ?? null,
    name: raw.name ?? null,
    individual_id: String(raw.individual_id ?? ''),
    front_title: raw.front_title ?? null,
    last_title: raw.last_title ?? null,
    unit_name: raw.unit_name ?? null,
    rank_name: raw.rank_name ?? raw.rank?.name ?? null,
    group_name: raw.group_name ?? raw.group?.name ?? null,
    status_name: raw.status_name ?? raw.status?.name ?? null,
    contract_name: raw.contract_name ?? raw.contract?.name ?? null,
    start_date: raw.start_date ?? null,
    end_date: raw.end_date ?? null,
    homebases: newestFirst(asList<Raw>(raw.homebases), 'updated_at', 'created_at') as any,
    academic_ranks: newestFirst(asList<Raw>(raw.academic_ranks), 'start_date', 'decree_date', 'created_at') as any,
    academic_groups: newestFirst(asList<Raw>(raw.academic_groups), 'start_date', 'decree_date', 'created_at') as any,
    assigned_teaches: asList<AssignedTeach>(raw.assigned_teaches),
  };
}

/** Pre-aggregated lecturer teaching charts from the dedicated `charts/lecturer/{id}` endpoint. */
export async function loadLecturerCharts(lecturerId: string): Promise<LecturerChartData | null> {
  try {
    const raw = await apiFetch<Raw>(`charts/lecturer/${enc(lecturerId)}`);
    const body = (raw?.data ?? raw) as Raw | null;
    if (!body || typeof body !== 'object' || !body.totals || !Array.isArray(body.yearlyTrend)) return null;
    return body as LecturerChartData;
  } catch {
    return null;
  }
}

export async function loadLecturerRecord(lecturerId: string): Promise<LecturerRecord> {
  const [raw, chart] = await Promise.all([
    apiFetch<Raw>(`academic/lecturer/master/lecturers/${enc(lecturerId)}`),
    loadLecturerCharts(lecturerId),
  ]);
  const rec = shapeLecturer((raw.data ?? raw) as Raw);
  if (rec.assigned_teaches.length === 0) {
    // Older API builds omit the relation: fall back to the dedicated endpoint.
    rec.assigned_teaches = await loadAssignedTeaches(rec.id);
  }
  rec.assigned_teaches = rec.assigned_teaches.filter((t) => !t.lecturer_id || t.lecturer_id === rec.id);
  rec.chart = chart;
  return rec;
}

export async function loadAssignedTeaches(lecturerId: string): Promise<AssignedTeach[]> {
  return asList<AssignedTeach>(
    await apiFetch<unknown>(`academic/campaign/transaction/teaches/lecturer/${enc(lecturerId)}`).catch(() => []),
  ).filter((t) => t.lecturer_id === lecturerId);
}

/** The individual's person body plus their lecturer record (null when they have none). */
export async function loadLecturerProfile(individualId: string, preferredLecturerId?: string | null) {
  const raw = await apiFetch<Raw>(`person/master/individual/${enc(individualId)}`);
  const base = shapeIndividual(raw);
  const body = (raw.data ?? raw) as Raw;
  const lecturerId =
    (body.lecturer?.id as string | undefined) ||
    (preferredLecturerId && preferredLecturerId !== ZERO ? preferredLecturerId : undefined);
  const lecturer = lecturerId ? await loadLecturerRecord(lecturerId).catch(() => null) : null;
  return { ...base, lecturer };
}

/**
 * Who may open a lecturer's record by id: the lecturer themselves, the study program the lecturer
 * is homebased in, and administrators / rectorate. Anyone else gets "not found" (the lecturer
 * endpoints themselves are not data-scoped for these roles).
 */
export async function assertCanSeeLecturer(auth: AuthState, lecturerId: string): Promise<void> {
  const notFound = () => markSafeError(new Error('Lecturer not found'));
  if (auth.activeRole === 'administrator' || auth.activeRole === 'rectorat') return;
  if (auth.activeRole === 'course_department') {
    if (!(await isUnitLecturer(await resolveMyUnit(auth), lecturerId))) throw notFound();
    return;
  }
  if (auth.activeRole === 'lecturer') {
    const mine = auth.activeRoleItem?.roleable_id;
    if (mine && mine === lecturerId) return;
    const ind = resolveIndividualId('', auth.user?.individual_id);
    const own = ind ? (await loadLecturerProfile(ind, mine).catch(() => null))?.lecturer?.id : null;
    if (own && own === lecturerId) return;
  }
  throw notFound();
}
