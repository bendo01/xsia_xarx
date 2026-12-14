// Pure analytics helpers, demographic aggregators, and ChartSpec builders for the
// study-program (unit) deep analytical dashboard. No DOM, no network: 100% unit-tested.
import { periodLabel, totalsPerCategory } from './analytics';
import type { ChartSpec } from './chartjs';
import type { LineData, Slice } from './unit-dashboard';

type Raw = Record<string, any>;

/** Locale-neutral sentinel stored for missing/unpopulated reference values. */
export const UNKNOWN_KEY = '__unknown__';

const UNKNOWN_STRINGS = new Set(['', '-', 'tidak diketahui', 'unknown', 'n/a', 'null', 'none', 'belum diisi', UNKNOWN_KEY]);

export const isUnknownLabel = (v: string) => UNKNOWN_STRINGS.has(v.trim().toLowerCase());

const cleanLabel = (v: unknown): string => {
  const s = typeof v === 'string' ? v.trim() : '';
  return !s || isUnknownLabel(s) ? UNKNOWN_KEY : s;
};

const num = (v: unknown): number => {
  const n = typeof v === 'number' ? v : Number(v);
  return Number.isFinite(n) ? n : 0;
};

const round1 = (n: number) => Math.round(n * 10) / 10;
const round2 = (n: number) => Math.round(n * 100) / 100;

export interface DemographicSampleInfo {
  sampled: number;
  total: number;
  isSampled: boolean;
}

export interface AgeSummary {
  buckets: Slice[];
  average: number | null;
  median: number | null;
  min: number | null;
  max: number | null;
  knownCount: number;
}

export type CompletenessKey =
  | 'gender'
  | 'religion'
  | 'maritalStatus'
  | 'birthDate'
  | 'education'
  | 'occupation'
  | 'income'
  | 'identificationType';

export interface CompletenessItem {
  key: CompletenessKey;
  pct: number;
  known: number;
  total: number;
}

export type GpaTierKey = 'cumLaude' | 'veryGood' | 'good' | 'fair' | 'atRisk';

export interface GpaTierItem {
  key: GpaTierKey;
  value: number;
}

export interface GpaSummary {
  tiers: GpaTierItem[];
  meanIpk: number | null;
  medianIpk: number | null;
  minIpk: number | null;
  maxIpk: number | null;
  cumLaudePct: number | null;
  atRiskPct: number | null;
  recordedStudents: number;
  meanSemesterSks: number | null;
  meanCumulativeSks: number | null;
  sksBuckets: Slice[];
  ipsVsIpkTrend: LineData | null;
}

export type CreditMixKey = 'lecture' | 'practice' | 'fieldPractice' | 'simulation';
export type ReadinessKey = 'syllabus' | 'material' | 'practice' | 'dictation' | 'unit' | 'feeder';

export interface CourseQualitySummary {
  totalCourses: number;
  totalCredits: number;
  avgCreditsPerCourse: number | null;
  byCreditWeight: Slice[];
  creditMix: { key: CreditMixKey; value: number }[];
  readiness: { key: ReadinessKey; pct: number; count: number }[];
  feederSynced: number;
  feederSyncPct: number;
}

export interface OperationsSummary {
  totalCampaigns: number;
  totalClasses: number;
  lockedClasses: number;
  openClasses: number;
  totalClassEnrolled: number;
  funnel: { target: number; candidates: number; passed: number; enrolled: number; transfer: number } | null;
}

export interface LecturerSummary {
  homebaseCount: number;
  byContract: Slice[];
  byStatus: Slice[];
}

export interface UnitDeepAnalytics {
  totalStudents: number;
  fetchedStudents: number;
  feederSyncedStudents: number;
  registeredStudents: number;
  nisnStudents: number;
  byStatus: Slice[];
  byCohort: Slice[];
  bySelectionType: Slice[];
  byRegistrationType: Slice[];
  byCurriculum: Slice[];
  demographicSample: DemographicSampleInfo;
  maritalStatus: Slice[];
  maritalStatusByGender: LineData | null;
  maritalStatusByCohort: LineData | null;
  religion: Slice[];
  religionByGender: LineData | null;
  gender: Slice[];
  age: AgeSummary;
  ageClassification: Slice[];
  education: Slice[];
  occupation: Slice[];
  profession: Slice[];
  income: Slice[];
  identificationType: Slice[];
  residenceProvince: Slice[];
  flags: { specialNeed: number; kipKps: number; deceased: number };
  completeness: { items: CompletenessItem[]; overallPct: number };
  activityStatus: Slice[];
  financing: Slice[];
  gpa: GpaSummary;
  courses: CourseQualitySummary;
  operations: OperationsSummary;
  lecturers: LecturerSummary;
}

export interface CohortRow {
  code: string;
  label: string;
  total: number;
  yoyPct: number | null;
  topStatus: { name: string; count: number } | null;
  genders: { name: string; count: number }[];
  topReligion: { name: string; count: number } | null;
  gpa: number | null;
  gpaDiff: number | null;
}

/** Replaces `__unknown__` sentinels with a localised fallback label. */
export function localizeSlices(items: Slice[], unknownLabel: string, opts: { dropUnknown?: boolean } = {}): Slice[] {
  const out: Slice[] = [];
  for (const item of items) {
    if (item.value <= 0) continue;
    if (opts.dropUnknown && isUnknownLabel(item.name)) continue;
    out.push({ name: isUnknownLabel(item.name) ? unknownLabel : item.name, value: item.value });
  }
  return out;
}

/** Replaces `__unknown__` sentinels in a LineData's categories and series names. */
export function localizeLine(line: LineData | null, unknownLabel: string): LineData | null {
  if (!line) return null;
  return {
    categories: line.categories.map((c) => (isUnknownLabel(c) ? unknownLabel : c)),
    series: line.series.map((s) => ({
      name: isUnknownLabel(s.name) ? unknownLabel : s.name,
      values: s.values,
    })),
  };
}

/**
 * Deterministic stratified sampling across groups (e.g. academic-year cohorts) so every cohort
 * is represented proportionally when a unit has more students than `maxCount`.
 */
export function pickStratifiedSample<T>(items: T[], maxCount: number, keyOf: (item: T) => string): T[] {
  if (items.length <= maxCount || maxCount <= 0) return items.slice(0, Math.max(0, maxCount));
  const groups = new Map<string, T[]>();
  for (const item of items) {
    const k = keyOf(item) || UNKNOWN_KEY;
    const list = groups.get(k);
    if (list) list.push(item);
    else groups.set(k, [item]);
  }
  const entries = [...groups.entries()].sort((a, b) => a[0].localeCompare(b[0]));
  const total = items.length;
  const allocations = entries.map(([, list]) => {
    const exact = (list.length / total) * maxCount;
    const floor = Math.min(list.length, Math.max(1, Math.floor(exact)));
    return { list, count: floor, frac: exact - Math.floor(exact) };
  });

  let used = allocations.reduce((s, a) => s + a.count, 0);
  // If minimum-1 allocation exceeded maxCount (many tiny cohorts), trim largest groups first.
  while (used > maxCount) {
    let trimmed = false;
    for (const a of [...allocations].sort((x, y) => y.count - x.count)) {
      if (used <= maxCount) break;
      if (a.count > 1) {
        a.count--;
        used--;
        trimmed = true;
      }
    }
    if (!trimmed) break;
  }
  // Distribute remaining slots by largest fractional remainder.
  if (used < maxCount) {
    for (const a of [...allocations].sort((x, y) => y.frac - x.frac)) {
      if (used >= maxCount) break;
      if (a.count < a.list.length) {
        a.count++;
        used++;
      }
    }
  }

  const out: T[] = [];
  for (const { list, count } of allocations) {
    if (count <= 0) continue;
    if (count >= list.length) {
      out.push(...list);
      continue;
    }
    const step = list.length / count;
    for (let i = 0; i < count; i++) {
      out.push(list[Math.min(list.length - 1, Math.floor(i * step))]);
    }
  }
  return out.slice(0, maxCount);
}

/** Integer age in years from a YYYY-MM-DD / ISO date string, bounded to realistic student ages (10..100). */
export function computeAgeYears(birthDate: unknown, now = new Date()): number | null {
  if (typeof birthDate !== 'string' || !birthDate.trim()) return null;
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(birthDate.trim());
  if (!m) return null;
  const y = Number(m[1]);
  const mo = Number(m[2]);
  const d = Number(m[3]);
  if (!Number.isFinite(y) || mo < 1 || mo > 12 || d < 1 || d > 31) return null;
  let age = now.getUTCFullYear() - y;
  const curMonth = now.getUTCMonth() + 1;
  const curDay = now.getUTCDate();
  if (curMonth < mo || (curMonth === mo && curDay < d)) age--;
  return age >= 10 && age <= 100 ? age : null;
}

function countMap(values: string[]): Slice[] {
  const map = new Map<string, number>();
  for (const v of values) map.set(v, (map.get(v) ?? 0) + 1);
  return [...map.entries()]
    .map(([name, value]) => ({ name, value }))
    .sort((a, b) => {
      if (a.name === UNKNOWN_KEY && b.name !== UNKNOWN_KEY) return 1;
      if (b.name === UNKNOWN_KEY && a.name !== UNKNOWN_KEY) return -1;
      return b.value - a.value || a.name.localeCompare(b.name);
    });
}

function buildCrossTab(
  pairs: { category: string; series: string }[],
  opts: { sortCategories?: 'count' | 'alpha'; maxCategories?: number } = {},
): LineData | null {
  if (pairs.length === 0) return null;
  const catTotals = new Map<string, number>();
  const seriesTotalsMap = new Map<string, number>();
  const matrix = new Map<string, Map<string, number>>();

  for (const { category, series } of pairs) {
    catTotals.set(category, (catTotals.get(category) ?? 0) + 1);
    seriesTotalsMap.set(series, (seriesTotalsMap.get(series) ?? 0) + 1);
    let row = matrix.get(category);
    if (!row) {
      row = new Map<string, number>();
      matrix.set(category, row);
    }
    row.set(series, (row.get(series) ?? 0) + 1);
  }

  let categories = [...catTotals.keys()];
  if (opts.sortCategories === 'alpha') {
    categories.sort((a, b) => {
      if (a === UNKNOWN_KEY) return 1;
      if (b === UNKNOWN_KEY) return -1;
      return a.localeCompare(b);
    });
  } else {
    categories.sort((a, b) => {
      if (a === UNKNOWN_KEY && b !== UNKNOWN_KEY) return 1;
      if (b === UNKNOWN_KEY && a !== UNKNOWN_KEY) return -1;
      return (catTotals.get(b) ?? 0) - (catTotals.get(a) ?? 0) || a.localeCompare(b);
    });
  }
  if (opts.maxCategories && categories.length > opts.maxCategories) {
    categories = opts.sortCategories === 'alpha' ? categories.slice(-opts.maxCategories) : categories.slice(0, opts.maxCategories);
  }

  const seriesNames = [...seriesTotalsMap.keys()].sort((a, b) => {
    if (a === UNKNOWN_KEY && b !== UNKNOWN_KEY) return 1;
    if (b === UNKNOWN_KEY && a !== UNKNOWN_KEY) return -1;
    return (seriesTotalsMap.get(b) ?? 0) - (seriesTotalsMap.get(a) ?? 0) || a.localeCompare(b);
  });

  if (categories.length === 0 || seriesNames.length === 0) return null;
  return {
    categories,
    series: seriesNames.map((name) => ({
      name,
      values: categories.map((c) => matrix.get(c)?.get(name) ?? 0),
    })),
  };
}

function medianOf(sortedAsc: number[]): number | null {
  if (sortedAsc.length === 0) return null;
  const mid = Math.floor(sortedAsc.length / 2);
  return sortedAsc.length % 2 === 1 ? sortedAsc[mid] : (sortedAsc[mid - 1] + sortedAsc[mid]) / 2;
}

/** Summarises a unit's student list (entry pathways, registration types, curricula, Feeder sync). */
export function summarizeUnitStudents(students: Raw[], totalFromPagination: number) {
  let feederSyncedStudents = 0;
  let registeredStudents = 0;
  let nisnStudents = 0;

  const statuses: string[] = [];
  const cohorts: string[] = [];
  const selectionTypes: string[] = [];
  const registrationTypes: string[] = [];
  const curricula: string[] = [];

  for (const s of students) {
    if (!s || typeof s !== 'object') continue;
    if (s.id_mahasiswa || s.id_registrasi_mahasiswa) feederSyncedStudents++;
    if (s.registered) registeredStudents++;
    if (typeof s.nisn === 'string' && s.nisn.trim().length > 0) nisnStudents++;

    statuses.push(cleanLabel(s.status_name ?? s.status?.name));
    cohorts.push(cleanLabel(s.academic_year_name ?? s.academic_year?.name));
    selectionTypes.push(cleanLabel(s.selection_type_name ?? s.selection_type?.name));
    registrationTypes.push(cleanLabel(s.registration_name ?? s.registration?.name));
    curricula.push(cleanLabel(s.curriculum_name ?? s.curriculum?.name));
  }

  const byCohort = countMap(cohorts).sort((a, b) => {
    if (a.name === UNKNOWN_KEY) return 1;
    if (b.name === UNKNOWN_KEY) return -1;
    return a.name.localeCompare(b.name);
  });

  return {
    totalStudents: Math.max(totalFromPagination, students.length),
    fetchedStudents: students.length,
    feederSyncedStudents,
    registeredStudents,
    nisnStudents,
    byStatus: countMap(statuses),
    byCohort,
    bySelectionType: countMap(selectionTypes),
    byRegistrationType: countMap(registrationTypes),
    byCurriculum: countMap(curricula),
  };
}

const AGE_BUCKETS = ['< 19', '19–21', '22–24', '25–29', '30–39', '40+'] as const;

function bucketAge(age: number): (typeof AGE_BUCKETS)[number] {
  if (age < 19) return '< 19';
  if (age <= 21) return '19–21';
  if (age <= 24) return '22–24';
  if (age <= 29) return '25–29';
  if (age <= 39) return '30–39';
  return '40+';
}

/**
 * Summarises fetched `person/master/individual/{id}` detail records into rich demographic
 * distributions (marital status, religion, gender, age, education, occupation, income,
 * provinces, special flags, cross-tabs, and field completeness).
 */
export function summarizeIndividualDemographics(
  records: { detail: Raw; cohort: string }[],
  totalStudents: number,
  now = new Date(),
) {
  const marital: string[] = [];
  const religion: string[] = [];
  const gender: string[] = [];
  const ageClass: string[] = [];
  const education: string[] = [];
  const occupation: string[] = [];
  const profession: string[] = [];
  const income: string[] = [];
  const idType: string[] = [];
  const provinces: string[] = [];

  const maritalGenderPairs: { category: string; series: string }[] = [];
  const maritalCohortPairs: { category: string; series: string }[] = [];
  const religionGenderPairs: { category: string; series: string }[] = [];

  const ages: number[] = [];
  const ageBucketCounts = new Map<string, number>(AGE_BUCKETS.map((b) => [b, 0]));

  let specialNeed = 0;
  let kipKps = 0;
  let deceased = 0;

  const knownCounts: Record<CompletenessKey, number> = {
    gender: 0,
    religion: 0,
    maritalStatus: 0,
    birthDate: 0,
    education: 0,
    occupation: 0,
    income: 0,
    identificationType: 0,
  };

  for (const { detail, cohort } of records) {
    if (!detail || typeof detail !== 'object') continue;
    const ind = (detail.individual ?? detail) as Raw;

    const g = cleanLabel(detail.gender?.name ?? ind.gender?.name ?? detail.gender_name);
    const r = cleanLabel(detail.religion?.name ?? ind.religion?.name ?? detail.religion_name);
    const ms = cleanLabel(detail.marital_status?.name ?? ind.marital_status?.name ?? detail.marital_status_name);
    const ac = cleanLabel(detail.age_classification?.name ?? ind.age_classification?.name);
    const ed = cleanLabel(detail.education?.name ?? ind.education?.name);
    const occ = cleanLabel(detail.occupation?.name ?? ind.occupation?.name);
    const prof = cleanLabel(detail.profession?.name ?? ind.profession?.name ?? detail.profession_name);
    const inc = cleanLabel(detail.income?.name ?? ind.income?.name);
    const idt = cleanLabel(detail.identification_type?.name ?? ind.identification_type?.name);
    const coh = cleanLabel(cohort);

    gender.push(g);
    religion.push(r);
    marital.push(ms);
    ageClass.push(ac);
    education.push(ed);
    occupation.push(occ);
    profession.push(prof);
    income.push(inc);
    idType.push(idt);

    if (g !== UNKNOWN_KEY) knownCounts.gender++;
    if (r !== UNKNOWN_KEY) knownCounts.religion++;
    if (ms !== UNKNOWN_KEY) knownCounts.maritalStatus++;
    if (ed !== UNKNOWN_KEY) knownCounts.education++;
    if (occ !== UNKNOWN_KEY) knownCounts.occupation++;
    if (inc !== UNKNOWN_KEY) knownCounts.income++;
    if (idt !== UNKNOWN_KEY) knownCounts.identificationType++;

    if (ms !== UNKNOWN_KEY && g !== UNKNOWN_KEY) maritalGenderPairs.push({ category: ms, series: g });
    if (ms !== UNKNOWN_KEY && coh !== UNKNOWN_KEY) maritalCohortPairs.push({ category: coh, series: ms });
    if (r !== UNKNOWN_KEY && g !== UNKNOWN_KEY) religionGenderPairs.push({ category: r, series: g });

    const age = computeAgeYears(ind.birth_date, now);
    if (age !== null) {
      knownCounts.birthDate++;
      ages.push(age);
      const b = bucketAge(age);
      ageBucketCounts.set(b, (ageBucketCounts.get(b) ?? 0) + 1);
    }

    if (ind.is_special_need) specialNeed++;
    if (ind.is_social_protection_card_recipient) kipKps++;
    if (ind.is_deceased) deceased++;

    const residences = Array.isArray(detail.residences) ? (detail.residences as Raw[]) : [];
    const prov = cleanLabel(residences[0]?.province_name ?? residences[0]?.province?.name);
    if (prov !== UNKNOWN_KEY) provinces.push(prov);
  }

  ages.sort((a, b) => a - b);
  const ageBuckets: Slice[] = AGE_BUCKETS.map((name) => ({ name, value: ageBucketCounts.get(name) ?? 0 }));
  const hasAnyAge = ages.length > 0;

  const sampleSize = records.length;
  const completenessOrder: CompletenessKey[] = [
    'gender',
    'religion',
    'maritalStatus',
    'birthDate',
    'education',
    'occupation',
    'income',
    'identificationType',
  ];
  const completenessItems: CompletenessItem[] = sampleSize > 0
    ? completenessOrder
        .map((key) => ({
          key,
          known: knownCounts[key],
          total: sampleSize,
          pct: round1((knownCounts[key] / sampleSize) * 100),
        }))
        .sort((a, b) => a.pct - b.pct || a.key.localeCompare(b.key))
    : [];
  const overallPct = completenessItems.length > 0
    ? round1(completenessItems.reduce((s, i) => s + i.pct, 0) / completenessItems.length)
    : 0;

  return {
    demographicSample: {
      sampled: sampleSize,
      total: Math.max(totalStudents, sampleSize),
      isSampled: totalStudents > sampleSize && sampleSize > 0,
    },
    maritalStatus: countMap(marital),
    maritalStatusByGender: buildCrossTab(maritalGenderPairs, { sortCategories: 'count', maxCategories: 8 }),
    maritalStatusByCohort: buildCrossTab(maritalCohortPairs, { sortCategories: 'alpha', maxCategories: 10 }),
    religion: countMap(religion),
    religionByGender: buildCrossTab(religionGenderPairs, { sortCategories: 'count', maxCategories: 8 }),
    gender: countMap(gender),
    age: {
      buckets: hasAnyAge ? ageBuckets : [],
      average: hasAnyAge ? round1(ages.reduce((s, a) => s + a, 0) / ages.length) : null,
      median: hasAnyAge ? round1(medianOf(ages) as number) : null,
      min: hasAnyAge ? ages[0] : null,
      max: hasAnyAge ? ages[ages.length - 1] : null,
      knownCount: ages.length,
    },
    ageClassification: countMap(ageClass),
    education: countMap(education),
    occupation: countMap(occupation),
    profession: countMap(profession),
    income: countMap(income),
    identificationType: countMap(idType),
    residenceProvince: countMap(provinces),
    flags: { specialNeed, kipKps, deceased },
    completeness: { items: completenessItems, overallPct },
  };
}

export type IndividualDemographicsSummary = ReturnType<typeof summarizeIndividualDemographics>;

const SKS_BUCKETS = ['< 12 SKS', '12–17 SKS', '18–20 SKS', '21–24 SKS', '> 24 SKS'] as const;

function bucketSks(sks: number): (typeof SKS_BUCKETS)[number] {
  if (sks < 12) return '< 12 SKS';
  if (sks <= 17) return '12–17 SKS';
  if (sks <= 20) return '18–20 SKS';
  if (sks <= 24) return '21–24 SKS';
  return '> 24 SKS';
}

/** Summarises student semester activities: IPK tiers, IPS vs IPK trend, SKS load, activity status & financing. */
export function summarizeStudentActivities(activities: Raw[]): {
  activityStatus: Slice[];
  financing: Slice[];
  gpa: GpaSummary;
} {
  const statusList: string[] = [];
  const financeList: string[] = [];
  // Keep latest/best record per student (by academic year name, else last seen) for IPK tiering.
  const latestByStudent = new Map<string, { year: string; ipk: number; grandSks: number }>();
  const semSksValues: number[] = [];
  const sksBucketCounts = new Map<string, number>(SKS_BUCKETS.map((b) => [b, 0]));

  const byYear = new Map<string, { ipsSum: number; ipsN: number; ipkSum: number; ipkN: number }>();

  for (const a of activities) {
    if (!a || typeof a !== 'object') continue;
    statusList.push(cleanLabel(a.status_name ?? a.status?.name));
    const fin = cleanLabel(a.finance_name ?? a.finance?.name);
    if (fin !== UNKNOWN_KEY) financeList.push(fin);

    const ipk = num(a.grand_cumulative_index);
    const ips = num(a.cumulative_index);
    const semSks = num(a.total_credit);
    const grandSks = num(a.grand_total_credit);
    const yearRaw = String(a.academic_year_name ?? a.academic_year?.name ?? a.unit_activity?.name ?? '').trim();
    const yearKey = yearRaw || UNKNOWN_KEY;

    if (semSks > 0 && semSks <= 40) {
      semSksValues.push(semSks);
      const b = bucketSks(semSks);
      sksBucketCounts.set(b, (sksBucketCounts.get(b) ?? 0) + 1);
    }

    const sid = String(a.student_id ?? a.id ?? '');
    if (sid && ipk > 0 && ipk <= 4.01) {
      const prev = latestByStudent.get(sid);
      if (!prev || yearKey.localeCompare(prev.year) >= 0) {
        latestByStudent.set(sid, { year: yearKey, ipk, grandSks });
      }
    }

    if (yearKey !== UNKNOWN_KEY && (ips > 0 || ipk > 0)) {
      const acc = byYear.get(yearKey) ?? { ipsSum: 0, ipsN: 0, ipkSum: 0, ipkN: 0 };
      if (ips > 0 && ips <= 4.01) {
        acc.ipsSum += ips;
        acc.ipsN++;
      }
      if (ipk > 0 && ipk <= 4.01) {
        acc.ipkSum += ipk;
        acc.ipkN++;
      }
      byYear.set(yearKey, acc);
    }
  }

  const ipks = [...latestByStudent.values()].map((x) => x.ipk).sort((a, b) => a - b);
  const grandSksList = [...latestByStudent.values()].map((x) => x.grandSks).filter((v) => v > 0);
  const counts: Record<GpaTierKey, number> = { cumLaude: 0, veryGood: 0, good: 0, fair: 0, atRisk: 0 };
  for (const g of ipks) {
    if (g >= 3.5) counts.cumLaude++;
    else if (g >= 3.0) counts.veryGood++;
    else if (g >= 2.5) counts.good++;
    else if (g >= 2.0) counts.fair++;
    else counts.atRisk++;
  }

  const tiers: GpaTierItem[] = (['cumLaude', 'veryGood', 'good', 'fair', 'atRisk'] as GpaTierKey[])
    .map((key) => ({ key, value: counts[key] }))
    .filter((t) => t.value > 0);

  const yearsSorted = [...byYear.keys()].sort().slice(-12);
  const ipsVsIpkTrend: LineData | null = yearsSorted.length >= 2
    ? {
        categories: yearsSorted,
        series: [
          {
            name: 'IPS',
            values: yearsSorted.map((y) => {
              const row = byYear.get(y)!;
              return row.ipsN > 0 ? round2(row.ipsSum / row.ipsN) : 0;
            }),
          },
          {
            name: 'IPK',
            values: yearsSorted.map((y) => {
              const row = byYear.get(y)!;
              return row.ipkN > 0 ? round2(row.ipkSum / row.ipkN) : 0;
            }),
          },
        ],
      }
    : null;

  const n = ipks.length;
  return {
    activityStatus: countMap(statusList),
    financing: countMap(financeList),
    gpa: {
      tiers,
      meanIpk: n > 0 ? round2(ipks.reduce((s, v) => s + v, 0) / n) : null,
      medianIpk: n > 0 ? round2(medianOf(ipks) as number) : null,
      minIpk: n > 0 ? round2(ipks[0]) : null,
      maxIpk: n > 0 ? round2(ipks[n - 1]) : null,
      cumLaudePct: n > 0 ? round1((counts.cumLaude / n) * 100) : null,
      atRiskPct: n > 0 ? round1(((counts.fair + counts.atRisk) / n) * 100) : null,
      recordedStudents: n,
      meanSemesterSks: semSksValues.length > 0 ? round1(semSksValues.reduce((s, v) => s + v, 0) / semSksValues.length) : null,
      meanCumulativeSks: grandSksList.length > 0 ? round1(grandSksList.reduce((s, v) => s + v, 0) / grandSksList.length) : null,
      sksBuckets: semSksValues.length > 0 ? SKS_BUCKETS.map((name) => ({ name, value: sksBucketCounts.get(name) ?? 0 })) : [],
      ipsVsIpkTrend,
    },
  };
}

/** Summarises unit courses: SKS weight distribution, credit type mix, documentation readiness, Feeder sync. */
export function summarizeCourses(courses: Raw[]): CourseQualitySummary {
  let totalCredits = 0;
  let lecture = 0;
  let practice = 0;
  let fieldPractice = 0;
  let simulation = 0;

  let syllabus = 0;
  let material = 0;
  let hasPractice = 0;
  let dictation = 0;
  let unitFlag = 0;
  let feederSynced = 0;

  const weightOrder = ['1 SKS', '2 SKS', '3 SKS', '4 SKS', '5+ SKS'] as const;
  const weightCounts = new Map<string, number>(weightOrder.map((w) => [w, 0]));

  for (const c of courses) {
    if (!c || typeof c !== 'object') continue;
    const lec = Math.max(0, num(c.lecture_credit));
    const pra = Math.max(0, num(c.practice_credit));
    const fld = Math.max(0, num(c.field_practice_credit));
    const sim = Math.max(0, num(c.simulation_credit));
    const tot = Math.max(0, num(c.total_credit)) || lec + pra + fld + sim;

    totalCredits += tot;
    lecture += lec;
    practice += pra;
    fieldPractice += fld;
    simulation += sim;

    if (tot > 0) {
      const rounded = Math.round(tot);
      const bucket = rounded <= 1 ? '1 SKS' : rounded === 2 ? '2 SKS' : rounded === 3 ? '3 SKS' : rounded === 4 ? '4 SKS' : '5+ SKS';
      weightCounts.set(bucket, (weightCounts.get(bucket) ?? 0) + 1);
    }

    if (c.has_syllabus) syllabus++;
    if (c.has_material) material++;
    if (c.has_practice) hasPractice++;
    if (c.has_dictation) dictation++;
    if (c.has_unit) unitFlag++;
    if (c.feeder_course_id) feederSynced++;
  }

  const n = courses.length;
  const pct = (count: number) => (n > 0 ? round1((count / n) * 100) : 0);

  const creditMix = (
    [
      { key: 'lecture', value: round1(lecture) },
      { key: 'practice', value: round1(practice) },
      { key: 'fieldPractice', value: round1(fieldPractice) },
      { key: 'simulation', value: round1(simulation) },
    ] as { key: CreditMixKey; value: number }[]
  ).filter((item) => item.value > 0);

  const readiness: { key: ReadinessKey; pct: number; count: number }[] = n > 0
    ? [
        { key: 'syllabus', count: syllabus, pct: pct(syllabus) },
        { key: 'material', count: material, pct: pct(material) },
        { key: 'practice', count: hasPractice, pct: pct(hasPractice) },
        { key: 'dictation', count: dictation, pct: pct(dictation) },
        { key: 'unit', count: unitFlag, pct: pct(unitFlag) },
        { key: 'feeder', count: feederSynced, pct: pct(feederSynced) },
      ]
    : [];

  return {
    totalCourses: n,
    totalCredits: round1(totalCredits),
    avgCreditsPerCourse: n > 0 ? round1(totalCredits / n) : null,
    byCreditWeight: weightOrder.map((name) => ({ name, value: weightCounts.get(name) ?? 0 })).filter((s) => s.value > 0),
    creditMix,
    readiness,
    feederSynced,
    feederSyncPct: pct(feederSynced),
  };
}

/** Summarises unit semester campaigns and teaching classes (admission funnel + grade lock state). */
export function summarizeOperations(campaigns: Raw[], teaches: Raw[]): OperationsSummary {
  let target = 0;
  let candidates = 0;
  let passed = 0;
  let enrolled = 0;
  let transfer = 0;

  for (const a of campaigns) {
    if (!a || typeof a !== 'object') continue;
    target += Math.max(0, num(a.student_target));
    candidates += Math.max(0, num(a.candidate));
    passed += Math.max(0, num(a.candidate_pass));
    enrolled += Math.max(0, num(a.became_student));
    transfer += Math.max(0, num(a.transfer));
  }

  let lockedClasses = 0;
  let openClasses = 0;
  let totalClassEnrolled = 0;
  for (const t of teaches) {
    if (!t || typeof t !== 'object') continue;
    if (t.is_lock) lockedClasses++;
    else openClasses++;
    totalClassEnrolled += Math.max(0, num(t.total_member ?? t.student_count ?? t.members_count));
  }

  const hasFunnel = target + candidates + passed + enrolled + transfer > 0;
  return {
    totalCampaigns: campaigns.length,
    totalClasses: teaches.length,
    lockedClasses,
    openClasses,
    totalClassEnrolled,
    funnel: hasFunnel ? { target, candidates, passed, enrolled, transfer } : null,
  };
}

/** Summarises unit homebase lecturers by contract type and status. */
export function summarizeHomebases(homebases: Raw[]): LecturerSummary {
  const seen = new Set<string>();
  const contracts: string[] = [];
  const statuses: string[] = [];

  for (const h of homebases) {
    if (!h || typeof h !== 'object') continue;
    const lid = String(h.lecturer_id ?? h.lecturer?.id ?? h.id ?? '');
    if (lid && seen.has(lid)) continue;
    if (lid) seen.add(lid);

    contracts.push(cleanLabel(h.contract_name ?? h.contract?.name ?? h.lecturer?.contract?.name));
    statuses.push(cleanLabel(h.status_name ?? h.status?.name ?? h.lecturer?.status?.name));
  }

  return {
    homebaseCount: seen.size || homebases.length,
    byContract: countMap(contracts),
    byStatus: countMap(statuses),
  };
}

/**
 * Combines the unit's full-census period series (status, gender, religion, GPA) into
 * structured cohort rows for the interactive academic-year breakdown table.
 */
export function buildCohortRows(
  statusLine: LineData | null,
  genderLine: LineData | null,
  religionLine: LineData | null,
  gpaLine: LineData | null,
): CohortRow[] {
  const cats = new Set<string>();
  for (const l of [statusLine, genderLine, religionLine, gpaLine]) {
    if (l) for (const c of l.categories) cats.add(c);
  }
  const ordered = [...cats].sort();
  if (ordered.length === 0) return [];

  const statusTotals = statusLine ? totalsPerCategory(statusLine) : [];
  const genderTotals = genderLine ? totalsPerCategory(genderLine) : [];

  const rows: CohortRow[] = [];
  let prevTotal: number | null = null;
  let prevGpa: number | null = null;

  for (const code of ordered) {
    const si = statusLine?.categories.indexOf(code) ?? -1;
    const gi = genderLine?.categories.indexOf(code) ?? -1;
    const ri = religionLine?.categories.indexOf(code) ?? -1;
    const gpi = gpaLine?.categories.indexOf(code) ?? -1;

    const total = si >= 0 ? (statusTotals[si] ?? 0) : gi >= 0 ? (genderTotals[gi] ?? 0) : 0;
    const rawGpa = gpi >= 0 ? (gpaLine?.series[0]?.values[gpi] ?? 0) : 0;
    const gpa = rawGpa > 0 ? round2(rawGpa) : null;

    if (total <= 0 && gpa === null) continue;

    let topStatus: { name: string; count: number } | null = null;
    if (statusLine && si >= 0) {
      for (const s of statusLine.series) {
        const v = s.values[si] ?? 0;
        if (v > 0 && (!topStatus || v > topStatus.count)) topStatus = { name: s.name, count: v };
      }
    }

    const genders: { name: string; count: number }[] = [];
    if (genderLine && gi >= 0) {
      for (const s of genderLine.series) {
        const v = s.values[gi] ?? 0;
        if (v > 0) genders.push({ name: s.name, count: v });
      }
      genders.sort((a, b) => b.count - a.count || a.name.localeCompare(b.name));
    }

    let topReligion: { name: string; count: number } | null = null;
    if (religionLine && ri >= 0) {
      for (const s of religionLine.series) {
        const v = s.values[ri] ?? 0;
        if (v > 0 && (!topReligion || v > topReligion.count)) topReligion = { name: s.name, count: v };
      }
    }

    const yoyPct = prevTotal !== null && prevTotal > 0 && total > 0 ? round1(((total - prevTotal) / prevTotal) * 100) : null;
    const gpaDiff = prevGpa !== null && gpa !== null ? round2(gpa - prevGpa) : null;

    rows.push({
      code,
      label: periodLabel(code),
      total,
      yoyPct,
      topStatus,
      genders,
      topReligion,
      gpa,
      gpaDiff,
    });

    if (total > 0) prevTotal = total;
    if (gpa !== null) prevGpa = gpa;
  }

  return rows;
}

// ---- ChartSpec Builders ---------------------------------------------------------------------

/** Ordered vertical bar chart for student age groups. */
export function ageDistributionSpec(buckets: Slice[], label: string, format: (n: number) => string): ChartSpec | null {
  if (!buckets.some((b) => b.value > 0)) return null;
  return {
    kind: 'bar',
    labels: buckets.map((b) => b.name),
    datasets: [{ label, data: buckets.map((b) => b.value), color: '#6366f1' }],
    noLegend: true,
    format,
  };
}

/** Grouped or stacked bar chart for cross-tabulated demographic series (e.g. Marital Status × Gender). */
export function crossTabSpec(
  line: LineData | null,
  format: (n: number) => string,
  opts: { stacked?: boolean; formatCategory?: (c: string) => string } = {},
): ChartSpec | null {
  if (!line || line.categories.length === 0) return null;
  const used = line.series.filter((s) => s.values.some((v) => v > 0));
  if (used.length === 0) return null;
  return {
    kind: 'bar',
    stacked: opts.stacked ?? false,
    labels: line.categories.map((c) => (opts.formatCategory ? opts.formatCategory(c) : c)),
    datasets: used.map((s) => ({ label: s.name, data: s.values })),
    noLegend: used.length === 1,
    format,
  };
}

/** Horizontal 0..100% bar chart for demographic data completeness or course documentation readiness. */
export function percentageBarsSpec(items: Slice[], label: string, color = '#0d9488'): ChartSpec | null {
  if (items.length === 0) return null;
  return {
    kind: 'bar',
    horizontal: true,
    labels: items.map((i) => i.name),
    datasets: [{ label, data: items.map((i) => i.value), color }],
    yMin: 0,
    yMax: 100,
    precision: 0,
    noLegend: true,
    format: (n) => `${n}%`,
  };
}

/** Dual-line chart comparing Semester GPA (IPS) vs Cumulative GPA (IPK) across academic years. */
export function ipsVsIpkSpec(
  trend: LineData | null,
  ipsLabel: string,
  ipkLabel: string,
  formatGpa: (n: number) => string,
): ChartSpec | null {
  if (!trend || trend.categories.length < 2) return null;
  const ips = trend.series[0]?.values ?? [];
  const ipk = trend.series[1]?.values ?? [];
  if (!ips.some((v) => v > 0) && !ipk.some((v) => v > 0)) return null;
  return {
    kind: 'line',
    labels: trend.categories.map(periodLabel),
    datasets: [
      { label: ipsLabel, data: ips.map((v) => (v > 0 ? v : null)), color: '#0ea5e9', fill: false },
      { label: ipkLabel, data: ipk.map((v) => (v > 0 ? v : null)), color: '#0d9488', fill: false },
    ],
    yMin: 0,
    yMax: 4,
    precision: 2,
    format: formatGpa,
  };
}

/** Vertical bar chart for semester SKS credit load buckets. */
export function sksLoadSpec(buckets: Slice[], label: string, format: (n: number) => string): ChartSpec | null {
  if (!buckets.some((b) => b.value > 0)) return null;
  return {
    kind: 'bar',
    labels: buckets.map((b) => b.name),
    datasets: [{ label, data: buckets.map((b) => b.value), color: '#0ea5e9' }],
    noLegend: true,
    format,
  };
}

/** Horizontal bar chart for the unit's admission funnel across semester campaigns. */
export function admissionFunnelSpec(
  funnel: NonNullable<OperationsSummary['funnel']>,
  labels: { target: string; candidates: string; passed: string; enrolled: string; transfer: string },
  format: (n: number) => string,
): ChartSpec | null {
  const rows = [
    { name: labels.target, value: funnel.target },
    { name: labels.candidates, value: funnel.candidates },
    { name: labels.passed, value: funnel.passed },
    { name: labels.enrolled, value: funnel.enrolled },
    { name: labels.transfer, value: funnel.transfer },
  ].filter((r) => r.value > 0);
  if (rows.length === 0) return null;
  return {
    kind: 'bar',
    horizontal: true,
    labels: rows.map((r) => r.name),
    datasets: [{ label: labels.enrolled, data: rows.map((r) => r.value), color: '#6366f1' }],
    noLegend: true,
    format,
  };
}
