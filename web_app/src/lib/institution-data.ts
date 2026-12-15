// Institution data layer for the rectorat role (read-only).
import { query } from '@solidjs/router';

import { requireAuth } from '../server/auth';
import { loadInstitutionActivityDetail as loadInstitutionStudentActivityDetail } from '../server/enrollment';
import { loadFeederPage } from '../server/feeder';
import { listRecords } from '../server/crud';
import {
  loadInstitutionActivityDetail,
  loadInstitutionAnalytics,
  loadInstitutionClassCodeDetail,
  loadInstitutionCourseDetail,
  loadInstitutionCurriculumDetail,
  loadInstitutionDemographics,
  loadInstitutionProgram,
  loadInstitutionCandidates,
  loadInstitutionEmployees,
  loadInstitutionStudent,
  loadInstitutionStudentActivities,
  loadInstitutionSummary,
  loadInstitutionStudents,
  loadInstitutionTeachDetail,
  loadInstitutionUnitOptions,
  loadInstitutionUnits,
  resolveInstitutionUnit,
  resolveMyInstitution,
} from '../server/institution';
import { loadUnitActivityOptions, loadUnitLecturers, loadUnitTeaches } from '../server/unit';
import { loadStudentProfile } from '../server/student';
import type { TopKey } from './crud-schema';
import { parsePageSize } from './url';

export const getInstitutionUnits = query(async (rawId: string, page: number, search: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionUnits(id, page, search);
}, 'institution-units');

export const getInstitutionStudents = query(async (rawId: string, page: number, search: string, sort: string, size: number) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionStudents(id, { page, search, sort }, parsePageSize(size));
}, 'institution-students');

export const getInstitutionStudentActivities = query(async (rawId: string, page: number, search: string, yearId: string, size: number) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return { activities: await loadInstitutionStudentActivities(id, { page, search, yearId, sort: '' }, parsePageSize(size)) };
}, 'institution-student-activities');

/** One semester of a student of my institution: courses, marks and grades (read-only). */
export const getInstitutionStudentActivityDetail = query(async (rawId: string, activityId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  const units = await loadInstitutionUnitOptions(id);
  return loadInstitutionStudentActivityDetail(units.map((u) => u.id), activityId);
}, 'institution-student-activity-detail');

/** One curriculum of my institution together with its course list (read-only). */
export const getInstitutionCurriculumDetail = query(async (rawId: string, curriculumId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionCurriculumDetail(id, curriculumId);
}, 'institution-curriculum-detail');

/** One unit campaign activity of my institution with its teaching decrees and classes (read-only). */
export const getInstitutionActivityDetail = query(async (rawId: string, activityId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionActivityDetail(id, activityId);
}, 'institution-activity-detail');

/** One teaching class of my institution with its schedules, lecturers, students and evaluations (read-only). */
export const getInstitutionTeachDetail = query(async (rawId: string, teachId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionTeachDetail(id, teachId);
}, 'institution-teach-detail');

/** One class code (kelas) of my institution with its activity and scheduled teaching classes (read-only). */
export const getInstitutionClassCodeDetail = query(async (rawId: string, classCodeId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionClassCodeDetail(id, classCodeId);
}, 'institution-class-code-detail');

/** One course (mata kuliah) of my institution with its learning plans, evaluation plans, and teaching classes (read-only). */
export const getInstitutionCourseDetail = query(async (rawId: string, courseId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  return loadInstitutionCourseDetail(id, courseId);
}, 'institution-course-detail');

/** The institution's units for the unit picker: one request, reused across pages and filters. */
export const getInstitutionUnitOptions = query(async (rawId: string) => {
  'use server';
  return loadInstitutionUnitOptions(resolveMyInstitution(await requireAuth(), rawId));
}, 'institution-unit-options');

/** The activities (semesters) of one of the institution's units, for the classes filter: once per unit. */
export const getInstitutionActivityOptions = query(async (rawId: string, unit: string) => {
  'use server';
  const { unitId } = await resolveInstitutionUnit(resolveMyInstitution(await requireAuth(), rawId), unit);
  return loadUnitActivityOptions(unitId);
}, 'institution-activity-options');

/** Directories the API can only filter by unit: `unit` picks one of the institution's own units. */
export const getInstitutionLecturers = query(async (rawId: string, unit: string, page: number, search: string, size: number) => {
  'use server';
  const { unitId } = await resolveInstitutionUnit(resolveMyInstitution(await requireAuth(), rawId), unit);
  return { unitId, lecturers: await loadUnitLecturers(unitId, page, search, parsePageSize(size)) };
}, 'institution-lecturers');

export const getInstitutionTeaches = query(async (rawId: string, unit: string, page: number, search: string, activityId: string, lock: string, size: number) => {
  'use server';
  const { unitId } = await resolveInstitutionUnit(resolveMyInstitution(await requireAuth(), rawId), unit);
  return { unitId, teaches: await loadUnitTeaches(unitId, { page, search, activityId, lock }, parsePageSize(size)) };
}, 'institution-teaches');

export const INSTITUTION_RECORD_KEYS = ['course', 'curriculum', 'activity', 'classCode', 'grade', 'staff'] as const satisfies readonly TopKey[];
export type InstitutionRecordKey = (typeof INSTITUTION_RECORD_KEYS)[number];

export const getInstitutionRecords = query(async (rawId: string, key: InstitutionRecordKey, unit: string, page: number, search: string, size: number) => {
  'use server';
  if (!INSTITUTION_RECORD_KEYS.includes(key)) throw new Error('Not found');
  const { unitId } = await resolveInstitutionUnit(resolveMyInstitution(await requireAuth(), rawId), unit);
  return { unitId, records: await listRecords(key, unitId, page, search, parsePageSize(size)) };
}, 'institution-records');

/** A student of my institution with the full profile (identities, semesters, advisers, trend). */
export const getInstitutionStudentProfile = query(async (rawId: string, studentId: string) => {
  'use server';
  const id = resolveMyInstitution(await requireAuth(), rawId);
  const s = await loadInstitutionStudent(id, studentId);
  return loadStudentProfile(s.individual_id, { studentId: s.id });
}, 'institution-student-profile');

export const getInstitutionSummary = query(async (rawId: string) => {
  'use server';
  const auth = await requireAuth();
  return loadInstitutionSummary(resolveMyInstitution(auth, rawId), auth.activeRoleId ?? '');
}, 'institution-summary');

export const getInstitutionAnalytics = query(async (rawId: string) => {
  'use server';
  const auth = await requireAuth();
  return loadInstitutionAnalytics(resolveMyInstitution(auth, rawId), auth.activeRoleId ?? '');
}, 'institution-analytics');

export const getInstitutionDemographics = query(async (rawId: string) => {
  'use server';
  const auth = await requireAuth();
  return loadInstitutionDemographics(resolveMyInstitution(auth, rawId), auth.activeRoleId ?? '');
}, 'institution-demographics');

/** The inline detail of one study program ('' = the first one). */
export const getInstitutionProgram = query(async (rawId: string, unitId: string) => {
  'use server';
  const auth = await requireAuth();
  return loadInstitutionProgram(resolveMyInstitution(auth, rawId), auth.activeRoleId ?? '', unitId);
}, 'institution-program');

export const getInstitutionEmployees = query(async (rawId: string, page: number, search: string, size: number) => {
  'use server';
  return loadInstitutionEmployees(resolveMyInstitution(await requireAuth(), rawId), page, search, parsePageSize(size));
}, 'institution-employees');

export const getInstitutionCandidates = query(async (rawId: string, page: number, search: string, size: number) => {
  'use server';
  return loadInstitutionCandidates(resolveMyInstitution(await requireAuth(), rawId), page, search, parsePageSize(size));
}, 'institution-candidates');

export const getFeederPage = query(async (rawId: string, group: 'master' | 'referensi', slug: string, page: number, size: number) => {
  'use server';
  resolveMyInstitution(await requireAuth(), rawId);
  return loadFeederPage(group === 'referensi' ? 'referensi' : 'master', slug, page, parsePageSize(size));
}, 'institution-feeder');
