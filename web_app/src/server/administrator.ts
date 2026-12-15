// Administrator-only reads. The API gives this role DataScope::All and bypasses RBAC, so this layer
// only has to make sure the caller really is an administrator before anything is fetched.
import { markSafeError } from '@solidjs/web';

import { apiFetch, apiPaginated } from './api';
import type { AuthState } from './auth';
import { loadInstitutionAnalytics, loadInstitutionSummary } from './institution';
import {
  groupUnitsByType,
  normaliseFeederParity,
  normaliseKnowledgeSummary,
  type FeederParityRow,
  type KnowledgeSummary,
  type UnitBreakdown,
} from '../lib/admin-analytics';
import { normaliseStatistics, type PersonStatistics } from '../lib/person-statistics';
import { isUuid } from '../lib/validation';

type Raw = Record<string, any>;
const ZERO = '00000000-0000-0000-0000-000000000000';

interface AdministratorChartBundle {
  counts: AdministratorCounts;
  system: AdministratorSystemAnalytics;
  personStatistics: Raw;
}

// Coalesced short-lived cache so counts, system analytics, and person statistics
// loaded concurrently on the administrator dashboard share ONE `charts/administrator` call.
const ADMIN_CHART_TTL_MS = 2 * 60_000;
let adminChartCache: { at: number; data: AdministratorChartBundle } | null = null;
let adminChartInflight: Promise<AdministratorChartBundle | null> | null = null;

/** Forget cached administrator chart bundle (tests). */
export function resetAdministratorChartCache() {
  adminChartCache = null;
  adminChartInflight = null;
}

async function fetchAdministratorChartBundle(): Promise<AdministratorChartBundle | null> {
  if (adminChartCache && Date.now() - adminChartCache.at < ADMIN_CHART_TTL_MS) {
    return adminChartCache.data;
  }
  if (adminChartInflight) return adminChartInflight;

  const pending = (async () => {
    try {
      const raw = await apiFetch<Raw>('charts/administrator');
      const body = (raw?.data ?? raw) as Raw | null;
      if (!body || typeof body !== 'object' || !body.counts || !body.system) return null;
      const bundle: AdministratorChartBundle = {
        counts: body.counts as AdministratorCounts,
        system: body.system as AdministratorSystemAnalytics,
        personStatistics: (body.personStatistics ?? {}) as Raw,
      };
      adminChartCache = { at: Date.now(), data: bundle };
      return bundle;
    } catch {
      return null;
    }
  })().finally(() => {
    adminChartInflight = null;
  });

  adminChartInflight = pending;
  return pending;
}

/** Throws `Forbidden` unless the active role is administrator. */
export function requireAdministrator(auth: AuthState): void {
  if (auth.activeRole !== 'administrator') throw markSafeError(new Error('Forbidden'));
}

/**
 * The institution an administrator is browsing: any real UUID is allowed; a placeholder in the URL
 * means "mine" (role, then the configured default).
 */
export function resolveAnyInstitution(auth: AuthState, raw = ''): string {
  requireAdministrator(auth);
  const v = raw.trim();
  const placeholder = !v || v === '[id]' || v === ':id' || v === ZERO;
  const id = placeholder ? auth.activeRoleItem?.institution_id || auth.defaultInstitutionId || '' : v;
  if (!isUuid(id) || id === ZERO) throw markSafeError(new Error('Institution not found'));
  return id;
}

export interface AdministratorCounts {
  users: number;
  roles: number;
  permissions: number;
  individuals: number;
  institutions: number;
  units: number;
  employees: number;
  staff: number;
  students: number;
  lecturers: number;
  candidates: number;
  courses: number;
  curriculums: number;
  teaches: number;
  studentActivities: number;
  detailActivities: number;
  submissions: number;
  surveyConducts: number;
  archives: number;
  buildings: number;
  rooms: number;
}

const COUNT_SOURCES: [keyof AdministratorCounts, string][] = [
  ['users', 'user'],
  ['roles', 'role'],
  ['permissions', 'permission'],
  ['individuals', 'person/master/individual'],
  ['institutions', 'institution/master/institutions'],
  ['units', 'institution/master/units'],
  ['employees', 'institution/master/employees'],
  ['staff', 'institution/master/staffes'],
  ['students', 'academic/student/master/students'],
  ['lecturers', 'academic/lecturer/master/lecturers'],
  ['candidates', 'academic/candidate/master/candidates'],
  ['courses', 'academic/course/master/courses'],
  ['curriculums', 'academic/course/master/curriculums'],
  ['teaches', 'academic/campaign/transaction/teaches'],
  ['studentActivities', 'academic/student/campaign/student-activities'],
  ['detailActivities', 'academic/student/campaign/detail-activities'],
  ['submissions', 'academic/student/final-assignment/transaction/submissions'],
  ['surveyConducts', 'academic/survey/transaction/conducts'],
  ['archives', 'document/transaction/archives'],
  ['buildings', 'building/master/buildings'],
  ['rooms', 'building/master/rooms'],
];

/** Totals for the dashboard cards & volume charts: prefers the optimized `charts/administrator` endpoint. */
export async function loadAdministratorCounts(): Promise<AdministratorCounts> {
  const bundle = await fetchAdministratorChartBundle();
  if (bundle?.counts) return bundle.counts;

  const results = await Promise.allSettled(COUNT_SOURCES.map(([, path]) => apiPaginated(path, { page: 1, per_page: 1 })));
  const counts: AdministratorCounts = {
    users: 0,
    roles: 0,
    permissions: 0,
    individuals: 0,
    institutions: 0,
    units: 0,
    employees: 0,
    staff: 0,
    students: 0,
    lecturers: 0,
    candidates: 0,
    courses: 0,
    curriculums: 0,
    teaches: 0,
    studentActivities: 0,
    detailActivities: 0,
    submissions: 0,
    surveyConducts: 0,
    archives: 0,
    buildings: 0,
    rooms: 0,
  };
  results.forEach((r, i) => {
    if (r.status === 'fulfilled') counts[COUNT_SOURCES[i][0]] = r.value.pagination.total_data;
  });
  return counts;
}

/** Person demographics for the dashboard charts: prefers the optimized `charts/administrator` endpoint. */
export async function loadPersonStatistics(auth: AuthState): Promise<PersonStatistics> {
  requireAdministrator(auth);
  const bundle = await fetchAdministratorChartBundle();
  if (bundle?.personStatistics && typeof bundle.personStatistics.total === 'number') {
    return normaliseStatistics(bundle.personStatistics);
  }
  return normaliseStatistics(await apiFetch<Raw>('person/master/individual/statistics'));
}

export interface InstitutionOption {
  id: string;
  name: string;
  code: string;
  active: boolean;
}

export interface AdministratorSystemAnalytics {
  institutions: InstitutionOption[];
  units: UnitBreakdown;
  totalUnits: number;
  feederParity: FeederParityRow[];
  knowledge: KnowledgeSummary;
}

/** System-wide breakdowns: prefers the optimized `charts/administrator` endpoint. */
export async function loadAdministratorSystemAnalytics(auth: AuthState): Promise<AdministratorSystemAnalytics> {
  requireAdministrator(auth);
  const bundle = await fetchAdministratorChartBundle();
  if (bundle?.system) return bundle.system;

  const [unitsRes, institutionsRes, feederRes, knowledgeRes] = await Promise.allSettled([
    apiPaginated<Raw>('institution/master/units', { page: 1, per_page: 200, with_relations: 'true' }),
    apiPaginated<Raw>('institution/master/institutions', { page: 1, per_page: 100 }),
    apiPaginated<Raw>('feeder/akumulasi/jumlah-data', { page: 1, per_page: 100 }),
    apiFetch<Raw>('document/transaction/archives/knowledge/status'),
  ]);

  const unitRows = unitsRes.status === 'fulfilled' ? unitsRes.value.data : [];
  const totalUnits = unitsRes.status === 'fulfilled' ? unitsRes.value.pagination.total_data : unitRows.length;
  const instRows = institutionsRes.status === 'fulfilled' ? institutionsRes.value.data : [];
  const institutions: InstitutionOption[] = instRows
    .filter((i) => i && typeof i.id === 'string' && isUuid(i.id))
    .map((i) => ({
      id: String(i.id),
      name: String(i.name ?? i.code ?? i.id),
      code: String(i.code ?? ''),
      active: i.is_active !== false,
    }))
    .sort((a, b) => a.name.localeCompare(b.name));

  return {
    institutions,
    units: groupUnitsByType(unitRows),
    totalUnits,
    feederParity: normaliseFeederParity(feederRes.status === 'fulfilled' ? feederRes.value.data : []),
    knowledge: normaliseKnowledgeSummary(knowledgeRes.status === 'fulfilled' ? knowledgeRes.value : null),
  };
}

export type AdministratorInstitutionAnalytics = {
  institutionId: string;
  analytics: Awaited<ReturnType<typeof loadInstitutionAnalytics>>;
  statuses: { name: string; value: number }[];
} | null;

/**
 * Executive academic analytics rolled up across study programs for one institution.
 * Returns null gracefully if no institution is configured or resolvable.
 */
export async function loadAdministratorInstitutionAnalytics(
  auth: AuthState,
  rawInstitutionId = '',
): Promise<AdministratorInstitutionAnalytics> {
  requireAdministrator(auth);
  let institutionId = '';
  try {
    institutionId = resolveAnyInstitution(auth, rawInstitutionId);
  } catch {
    const first = await apiPaginated<Raw>('institution/master/institutions', { page: 1, per_page: 1 })
      .then((r) => r.data[0]?.id)
      .catch(() => '');
    if (typeof first !== 'string' || !isUuid(first)) return null;
    institutionId = first;
  }

  const scope = `${auth.activeRole}:${auth.activeRoleId ?? ''}`;
  const [analytics, summary] = await Promise.all([
    loadInstitutionAnalytics(institutionId, scope),
    loadInstitutionSummary(institutionId, scope).catch(() => ({ studentsByStatus: [] })),
  ]);
  return {
    institutionId,
    analytics,
    statuses: summary.studentsByStatus,
  };
}
