// Study-program (unit) reads for the course-department role (Kepala / Staff Program Studi).
import { markSafeError } from '@solidjs/web';

import { apiFetch, apiPaginated } from './api';
import type { AuthState } from './auth';
import { asList } from '../lib/student-select';
import {
  pickStratifiedSample,
  summarizeCourses,
  summarizeHomebases,
  summarizeIndividualDemographics,
  summarizeOperations,
  summarizeStudentActivities,
  summarizeUnitStudents,
  type UnitDeepAnalytics,
} from '../lib/unit-analytics';
import { resolveUnitId } from '../lib/unit-select';
import { isUuid } from '../lib/validation';

type Raw = Record<string, any>;
const enc = encodeURIComponent;

async function inBatches<T, R>(items: T[], size: number, fn: (item: T) => Promise<R>): Promise<R[]> {
  const out: R[] = [];
  for (let i = 0; i < items.length; i += size) {
    out.push(...(await Promise.all(items.slice(i, i + size).map(fn))));
  }
  return out;
}

/**
 * The unit this signed-in user works in. A real UUID in the URL is taken as is (the API's data
 * scope decides what they may see); a placeholder is resolved from the active role, then from the
 * staff record behind the role, then from the person's employee/staff records.
 */
export async function resolveMyUnit(auth: AuthState, raw = ''): Promise<string> {
  const direct = resolveUnitId(raw, auth.activeRoleItem);
  if (direct) return direct;

  const staffId = auth.activeRoleItem?.roleable_id;
  if (staffId && isUuid(staffId)) {
    const staff = await apiFetch<Raw>(`institution/master/staffes/${enc(staffId)}`).catch(() => null);
    const unit = ((staff?.data ?? staff) as Raw | null)?.unit_id;
    if (typeof unit === 'string' && isUuid(unit)) return unit;
  }

  const ind = auth.user?.individual_id;
  if (ind && isUuid(ind)) {
    const person = await apiFetch<Raw>(`person/master/individual/${enc(ind)}`).catch(() => null);
    const body = ((person?.data ?? person) as Raw | null) ?? {};
    for (const emp of asList<Raw>(body.employees)) {
      for (const st of asList<Raw>(emp.staffes)) {
        if (typeof st.unit_id === 'string' && isUuid(st.unit_id)) return st.unit_id;
      }
    }
  }
  throw markSafeError(new Error('Unit not found'));
}

// Coalesced short-lived cache for the unified `charts/unit/{id}` endpoint so base dashboard
// and deep analytics loaded concurrently on the unit dashboard share a single API request.
const UNIT_CHART_TTL_MS = 5 * 60_000;
const unitChartCache = new Map<string, { at: number; data: { dashboard: Raw; deep: UnitDeepAnalytics } }>();
const unitChartInflight = new Map<string, Promise<{ dashboard: Raw; deep: UnitDeepAnalytics } | null>>();

async function loadUnitChartBundle(unitId: string, scope: string): Promise<{ dashboard: Raw; deep: UnitDeepAnalytics } | null> {
  const key = `${scope}:${unitId}`;
  const hit = unitChartCache.get(key);
  if (hit && Date.now() - hit.at < UNIT_CHART_TTL_MS) return hit.data;

  const existing = unitChartInflight.get(key);
  if (existing) return existing;

  const pending = (async () => {
    try {
      const raw = await apiFetch<Raw>(`charts/unit/${enc(unitId)}`);
      const body = (raw?.data ?? raw) as Raw | null;
      if (!body || typeof body !== 'object' || !body.dashboard?.id || !body.deep) return null;
      const bundle = { dashboard: body.dashboard as Raw, deep: body.deep as UnitDeepAnalytics };
      unitChartCache.set(key, { at: Date.now(), data: bundle });
      if (unitChartCache.size > 200) unitChartCache.delete(unitChartCache.keys().next().value as string);
      return bundle;
    } catch {
      return null;
    }
  })().finally(() => {
    unitChartInflight.delete(key);
  });

  unitChartInflight.set(key, pending);
  return pending;
}

/** The unit dashboard body (identity, totals and the ready-made chart options). */
export async function loadUnitDashboard(unitId: string, scope = ''): Promise<Raw> {
  const chart = await loadUnitChartBundle(unitId, scope);
  if (chart?.dashboard) return chart.dashboard;

  const raw = await apiFetch<Raw>(`institution/master/units/${enc(unitId)}/dashboard`);
  const body = (raw.data ?? raw) as Raw;
  if (!body || !body.id) throw markSafeError(new Error('Unit not found'));
  return body;
}

// Short-lived per-role cache for the deep unit analytics (individual demographics + academic
// distributions). Keyed by caller scope + unitId so permissions are never shared across roles.
const DEEP_TTL_MS = 5 * 60_000;
const deepCache = new Map<string, { at: number; data: UnitDeepAnalytics }>();

/** Forget cached deep unit analytics (tests). */
export function resetUnitDeepAnalyticsCache() {
  deepCache.clear();
  unitChartCache.clear();
  unitChartInflight.clear();
}

const emptyPage = () => ({ data: [] as Raw[], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 0 } });

/**
 * In-depth unit analytics beyond the base dashboard endpoint: prefers the unified SQL-backed
 * `charts/unit/{id}` endpoint (full census, single HTTP round trip) and falls back to multi-call
 * aggregation for older API servers.
 */
export async function loadUnitDeepAnalytics(unitId: string, scope: string): Promise<UnitDeepAnalytics> {
  const key = `${scope}:${unitId}`;
  const hit = deepCache.get(key);
  if (hit && Date.now() - hit.at < DEEP_TTL_MS) return hit.data;

  const chart = await loadUnitChartBundle(unitId, scope);
  if (chart?.deep) {
    deepCache.set(key, { at: Date.now(), data: chart.deep });
    if (deepCache.size > 200) deepCache.delete(deepCache.keys().next().value as string);
    return chart.deep;
  }

  const [studentsP1, activitiesP1, coursesRes, campaignsRes, teachesRes, homebasesRes] = await Promise.all([
    apiPaginated<Raw>('academic/student/master/students', { page: 1, per_page: 200, unit_id: unitId }).catch(emptyPage),
    apiPaginated<Raw>('academic/student/campaign/student-activities', { page: 1, per_page: 200, unit_id: unitId }).catch(emptyPage),
    apiPaginated<Raw>('academic/course/master/courses', { page: 1, per_page: 500, unit_id: unitId }).catch(emptyPage),
    apiPaginated<Raw>('academic/campaign/transaction/activities', { page: 1, per_page: 100, unit_id: unitId }).catch(emptyPage),
    apiPaginated<Raw>('academic/campaign/transaction/teaches', { page: 1, per_page: 200, unit_id: unitId }).catch(emptyPage),
    apiPaginated<Raw>('academic/lecturer/transaction/homebases', { page: 1, per_page: 200, unit_id: unitId }).catch(emptyPage),
  ]);

  // Fetch additional student & activity pages in parallel (bounded for responsiveness).
  const extraStudentPages = Math.min(studentsP1.pagination.total_page, 5);
  const extraActivityPages = Math.min(activitiesP1.pagination.total_page, 3);
  const [moreStudents, moreActivities] = await Promise.all([
    extraStudentPages > 1
      ? Promise.all(
          Array.from({ length: extraStudentPages - 1 }, (_, i) =>
            apiPaginated<Raw>('academic/student/master/students', { page: i + 2, per_page: 200, unit_id: unitId })
              .then((r) => r.data)
              .catch(() => [] as Raw[]),
          ),
        )
      : Promise.resolve([] as Raw[][]),
    extraActivityPages > 1
      ? Promise.all(
          Array.from({ length: extraActivityPages - 1 }, (_, i) =>
            apiPaginated<Raw>('academic/student/campaign/student-activities', { page: i + 2, per_page: 200, unit_id: unitId })
              .then((r) => r.data)
              .catch(() => [] as Raw[]),
          ),
        )
      : Promise.resolve([] as Raw[][]),
  ]);

  const students = [...studentsP1.data, ...moreStudents.flat()].filter((s) => !s.unit_id || s.unit_id === unitId);
  const activities = [...activitiesP1.data, ...moreActivities.flat()].filter((a) => !a.unit_id || a.unit_id === unitId);
  const courses = coursesRes.data.filter((c) => !c.unit_id || c.unit_id === unitId);
  const campaigns = campaignsRes.data.filter((a) => !a.unit_id || a.unit_id === unitId);
  const teaches = teachesRes.data.filter((t) => !teachUnit(t) || teachUnit(t) === unitId);
  const homebases = homebasesRes.data.filter((h) => !h.unit_id || h.unit_id === unitId);

  // Deduplicate student individuals for demographic enrichment.
  const uniquePeople: { individualId: string; cohort: string }[] = [];
  const seenPeople = new Set<string>();
  for (const s of students) {
    const id = String(s.individual_id ?? '');
    if (!id || !isUuid(id) || seenPeople.has(id)) continue;
    seenPeople.add(id);
    uniquePeople.push({
      individualId: id,
      cohort: String(s.academic_year_name ?? s.academic_year?.name ?? ''),
    });
  }

  // Full census up to 160 unique students; otherwise a deterministic stratified sample across cohorts.
  const targetPeople =
    uniquePeople.length <= 160 ? uniquePeople : pickStratifiedSample(uniquePeople, 120, (p) => p.cohort);

  const fetchedIndividuals = await inBatches(targetPeople, 12, async (item) => {
    const raw = await apiFetch<Raw>(`person/master/individual/${enc(item.individualId)}`).catch(() => null);
    const detail = (raw?.data ?? raw) as Raw | null;
    return detail && typeof detail === 'object' ? { detail, cohort: item.cohort } : null;
  });
  const individualRecords = fetchedIndividuals.filter((r): r is { detail: Raw; cohort: string } => r !== null);

  const studentSummary = summarizeUnitStudents(students, studentsP1.pagination.total_data);
  const demographicSummary = summarizeIndividualDemographics(individualRecords, studentSummary.totalStudents);
  const activitySummary = summarizeStudentActivities(activities);
  const courseSummary = summarizeCourses(courses);
  const operationsSummary = summarizeOperations(campaigns, teaches);
  const lecturerSummary = summarizeHomebases(homebases);

  const data: UnitDeepAnalytics = {
    ...studentSummary,
    ...demographicSummary,
    ...activitySummary,
    courses: courseSummary,
    operations: operationsSummary,
    lecturers: lecturerSummary,
  };

  deepCache.set(key, { at: Date.now(), data });
  if (deepCache.size > 200) deepCache.delete(deepCache.keys().next().value as string);
  return data;
}

export interface StudentFilter {
  page: number;
  search: string;
  yearId: string;
  statusId: string;
  sort: string;
}

export const SORTS: Record<string, [string, string]> = {
  'code-asc': ['code', 'asc'],
  'code-desc': ['code', 'desc'],
  'name-asc': ['name', 'asc'],
  'name-desc': ['name', 'desc'],
};

/** One page of the unit's students, with the search / year / status filters applied by the API. */
export async function loadUnitStudents(unitId: string, f: StudentFilter, pageSize = 20) {
  const [sort_by, sort_dir] = SORTS[f.sort] ?? SORTS['code-asc'];
  return apiPaginated<Raw>('academic/student/master/students', {
    page: f.page,
    per_page: pageSize,
    search: f.search,
    unit_id: unitId,
    academic_year_id: isUuid(f.yearId) ? f.yearId : undefined,
    status_id: isUuid(f.statusId) ? f.statusId : undefined,
    sort_by,
    sort_dir,
  }, { searchParam: 'search' });
}

export async function loadStudentFilters(unitId: string) {
  const [years, statuses] = await Promise.all([
    apiFetch<unknown>('academic/student/master/students/academic-years', { query: { unit_id: unitId } }).catch(() => []),
    apiFetch<unknown>('academic/student/reference/statuses', { query: { page: 1, page_size: 100 } }).catch(() => []),
  ]);
  const pick = (r: Raw) => ({ id: String(r.id), name: String(r.name ?? r.code ?? '') });
  return { years: asList<Raw>(years).map(pick), statuses: asList<Raw>(statuses).map(pick) };
}

export interface ActivityFilter {
  page: number;
  search: string;
  yearId: string;
  sort: string;
}

const ACT_SORTS: Record<string, [string, string]> = {
  'student_name-asc': ['student_name', 'asc'],
  'student_name-desc': ['student_name', 'desc'],
  'student_code-asc': ['student_code', 'asc'],
  'student_code-desc': ['student_code', 'desc'],
};

/** One page of semester activities of the unit's students. Rows of other units never get through. */
export async function loadUnitActivities(unitId: string, f: ActivityFilter, pageSize = 20) {
  const [sort_by, sort_dir] = ACT_SORTS[f.sort] ?? ACT_SORTS['student_code-asc'];
  const res = await apiPaginated<Raw>('academic/student/campaign/student-activities', {
    page: f.page,
    per_page: pageSize,
    search: f.search,
    unit_id: unitId,
    academic_year_id: isUuid(f.yearId) ? f.yearId : undefined,
    sort_by,
    sort_dir,
  }, { searchParam: 'search' });
  return { ...res, data: res.data.filter((a) => !a.unit_id || a.unit_id === unitId) };
}

// The academic years change a few times a year: keep them for a while instead of asking the API on
// every page of every list. Only a successful answer is kept (a failure must be retried).
const YEARS_TTL_MS = 10 * 60_000;
let yearsCache: { at: number; data: { id: string; name: string }[] } | null = null;

export async function loadAcademicYearOptions() {
  if (yearsCache && Date.now() - yearsCache.at < YEARS_TTL_MS) return yearsCache.data;
  let res: unknown;
  try {
    res = await apiFetch<unknown>('academic/general/reference/academic-years/options', { method: 'POST', body: {} });
  } catch {
    return [];
  }
  const data = asList<Raw>(res).map((r) => ({ id: String(r.id), name: String(r.name ?? r.code ?? '') }));
  yearsCache = { at: Date.now(), data };
  return data;
}

/** Forget the cached years (tests). */
export function resetAcademicYearsCache() {
  yearsCache = null;
}

/**
 * Lecturers whose homebase is the unit. The lecturer list endpoint cannot filter by unit, so this
 * reads the homebase records (which can) and turns each into a lecturer row, one per lecturer.
 */
export async function loadUnitLecturers(unitId: string, page: number, search: string, pageSize = 20) {
  const res = await apiPaginated<Raw>('academic/lecturer/transaction/homebases', { page, per_page: pageSize, search, unit_id: unitId }, { searchParam: 'search' });
  const seen = new Set<string>();
  const data: Raw[] = [];
  for (const h of res.data) {
    if (h.unit_id && h.unit_id !== unitId) continue;
    const id = String(h.lecturer_id ?? h.lecturer?.id ?? '');
    if (!id || seen.has(id)) continue;
    seen.add(id);
    const l = (h.lecturer ?? {}) as Raw;
    data.push({
      id,
      name: l.name ?? h.lecturer_name ?? l.individual?.name ?? null,
      code: l.code ?? null,
      nidn: l.nidn ?? null,
      front_title: l.front_title ?? null,
      last_title: l.last_title ?? null,
      group_name: l.group?.name ?? l.group_name ?? null,
      status_name: h.status_name ?? h.status?.name ?? l.status?.name ?? null,
      contract_name: h.contract_name ?? h.contract?.name ?? l.contract?.name ?? null,
    });
  }
  return { ...res, data };
}

/** The unit's lecturers as select options (de-duplicated, up to 200). */
export async function loadUnitLecturerOptions(unitId: string) {
  const res = await apiPaginated<Raw>('academic/lecturer/transaction/homebases', { page: 1, per_page: 200, unit_id: unitId });
  const seen = new Map<string, string>();
  for (const h of res.data) {
    const id = String(h.lecturer_id ?? '');
    if (!id || seen.has(id) || (h.unit_id && h.unit_id !== unitId)) continue;
    const l = (h.lecturer ?? {}) as Raw;
    seen.set(id, [l.code, l.name ?? h.lecturer_name].filter(Boolean).join(' · ') || id);
  }
  return [...seen].map(([id, name]) => ({ id, name }));
}

/** Is this lecturer homebased in the unit (so the study program may see their record)? */
export async function isUnitLecturer(unitId: string, lecturerId: string): Promise<boolean> {
  if (!isUuid(lecturerId)) return false;
  const res = await apiPaginated<Raw>('academic/lecturer/transaction/homebases', { page: 1, per_page: 5, unit_id: unitId, lecturer_id: lecturerId });
  return res.data.some((h) => h.lecturer_id === lecturerId && (!h.unit_id || h.unit_id === unitId));
}

/** A student of this unit (by student id) and its owner's individual id, for the profile page. */
export async function loadUnitStudent(unitId: string, studentId: string): Promise<{ id: string; individual_id: string }> {
  if (!isUuid(studentId)) throw markSafeError(new Error('Student not found'));
  const raw = await apiFetch<Raw>(`academic/student/master/students/${enc(studentId)}`);
  const s = (raw.data ?? raw) as Raw;
  if (!s?.id || (s.unit_id && s.unit_id !== unitId) || !isUuid(String(s.individual_id ?? ''))) {
    throw markSafeError(new Error('Student not found'));
  }
  return { id: String(s.id), individual_id: String(s.individual_id) };
}

// ---- Teaching classes and staff (read-only) -------------------------------------------------

export interface TeachFilter {
  page: number;
  search: string;
  activityId: string;
  lock: string;
}

/** Whose class is this: the unit of its class code, activity or course (matches API DataScope). */
export const teachUnit = (t: Raw): string | undefined => t.class_code?.unit_id || t.activity?.unit_id || t.course?.unit_id || t.unit_id;

/** One page of the unit's teaching classes; course / class names are looked up when the list omits them. */
export async function loadUnitTeaches(unitId: string, f: TeachFilter, pageSize = 20) {
  const hasActivity = isUuid(f.activityId);
  const res = await apiPaginated<Raw>('academic/campaign/transaction/teaches', {
    page: f.page,
    per_page: pageSize,
    search: f.search,
    unit_id: unitId,
    activity_id: hasActivity ? f.activityId : undefined,
  });
  let rows = res.data.filter((t) => !teachUnit(t) || teachUnit(t) === unitId);
  let pagination = res.pagination;

  // Fallback when an older API process ignores `unit_id` on `teaches` (e.g. institution-wide scope):
  // fetch the unit's classes through its activities (which the API always filters by).
  if (!hasActivity && rows.length < res.data.length) {
    const acts = await loadUnitActivityOptions(unitId);
    const all: Raw[] = [];
    for (let i = 0; i < acts.length; i += 5) {
      const batch = await Promise.all(
        acts.slice(i, i + 5).map((a) =>
          apiPaginated<Raw>('academic/campaign/transaction/teaches', {
            page: 1,
            per_page: 200,
            search: f.search,
            activity_id: a.id,
          }).then((r) => r.data).catch(() => [] as Raw[]),
        ),
      );
      for (const list of batch) all.push(...list);
    }
    let filtered = all.filter((t) => !teachUnit(t) || teachUnit(t) === unitId);
    if (f.lock === 'locked') filtered = filtered.filter((t) => t.is_lock);
    if (f.lock === 'unlocked') filtered = filtered.filter((t) => !t.is_lock);
    filtered.sort((a, b) => String(a.name ?? '').localeCompare(String(b.name ?? '')));
    const total = filtered.length;
    const totalPage = Math.max(1, Math.ceil(total / pageSize));
    const safePage = Math.min(Math.max(1, f.page), totalPage);
    const start = (safePage - 1) * pageSize;
    rows = filtered.slice(start, start + pageSize);
    pagination = { page: safePage, per_page: pageSize, total_page: totalPage, total_data: total };
  } else {
    if (f.lock === 'locked') rows = rows.filter((t) => t.is_lock);
    if (f.lock === 'unlocked') rows = rows.filter((t) => !t.is_lock);
  }

  if (rows.some((t) => !t.course || !t.class_code)) {
    const [courses, codes] = await Promise.all([
      apiFetch<unknown>('academic/course/master/courses', { query: { page: 1, page_size: 500, unit_id: unitId } }).catch(() => []),
      apiFetch<unknown>('academic/campaign/transaction/class-codes', { query: { page: 1, page_size: 500, unit_id: unitId } }).catch(() => []),
    ]);
    const cm = new Map(asList<Raw>(courses).map((c) => [c.id, c]));
    const km = new Map(asList<Raw>(codes).map((c) => [c.id, c]));
    rows = rows.map((t) => ({ ...t, course: t.course ?? cm.get(t.course_id), class_code: t.class_code ?? km.get(t.class_code_id) }));
  }
  return { data: rows, pagination };
}

// A unit's activities (semesters) change a few times a year: remember them per unit for a while
// instead of asking on every page of the classes list. Only a successful answer is kept.
const ACTIVITIES_TTL_MS = 5 * 60_000;
const activityCache = new Map<string, { at: number; data: { id: string; name: string }[] }>();

export async function loadUnitActivityOptions(unitId: string) {
  const hit = activityCache.get(unitId);
  if (hit && Date.now() - hit.at < ACTIVITIES_TTL_MS) return hit.data;
  let res: unknown;
  try {
    res = await apiFetch<unknown>('academic/campaign/transaction/activities', { query: { page: 1, page_size: 100, unit_id: unitId } });
  } catch {
    return [];
  }
  const data = asList<Raw>(res).map((a) => ({ id: String(a.id), name: String(a.name ?? a.academic_year?.name ?? a.id) }));
  activityCache.set(unitId, { at: Date.now(), data });
  if (activityCache.size > 200) activityCache.delete(activityCache.keys().next().value as string);
  return data;
}

/** Forget the cached activity options (tests). */
export function resetActivityOptionsCache() {
  activityCache.clear();
}

/** A teaching class of my unit with its lecturers, students and evaluation components. */
export async function loadUnitTeach(unitId: string, teachId: string): Promise<Raw> {
  if (!isUuid(teachId)) throw markSafeError(new Error('Not found'));
  const raw = await apiFetch<Raw>(`academic/campaign/transaction/teaches/${enc(teachId)}`).catch(() => null);
  const t = (raw?.data ?? raw) as Raw | null;
  if (!t?.id || teachUnit(t) !== unitId) throw markSafeError(new Error('Not found'));
  return t;
}

/** The unit's staff (name, position, decree, period). */
export async function loadUnitStaff(unitId: string, page: number, search: string, pageSize = 20) {
  const res = await apiPaginated<Raw>('institution/master/staffes', { page, per_page: pageSize, search, unit_id: unitId });
  return { ...res, data: res.data.filter((s) => !s.unit_id || s.unit_id === unitId) };
}
