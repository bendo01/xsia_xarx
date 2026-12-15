// Institution-level reads for the rectorat role. The API's data scope (DataScope) decides what the
// caller may see; this layer only pins every request to the caller's own institution.
import { markSafeError } from '@solidjs/web';

import { apiFetch, apiPaginated } from './api';
import type { AuthState } from './auth';
import { loadScheduleNames } from './crud';
import { isUuid } from '../lib/validation';
import { SORTS, loadUnitDashboard, teachUnit, type StudentFilter } from './unit';
import { withData, meanLine, sumLines, sumSlices, totalsPerCategory, trimTrailingEmpty } from '../lib/analytics';
import { statusTone } from '../lib/status-tone';
import {
  pickStratifiedSample,
  summarizeIndividualDemographics,
  summarizeUnitStudents,
  type IndividualDemographicsSummary,
} from '../lib/unit-analytics';
import { lineFromOption, rowsFromDataset, slicesFromOption, type LineData } from '../lib/unit-dashboard';

type Raw = Record<string, any>;

const ZERO = '00000000-0000-0000-0000-000000000000';
const STUDY_PROGRAM_TYPE_CODE = 5;

/** Unit types that are study programs (excludes faculties like "FAKULTAS-UNIT PENGELOLA PROGRAM STUDI"). */
export const isStudyProgram = (typeName: unknown) => {
  const s = String(typeName ?? '').trim();
  if (!s || /\bfakultas\b|\bpengelola\b/i.test(s)) return false;
  return /^(program studi|prodi|study program)\b/i.test(s);
};

/** True when a unit's `unit_type` represents a study program (code 5 or matching name). */
export function isStudyProgramType(unitType: { code?: unknown; name?: unknown } | null | undefined): boolean {
  if (!unitType) return false;
  if (unitType.code !== undefined && unitType.code !== null && unitType.code !== '') {
    return Number(unitType.code) === STUDY_PROGRAM_TYPE_CODE;
  }
  return isStudyProgram(unitType.name);
}

/**
 * The institution this rectorat user works in. A placeholder in the URL means "mine" (role, then
 * the configured default); a real UUID must equal the role's institution when that is known, so a
 * hand-edited URL can't point the pages at another institution.
 */
export function resolveMyInstitution(auth: AuthState, raw = ''): string {
  if (auth.activeRole !== 'rectorat') throw markSafeError(new Error('Forbidden'));
  const mine = auth.activeRoleItem?.institution_id || auth.defaultInstitutionId || '';
  const v = raw.trim();
  const placeholder = !v || v === '[id]' || v === ':id' || v === ZERO;
  const id = placeholder ? mine : v;
  if (!isUuid(id) || id === ZERO) throw markSafeError(new Error('Institution not found'));
  if (!placeholder && mine && isUuid(mine) && id !== mine) throw markSafeError(new Error('Institution not found'));
  return id;
}

/** The institution's study programs / units (one page, name search done by the API). */
export async function loadInstitutionUnits(institutionId: string, page: number, search: string, pageSize = 20) {
  const res = await apiPaginated<Raw>('institution/master/units', {
    page,
    per_page: pageSize,
    search,
    institution_id: institutionId,
    with_relations: 'true',
  });
  return { ...res, data: res.data.filter((u) => !u.institution_id || u.institution_id === institutionId) };
}

/** One page of the institution's students (all of its units), same filters as the prodi directory. */
export async function loadInstitutionStudents(institutionId: string, f: Pick<StudentFilter, 'page' | 'search' | 'sort'>, pageSize = 20) {
  const [sort_by, sort_dir] = SORTS[f.sort] ?? SORTS['code-asc'];
  return apiPaginated<Raw>('academic/student/master/students', {
    page: f.page,
    per_page: pageSize,
    search: f.search,
    institution_id: institutionId,
    sort_by,
    sort_dir,
  }, { searchParam: 'search' });
}

/** The institution's study-program units (up to 200, A-Z). */
// Every list of the rectorat area validates the chosen unit against this list, and the dashboard
// loaders all read it concurrently: cache for a few minutes and coalesce in-flight requests.
// Only a successful answer is kept.
const UNITS_TTL_MS = 5 * 60_000;
const programCache = new Map<string, { at: number; data: Program[] }>();
const programInflight = new Map<string, Promise<Program[]>>();
let studyProgramTypeCache: { at: number; ids: Set<string> } | null = null;

// Coalesced short-lived cache for the unified `charts/institution/{id}` endpoint so
// summary, analytics and demographics loaded concurrently share a single API request.
const INST_CHART_TTL_MS = 5 * 60_000;
const instChartCache = new Map<string, { at: number; data: Raw }>();
const instChartInflight = new Map<string, Promise<Raw | null>>();

async function loadInstitutionChartBundle(institutionId: string, scope: string): Promise<Raw | null> {
  const key = `${scope}:${institutionId}`;
  const hit = instChartCache.get(key);
  if (hit && Date.now() - hit.at < INST_CHART_TTL_MS) return hit.data;

  const existing = instChartInflight.get(key);
  if (existing) return existing;

  const pending = (async () => {
    try {
      const raw = await apiFetch<Raw>(`charts/institution/${encodeURIComponent(institutionId)}`);
      const body = (raw?.data ?? raw) as Raw | null;
      if (!body || typeof body !== 'object' || !body.totals || !body.summary || !body.demographics) {
        return null;
      }
      instChartCache.set(key, { at: Date.now(), data: body });
      if (instChartCache.size > 100) instChartCache.delete(instChartCache.keys().next().value as string);
      return body;
    } catch {
      return null;
    }
  })().finally(() => {
    instChartInflight.delete(key);
  });

  instChartInflight.set(key, pending);
  return pending;
}

/** IDs of `unit_types` that represent study programs (cached for a few minutes). */
export async function loadStudyProgramUnitTypeIds(): Promise<Set<string>> {
  if (studyProgramTypeCache && Date.now() - studyProgramTypeCache.at < UNITS_TTL_MS) {
    return studyProgramTypeCache.ids;
  }
  const res = await apiPaginated<Raw>('institution/reference/unit-types', { page: 1, per_page: 200 });
  const ids = new Set(res.data.filter((t) => isStudyProgramType(t)).map((t) => String(t.id)));
  studyProgramTypeCache = { at: Date.now(), ids };
  return ids;
}

export async function loadInstitutionUnitOptions(institutionId: string) {
  const programs = await loadInstitutionPrograms(institutionId);
  return programs.map(({ id, name }) => ({ id, name }));
}

/** Forget the cached unit options and programs (tests). */
export function resetUnitOptionsCache() {
  programCache.clear();
  programInflight.clear();
  dashCache.clear();
  dashInflight.clear();
  instChartCache.clear();
  instChartInflight.clear();
  studyProgramTypeCache = null;
}

/**
 * The unit a rectorat user is browsing: it must belong to their institution (a foreign or unknown
 * id is "not found"), and with none given the first unit is used. Directories that the API can
 * only filter by unit (lecturers, courses, curricula, classes...) are read per unit.
 */
export async function resolveInstitutionUnit(institutionId: string, raw: string) {
  const units = await loadInstitutionUnitOptions(institutionId);
  if (!raw) {
    if (!units.length) throw markSafeError(new Error('Unit not found'));
    return { unitId: units[0].id, units };
  }
  if (!isUuid(raw) || !units.some((u) => u.id === raw)) throw markSafeError(new Error('Unit not found'));
  return { unitId: raw, units };
}

export interface ActivityFilterInst {
  page: number;
  search: string;
  yearId: string;
  sort: string;
}

/** One page of semester activities of every student of the institution. */
export async function loadInstitutionStudentActivities(institutionId: string, f: ActivityFilterInst, pageSize = 20) {
  return apiPaginated<Raw>('academic/student/campaign/student-activities', {
    page: f.page,
    per_page: pageSize,
    search: f.search,
    institution_id: institutionId,
    academic_year_id: isUuid(f.yearId) ? f.yearId : undefined,
    sort_by: 'student_code',
    sort_dir: 'asc',
  }, { searchParam: 'search' });
}

/**
 * A student of this institution (by student id) and its owner's individual id, for the profile
 * page. A student of another institution is "not found", the same as an unknown id.
 */
export async function loadInstitutionStudent(institutionId: string, studentId: string): Promise<{ id: string; individual_id: string }> {
  const notFound = () => markSafeError(new Error('Student not found'));
  if (!isUuid(studentId)) throw notFound();
  const raw = await apiFetch<Raw>(`academic/student/master/students/${encodeURIComponent(studentId)}`).catch(() => null);
  const st = (raw?.data ?? raw) as Raw | null;
  if (!st?.id || !isUuid(String(st.individual_id ?? '')) || !isUuid(String(st.unit_id ?? ''))) throw notFound();
  const units = await loadInstitutionUnitOptions(institutionId);
  if (!units.some((u) => u.id === st.unit_id)) throw notFound();
  return { id: String(st.id), individual_id: String(st.individual_id) };
}

/**
 * One curriculum of this institution together with its course list (`curriculum_details`),
 * enriched with semester names and sorted by semester order then course code.
 */
export async function loadInstitutionCurriculumDetail(institutionId: string, curriculumId: string) {
  const notFound = () => markSafeError(new Error('Not found'));
  if (!isUuid(curriculumId)) throw notFound();
  const [raw, units, semesters] = await Promise.all([
    apiFetch<Raw>(`academic/course/master/curriculums/${encodeURIComponent(curriculumId)}`).catch(() => null),
    loadInstitutionUnitOptions(institutionId),
    apiPaginated<Raw>('academic/course/reference/semesters', { page: 1, per_page: 100 }).then((r) => r.data).catch(() => [] as Raw[]),
  ]);
  const curriculum = (raw?.data ?? raw) as Raw | null;
  if (!curriculum?.id || !isUuid(String(curriculum.unit_id ?? '')) || !units.some((u) => u.id === curriculum.unit_id)) {
    throw notFound();
  }
  const semById = new Map<string, { code: number; name: string }>();
  for (const s of semesters) {
    if (s?.id) semById.set(String(s.id), { code: Number(s.code ?? Number.MAX_SAFE_INTEGER), name: String(s.name ?? s.code ?? '') });
  }
  const rawDetails = Array.isArray(curriculum.curriculum_details) ? (curriculum.curriculum_details as Raw[]) : [];
  const details = rawDetails
    .map((d): Raw => {
      const sem = d.semester_id ? semById.get(String(d.semester_id)) : undefined;
      return {
        ...d,
        semester_name: d.semester?.name ?? d.semester_name ?? sem?.name ?? undefined,
        _semester_code: Number(d.semester?.code ?? sem?.code ?? Number.MAX_SAFE_INTEGER),
      };
    })
    .sort((a, b) => a._semester_code - b._semester_code || String(a.course?.code ?? a.course_code ?? '').localeCompare(String(b.course?.code ?? b.course_code ?? '')));
  return { curriculum, details };
}

/**
 * One unit campaign activity (semester period) of this institution together with its teaching
 * decrees and teaching classes (read-only).
 */
export async function loadInstitutionActivityDetail(institutionId: string, activityId: string) {
  const notFound = () => markSafeError(new Error('Not found'));
  if (!isUuid(activityId)) throw notFound();
  const [raw, units, decrees, teaches] = await Promise.all([
    apiFetch<Raw>(`academic/campaign/transaction/activities/${encodeURIComponent(activityId)}`).catch(() => null),
    loadInstitutionUnitOptions(institutionId),
    apiPaginated<Raw>('academic/campaign/transaction/teach-decrees', { page: 1, per_page: 100, activity_id: activityId }).then((r) => r.data).catch(() => [] as Raw[]),
    apiPaginated<Raw>('academic/campaign/transaction/teaches', { page: 1, per_page: 200, activity_id: activityId }).then((r) => r.data).catch(() => [] as Raw[]),
  ]);
  const activity = (raw?.data ?? raw) as Raw | null;
  const unit = activity?.unit_id ? units.find((u) => u.id === activity.unit_id) : undefined;
  if (!activity?.id || !unit) throw notFound();
  return {
    activity,
    unitName: String(activity.unit?.name ?? activity.unit_name ?? unit.name),
    decrees: decrees.filter((d) => !d.activity_id || d.activity_id === activityId),
    teaches: teaches
      .filter((t) => !t.activity_id || t.activity_id === activityId)
      .sort((a, b) => String(a.course?.code ?? a.name ?? '').localeCompare(String(b.course?.code ?? b.name ?? ''))),
  };
}

/**
 * One teaching class of this institution together with its schedules (with weekday and room names),
 * lecturers, enrolled students, and evaluation components (read-only).
 */
export async function loadInstitutionTeachDetail(institutionId: string, teachId: string) {
  const notFound = () => markSafeError(new Error('Not found'));
  if (!isUuid(teachId)) throw notFound();
  const [raw, units, rawSchedules] = await Promise.all([
    apiFetch<Raw>(`academic/campaign/transaction/teaches/${encodeURIComponent(teachId)}`).catch(() => null),
    loadInstitutionUnitOptions(institutionId),
    apiPaginated<Raw>('academic/campaign/transaction/schedules', { page: 1, per_page: 100, teach_id: teachId }).then((r) => r.data).catch(() => [] as Raw[]),
  ]);
  const teach = (raw?.data ?? raw) as Raw | null;
  const unitId = teach ? teachUnit(teach) : undefined;
  const unit = unitId ? units.find((u) => u.id === unitId) : undefined;
  if (!teach?.id || !unit) throw notFound();
  const schedules = rawSchedules.filter((s) => !s.teach_id || s.teach_id === teachId);
  const scheduleNames = schedules.length > 0 ? await loadScheduleNames(unit.id) : { weekday: {}, room: {} };
  return {
    teach,
    unitId: unit.id,
    unitName: unit.name,
    schedules,
    scheduleNames,
  };
}

/**
 * One class code (kelas) of this institution together with its semester activity and the teaching
 * classes (`teaches`) scheduled in it (read-only).
 */
export async function loadInstitutionClassCodeDetail(institutionId: string, classCodeId: string) {
  const notFound = () => markSafeError(new Error('Not found'));
  if (!isUuid(classCodeId)) throw notFound();
  const [raw, units, teaches] = await Promise.all([
    apiFetch<Raw>(`academic/campaign/transaction/class-codes/${encodeURIComponent(classCodeId)}`).catch(() => null),
    loadInstitutionUnitOptions(institutionId),
    apiPaginated<Raw>('academic/campaign/transaction/teaches', { page: 1, per_page: 200, class_code_id: classCodeId }).then((r) => r.data).catch(() => [] as Raw[]),
  ]);
  const classCode = (raw?.data ?? raw) as Raw | null;
  const unit = classCode?.unit_id ? units.find((u) => u.id === classCode.unit_id) : undefined;
  if (!classCode?.id || !unit) throw notFound();
  let activity: Raw | null = classCode.activity ?? null;
  if (!activity?.name && classCode.activity_id && isUuid(String(classCode.activity_id))) {
    const rawAct = await apiFetch<Raw>(`academic/campaign/transaction/activities/${encodeURIComponent(String(classCode.activity_id))}`).catch(() => null);
    activity = (rawAct?.data ?? rawAct) as Raw | null;
  }
  return {
    classCode: activity ? { ...classCode, activity } : classCode,
    unitId: unit.id,
    unitName: unit.name,
    teaches: teaches
      .filter((t) => !t.class_code_id || t.class_code_id === classCodeId)
      .sort((a, b) => String(a.course?.code ?? a.name ?? '').localeCompare(String(b.course?.code ?? b.name ?? ''))),
  };
}

/**
 * One course (mata kuliah) of this institution together with its reference names (variety, group,
 * competence), learning plans (RPS), evaluation plans, and teaching classes (read-only).
 */
export async function loadInstitutionCourseDetail(institutionId: string, courseId: string) {
  const notFound = () => markSafeError(new Error('Not found'));
  if (!isUuid(courseId)) throw notFound();
  const list = (path: string, extra: Raw = {}) =>
    apiPaginated<Raw>(path, { page: 1, per_page: 100, ...extra }).then((r) => r.data).catch(() => [] as Raw[]);
  const [raw, units, learnPlannings, evaluationPlannings, teaches, varieties, groups, competences, evalTypes] = await Promise.all([
    apiFetch<Raw>(`academic/course/master/courses/${encodeURIComponent(courseId)}`).catch(() => null),
    loadInstitutionUnitOptions(institutionId),
    list('academic/course/master/course-learn-plannings', { course_id: courseId }),
    list('academic/course/master/course-evaluation-plannings', { course_id: courseId }),
    apiPaginated<Raw>('academic/campaign/transaction/teaches', { page: 1, per_page: 200, course_id: courseId }).then((r) => r.data).catch(() => [] as Raw[]),
    list('academic/course/reference/varieties'),
    list('academic/course/reference/groups'),
    list('academic/course/reference/competences'),
    list('academic/course/reference/evaluation-types'),
  ]);
  const course = (raw?.data ?? raw) as Raw | null;
  const unit = course?.unit_id ? units.find((u) => u.id === course.unit_id) : undefined;
  if (!course?.id || !unit) throw notFound();

  const nameMap = (rows: Raw[]) => new Map(rows.filter((r) => r?.id).map((r) => [String(r.id), String(r.name ?? r.code ?? '')]));
  const varietyById = nameMap(varieties);
  const groupById = nameMap(groups);
  const competenceById = nameMap(competences);
  const evalTypeById = nameMap(evalTypes);

  const enrichedCourse: Raw = {
    ...course,
    variety_name: course.variety?.name ?? course.variety_name ?? (course.variety_id ? varietyById.get(String(course.variety_id)) : undefined),
    group_name: course.group?.name ?? course.group_name ?? (course.group_id ? groupById.get(String(course.group_id)) : undefined),
    competence_name: course.competence?.name ?? course.competence_name ?? (course.competence_id ? competenceById.get(String(course.competence_id)) : undefined),
  };

  const byCodeThenName = (a: Raw, b: Raw) =>
    (Number(a.code ?? Number.MAX_SAFE_INTEGER) - Number(b.code ?? Number.MAX_SAFE_INTEGER)) ||
    String(a.name ?? '').localeCompare(String(b.name ?? ''));

  return {
    course: enrichedCourse,
    unitId: unit.id,
    unitName: unit.name,
    learnPlannings: learnPlannings
      .filter((r) => !r.course_id || r.course_id === courseId)
      .sort(byCodeThenName),
    evaluationPlannings: evaluationPlannings
      .filter((r) => !r.course_id || r.course_id === courseId)
      .map((r): Raw => ({
        ...r,
        evaluation_type_name: r.evaluation_type?.name ?? r.evaluation_type_name ?? (r.evaluation_type_id ? evalTypeById.get(String(r.evaluation_type_id)) : undefined),
      }))
      .sort(byCodeThenName),
    teaches: teaches
      .filter((t) => !t.course_id || t.course_id === courseId)
      .sort((a, b) =>
        String(b.activity?.name ?? '').localeCompare(String(a.activity?.name ?? '')) ||
        String(a.class_code?.name ?? a.name ?? '').localeCompare(String(b.class_code?.name ?? b.name ?? '')),
      ),
  };
}

/** Headline totals for the institution home: prefers the unified `charts/institution/{id}` endpoint. */
export async function loadInstitutionSummary(institutionId: string, scope = '') {
  const chart = await loadInstitutionChartBundle(institutionId, scope);
  if (chart?.summary) {
    return chart.summary as {
      units: number | null;
      students: number | null;
      activities: number | null;
      candidates: number | null;
      studentsByUnit: { name: string; value: number }[];
      studentsByStatus: { name: string; value: number }[];
    };
  }

  const total = (path: string, extra: Raw = {}) =>
    apiPaginated<Raw>(path, { page: 1, per_page: 1, ...extra }).then((r) => r.pagination.total_data).catch(() => null);
  const inst = { institution_id: institutionId };
  const STUDENTS = 'academic/student/master/students';

  const [units, students, activities, candidates, unitOptions, statuses] = await Promise.all([
    total('institution/master/units', inst),
    total(STUDENTS, inst),
    total('academic/student/campaign/student-activities', inst),
    total('academic/candidate/master/candidates', inst),
    loadInstitutionUnitOptions(institutionId).catch(() => []),
    apiPaginated<Raw>('academic/student/reference/statuses', { page: 1, per_page: 100 }).then((r) => r.data).catch(() => []),
  ]);

  /** Students per study program and per status, from the API's own totals (a page of one row each). */
  const byUnit = await inBatches(unitOptions.slice(0, 60), 5, async (u) => ({ name: u.name, value: (await total(STUDENTS, { ...inst, unit_id: u.id })) ?? 0 }));
  const byStatus = await inBatches(statuses, 5, async (st) => ({ name: String(st.name ?? st.code ?? ''), value: (await total(STUDENTS, { ...inst, status_id: st.id })) ?? 0 }));
  const top = (rows: { name: string; value: number }[]) => rows.filter((r) => r.value > 0).sort((a, b) => b.value - a.value);
  return { units, students, activities, candidates, studentsByUnit: top(byUnit), studentsByStatus: top(byStatus) };
}

export interface Program {
  id: string;
  name: string;
  code: string;
  education: string;
  parent: string;
  active: boolean;
  feederSynced: boolean;
}

/** The institution's study programs, A-Z (cached and deduplicated in-flight). */
export async function loadInstitutionPrograms(institutionId: string): Promise<Program[]> {
  const hit = programCache.get(institutionId);
  if (hit && Date.now() - hit.at < UNITS_TTL_MS) return hit.data;

  const existing = programInflight.get(institutionId);
  if (existing) return existing;

  const pending = (async () => {
    const res = await apiPaginated<Raw>('institution/master/units', {
      page: 1,
      per_page: 200,
      institution_id: institutionId,
      with_relations: 'true',
    });
    const data = res.data
      .filter((u) => (!u.institution_id || u.institution_id === institutionId) && isStudyProgramType(u.unit_type))
      .map((u) => ({
        id: String(u.id),
        name: String(u.name ?? u.code ?? u.id),
        code: String(u.code ?? ''),
        education: String(u.education?.name ?? ''),
        parent: String(u.parent?.name ?? ''),
        active: u.is_active !== false,
        feederSynced: Boolean(u.feeder_id),
      }))
      .sort((a, b) => a.name.localeCompare(b.name));
    programCache.set(institutionId, { at: Date.now(), data });
    if (programCache.size > 100) programCache.delete(programCache.keys().next().value as string);
    return data;
  })().finally(() => {
    programInflight.delete(institutionId);
  });

  programInflight.set(institutionId, pending);
  return pending;
}

/**
 * A short-lived cache of the programs' dashboards: building the institution view needs one call per
 * program (and the selected program's detail needs the same one again). Keyed by the caller's role
 * too, so nobody is served a dashboard fetched under someone else's permissions. Failures are not cached.
 */
const DASH_TTL_MS = 5 * 60_000;
const dashCache = new Map<string, { at: number; data: Raw | null }>();
const dashInflight = new Map<string, Promise<{ data: Raw | null; failed: boolean }>>();

/**
 * One program's dashboard. `data` is null when the API has none for it ("Unit not found": a program
 * without curriculum or students yet, which is normal and cached); `failed` is true for real errors
 * (access denied, server errors), which are never cached.
 */
async function cachedDashboard(scope: string, unitId: string): Promise<{ data: Raw | null; failed: boolean }> {
  const key = `${scope}:${unitId}`;
  const hit = dashCache.get(key);
  if (hit && Date.now() - hit.at < DASH_TTL_MS) return { data: hit.data, failed: false };

  const existing = dashInflight.get(key);
  if (existing) return existing;

  const pending = (async () => {
    try {
      const data = await loadUnitDashboard(unitId);
      dashCache.set(key, { at: Date.now(), data });
      if (dashCache.size > 500) dashCache.delete(dashCache.keys().next().value as string);
      return { data, failed: false };
    } catch (e) {
      if ((e as Error).message === 'Unit not found') {
        dashCache.set(key, { at: Date.now(), data: null });
        return { data: null, failed: false };
      }
      console.warn(`[institution] dashboard of unit ${unitId} unavailable: ${(e as Error).message}`);
      return { data: null, failed: true };
    }
  })().finally(() => {
    dashInflight.delete(key);
  });

  dashInflight.set(key, pending);
  return pending;
}

/** The full dashboard of one of the institution's study programs (inline detail panel). */
export async function loadInstitutionProgram(institutionId: string, scope: string, rawUnitId: string) {
  const programs = await loadInstitutionPrograms(institutionId);
  const unit = rawUnitId ? programs.find((p) => p.id === rawUnitId) : programs[0];
  if (!unit) throw markSafeError(new Error('Unit not found'));
  const { data } = await cachedDashboard(scope, unit.id);
  if (!data) throw markSafeError(new Error('Unit not found'));
  return data;
}

const lastPositive = (values: number[]) => values.filter((v) => v > 0).at(-1) ?? null;
const prevPositive = (values: number[]) => {
  const pos = values.filter((v) => v > 0);
  return pos.length > 1 ? pos[pos.length - 2] : null;
};

/** True when a lecturer status label explicitly marks a lecturer as no longer active/teaching. */
export function isInactiveLecturerStatus(name: unknown): boolean {
  const n = String(name ?? '').toLowerCase().trim();
  if (!n) return false;
  return /non[\s-]*aktif|tidak\s+aktif|inactive|keluar|pensiun|meninggal|wafat|berhenti|diberhentikan|resign|putus/.test(n);
}

/** Counts unique active homebase lecturers belonging to a study program unit. */
export function countActiveHomebaseLecturers(
  homebases: Raw[],
  unitId: string,
  inactiveStatusIds: ReadonlySet<string> = new Set(),
): number {
  const seen = new Set<string>();
  for (const h of homebases) {
    if (!h || typeof h !== 'object') continue;
    if (h.unit_id && String(h.unit_id) !== unitId) continue;
    const statusId = String(h.status_id ?? h.lecturer?.status_id ?? '');
    if (statusId && inactiveStatusIds.has(statusId)) continue;
    const statusName = h.status_name ?? h.status?.name ?? h.lecturer?.status?.name;
    if (statusName && isInactiveLecturerStatus(statusName)) continue;
    const lid = String(h.lecturer_id ?? h.lecturer?.id ?? h.id ?? '');
    if (lid) seen.add(lid);
  }
  return seen.size;
}

/** Sums active-status series from a unit's `student_academic_year_chart`, or null if no active series exists. */
export function sumActiveStudentsFromTrend(line: LineData | null): number | null {
  if (!line) return null;
  const activeSeries = line.series.filter((s) => statusTone(s.name) === 'green');
  if (activeSeries.length === 0) return null;
  return activeSeries.reduce(
    (sum, s) => sum + s.values.reduce((acc, v) => acc + (v > 0 ? v : 0), 0),
    0,
  );
}

async function loadUnitHomebaseLecturers(unitId: string, inactiveStatusIds: ReadonlySet<string>): Promise<number> {
  try {
    const first = await apiPaginated<Raw>('academic/lecturer/transaction/homebases', {
      page: 1,
      per_page: 500,
      unit_id: unitId,
    });
    const extraPages = Math.min(first.pagination.total_page, 5);
    const rest =
      extraPages > 1
        ? await Promise.all(
            Array.from({ length: extraPages - 1 }, (_, i) =>
              apiPaginated<Raw>('academic/lecturer/transaction/homebases', {
                page: i + 2,
                per_page: 500,
                unit_id: unitId,
              })
                .then((r) => r.data)
                .catch(() => [] as Raw[]),
            ),
          )
        : [];
    return countActiveHomebaseLecturers([...first.data, ...rest.flat()], unitId, inactiveStatusIds);
  } catch {
    return 0;
  }
}

/**
 * The executive view of the institution: every study program's own dashboard rolled up into totals,
 * trends and distributions, plus one row per program for the comparison charts and table. A program
 * whose dashboard cannot be read still gets a row (marked not loaded) and is counted in `failed`.
 */
export async function loadInstitutionAnalytics(institutionId: string, scope: string) {
  const chart = await loadInstitutionChartBundle(institutionId, scope);
  if (chart?.totals && Array.isArray(chart.programs)) {
    return {
      institutionName: String(chart.institutionName ?? ''),
      failed: Number(chart.failed ?? 0),
      totals: chart.totals,
      studentTrend: chart.studentTrend ?? null,
      registrantTrend: chart.registrantTrend ?? null,
      gpaTrend: chart.gpaTrend ?? null,
      religionTrend: chart.religionTrend ?? null,
      studentRegions: chart.studentRegions ?? [],
      lecturerGroups: chart.lecturerGroups ?? [],
      lecturerRanks: chart.lecturerRanks ?? [],
      courseCategories: chart.courseCategories ?? [],
      programs: chart.programs,
    };
  }

  const [programs, studentStatuses, lecturerStatuses] = await Promise.all([
    loadInstitutionPrograms(institutionId),
    apiPaginated<Raw>('academic/student/reference/statuses', { page: 1, per_page: 100 }).then((r) => r.data).catch(() => [] as Raw[]),
    apiPaginated<Raw>('academic/lecturer/reference/statuses', { page: 1, per_page: 100 }).then((r) => r.data).catch(() => [] as Raw[]),
  ]);

  const activeStudentStatusIds = studentStatuses
    .filter((st) => statusTone(String(st.name ?? '')) === 'green' && st.id)
    .map((st) => String(st.id));
  const inactiveLecturerStatusIds = new Set(
    lecturerStatuses
      .filter((st) => isInactiveLecturerStatus(st.name) && st.id)
      .map((st) => String(st.id)),
  );

  const rows = await inBatches(programs, 4, async (p) => {
    const [{ data: d, failed }, headcount, activeHeadcount, lecturers] = await Promise.all([
      cachedDashboard(scope, p.id),
      apiPaginated<Raw>('academic/student/master/students', { page: 1, per_page: 1, institution_id: institutionId, unit_id: p.id })
        .then((r) => r.pagination.total_data)
        .catch(() => 0),
      activeStudentStatusIds.length > 0
        ? apiPaginated<Raw>('academic/student/master/students', {
            page: 1,
            per_page: 1,
            institution_id: institutionId,
            unit_id: p.id,
            status_ids: activeStudentStatusIds.join(','),
          })
            .then((r) => r.pagination.total_data)
            .catch(() => null)
        : Promise.resolve(null),
      loadUnitHomebaseLecturers(p.id, inactiveLecturerStatusIds),
    ]);
    return { p, d, headcount, activeHeadcount, lecturers, failed };
  });
  const ok = rows.filter(
    (r): r is { p: Program; d: Raw; headcount: number; activeHeadcount: number | null; lecturers: number; failed: boolean } =>
      r.d !== null,
  );
  const lines = (key: string) => ok.map((r) => lineFromOption(r.d[key]));

  const perProgram = rows.map(({ p, d, headcount, activeHeadcount, lecturers }) => {
    const sl = d ? trimTrailingEmpty(lineFromOption(d.student_academic_year_chart)) : null;
    const gl = d ? trimTrailingEmpty(lineFromOption(d.average_gpa_trend)) : null;
    const periods = totalsPerCategory(sl).filter((v) => v > 0);
    const activeStudents = activeHeadcount ?? sumActiveStudentsFromTrend(sl) ?? headcount;
    const gpaValues = gl?.series[0]?.values ?? [];
    return {
      ...p,
      loaded: d !== null,
      students: headcount,
      activeStudents,
      latestStudents: periods.at(-1) ?? 0,
      courses: Number(d?.matakuliah?.total_matakuliah) || 0,
      credits: Number(d?.matakuliah?.total_credit) || 0,
      curricula: Number(d?.total_curriculum) || 0,
      staff: Array.isArray(d?.staffes) ? d.staffes.length : 0,
      gpa: gl ? lastPositive(gpaValues) : null,
      gpaPrev: gl ? prevPositive(gpaValues) : null,
      lecturers,
      studentLecturerRatio: lecturers > 0 && activeStudents > 0 ? Math.round((activeStudents / lecturers) * 10) / 10 : null,
    };
  });

  const totalStudents = perProgram.reduce((acc, r) => acc + r.students, 0);
  const totalActiveStudents = perProgram.reduce((acc, r) => acc + r.activeStudents, 0);
  const totalLecturers = perProgram.reduce((acc, r) => acc + r.lecturers, 0);
  const gpas = perProgram.map((r) => r.gpa).filter((g): g is number => g !== null);
  const unweightedGpa = gpas.length ? gpas.reduce((a, b) => a + b, 0) / gpas.length : null;
  const weightedNum = perProgram.reduce((acc, r) => (r.gpa !== null && r.students > 0 ? acc + r.gpa * r.students : acc), 0);
  const weightedDen = perProgram.reduce((acc, r) => (r.gpa !== null && r.students > 0 ? acc + r.students : acc), 0);
  const weightedGpa = weightedDen > 0 ? weightedNum / weightedDen : unweightedGpa;

  return {
    institutionName: String(ok.find((r) => r.d.institution?.name)?.d.institution?.name ?? ''),
    failed: rows.filter((r) => r.failed).length,
    totals: {
      programs: perProgram.length,
      active: perProgram.filter((r) => r.active).length,
      feederSynced: perProgram.filter((r) => r.feederSynced).length,
      students: totalStudents,
      activeStudents: totalActiveStudents,
      courses: perProgram.reduce((acc, r) => acc + r.courses, 0),
      credits: perProgram.reduce((acc, r) => acc + r.credits, 0),
      curricula: perProgram.reduce((acc, r) => acc + r.curricula, 0),
      staff: perProgram.reduce((acc, r) => acc + r.staff, 0),
      lecturers: totalLecturers,
      studentLecturerRatio:
        totalLecturers > 0 && totalActiveStudents > 0 ? Math.round((totalActiveStudents / totalLecturers) * 10) / 10 : null,
      gpa: unweightedGpa,
      weightedGpa,
    },
    studentTrend: trimTrailingEmpty(sumLines(lines('student_academic_year_chart'))),
    registrantTrend: trimTrailingEmpty(sumLines(lines('registered_student_academic_year_chart'))),
    gpaTrend: withData(trimTrailingEmpty(meanLine(lines('average_gpa_trend'), 'IPK'))),
    religionTrend: withData(trimTrailingEmpty(sumLines(lines('student_religion_distribution')))),
    studentRegions: sumSlices(ok.map((r) => rowsFromDataset(r.d.student_regency_distribution || r.d.student_sub_district_distribution))),
    lecturerGroups: sumSlices(ok.map((r) => slicesFromOption(r.d.lecturer_academic_group_distribution))),
    lecturerRanks: sumSlices(ok.map((r) => slicesFromOption(r.d.lecturer_academic_rank_distribution))),
    courseCategories: sumSlices(ok.map((r) => slicesFromOption(r.d.course_category_distribution))),
    programs: perProgram.sort((a, b) => b.students - a.students || a.name.localeCompare(b.name)),
  };
}

export interface InstitutionDemographics extends IndividualDemographicsSummary {
  totalStudents: number;
  fetchedStudents: number;
  feederSyncedStudents: number;
  registeredStudents: number;
  nisnStudents: number;
}

const DEMO_TTL_MS = 5 * 60_000;
const demoCache = new Map<string, { at: number; data: InstitutionDemographics }>();
const demoInflight = new Map<string, Promise<InstitutionDemographics>>();

/** Forget cached institution student demographics (tests). */
export function resetInstitutionDemographicsCache() {
  demoCache.clear();
  demoInflight.clear();
  instChartCache.clear();
  instChartInflight.clear();
}

const emptyStudentPage = () => ({ data: [] as Raw[], pagination: { page: 1, per_page: 200, total_page: 1, total_data: 0 } });

/**
 * Institution-wide student person-reference demographics (marital status, religion, gender, age,
 * age classification, education, occupation, profession, income, ID type, residence province,
 * inclusivity flags, and profile completeness). Full census up to 160 unique students; otherwise a
 * deterministic stratified sample across study programs and cohorts.
 */
export async function loadInstitutionDemographics(institutionId: string, scope: string): Promise<InstitutionDemographics> {
  const key = `${scope}:${institutionId}`;
  const hit = demoCache.get(key);
  if (hit && Date.now() - hit.at < DEMO_TTL_MS) return hit.data;

  const existing = demoInflight.get(key);
  if (existing) return existing;

  const pending = (async () => {
    const chart = await loadInstitutionChartBundle(institutionId, scope);
    if (chart?.demographics) {
      const data = chart.demographics as InstitutionDemographics;
      demoCache.set(key, { at: Date.now(), data });
      if (demoCache.size > 100) demoCache.delete(demoCache.keys().next().value as string);
      return data;
    }

    const firstPage = await apiPaginated<Raw>('academic/student/master/students', {
      page: 1,
      per_page: 200,
      institution_id: institutionId,
    }).catch(emptyStudentPage);

    const pageCount = Math.min(firstPage.pagination.total_page, 6);
    const extraPageNumbers = pageCount > 1 ? Array.from({ length: pageCount - 1 }, (_, i) => i + 2) : [];
    const morePages = extraPageNumbers.length
      ? await inBatches(extraPageNumbers, 3, (page) =>
          apiPaginated<Raw>('academic/student/master/students', {
            page,
            per_page: 200,
            institution_id: institutionId,
          })
            .then((r) => r.data)
            .catch(() => [] as Raw[]),
        )
      : ([] as Raw[][]);

    const students = [...firstPage.data, ...morePages.flat()];
    const uniquePeople: { individualId: string; cohort: string; stratum: string }[] = [];
    const seen = new Set<string>();
    for (const s of students) {
      const id = String(s.individual_id ?? '');
      if (!id || !isUuid(id) || seen.has(id)) continue;
      seen.add(id);
      const cohort = String(s.academic_year_name ?? s.academic_year?.name ?? '');
      const unitId = String(s.unit_id ?? '');
      uniquePeople.push({ individualId: id, cohort, stratum: `${unitId}:${cohort}` });
    }

    const targetPeople =
      uniquePeople.length <= 160 ? uniquePeople : pickStratifiedSample(uniquePeople, 150, (p) => p.stratum);

    const fetched = await inBatches(targetPeople, 6, async (item) => {
      const raw = await apiFetch<Raw>(`person/master/individual/${encodeURIComponent(item.individualId)}`).catch(() => null);
      const detail = (raw?.data ?? raw) as Raw | null;
      return detail && typeof detail === 'object' ? { detail, cohort: item.cohort } : null;
    });
    const individualRecords = fetched.filter((r): r is { detail: Raw; cohort: string } => r !== null);

    const studentSummary = summarizeUnitStudents(students, firstPage.pagination.total_data);
    const demographicSummary = summarizeIndividualDemographics(individualRecords, studentSummary.totalStudents);
    const data: InstitutionDemographics = {
      totalStudents: studentSummary.totalStudents,
      fetchedStudents: studentSummary.fetchedStudents,
      feederSyncedStudents: studentSummary.feederSyncedStudents,
      registeredStudents: studentSummary.registeredStudents,
      nisnStudents: studentSummary.nisnStudents,
      ...demographicSummary,
    };

    demoCache.set(key, { at: Date.now(), data });
    if (demoCache.size > 100) demoCache.delete(demoCache.keys().next().value as string);
    return data;
  })().finally(() => {
    demoInflight.delete(key);
  });

  demoInflight.set(key, pending);
  return pending;
}

/** Runs `fn` over `items` a few at a time so a big institution doesn't fire hundreds of requests at once. */
async function inBatches<T, R>(items: T[], size: number, fn: (item: T) => Promise<R>): Promise<R[]> {
  const out: R[] = [];
  for (let i = 0; i < items.length; i += size) out.push(...(await Promise.all(items.slice(i, i + size).map(fn))));
  return out;
}

/** One page of the institution's employees. The API cannot filter by institution, so rows of others are dropped. */
export async function loadInstitutionEmployees(institutionId: string, page: number, search: string, pageSize = 20) {
  const res = await apiPaginated<Raw>('institution/master/employees', { page, per_page: pageSize, search });
  return { ...res, data: res.data.filter((e) => !e.institution_id || e.institution_id === institutionId) };
}

/** One page of the institution's prospective students (candidates). */
export async function loadInstitutionCandidates(institutionId: string, page: number, search: string, pageSize = 20) {
  const res = await apiPaginated<Raw>('academic/candidate/master/candidates', { page, per_page: pageSize, search, institution_id: institutionId });
  return { ...res, data: res.data.filter((c) => !c.institution_id || c.institution_id === institutionId) };
}
