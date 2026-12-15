import { For, Show, createMemo, createSignal } from 'solid-js';

import { formatDate, formatNumber, t } from '../../i18n';
import {
  deltaOf,
  nonZero,
  periodLabel,
  totalsPerCategory,
  trimTrailingEmpty,
  withData,
  withOthers,
  withShare,
} from '../../lib/analytics';
import { seriesSpec, slicesSpec } from '../../lib/chart-specs';
import { colorOf } from '../../lib/chartjs';
import { enrollmentVsGpaSpec, isIdealLecturerStudentRatio, seriesTotals, yoyGrowthSpec } from '../../lib/institution-analytics';
import { statusTone } from '../../lib/status-tone';
import {
  admissionFunnelSpec,
  ageDistributionSpec,
  buildCohortRows,
  crossTabSpec,
  ipsVsIpkSpec,
  isUnknownLabel,
  localizeLine,
  localizeSlices,
  percentageBarsSpec,
  sksLoadSpec,
  type CompletenessKey,
  type CreditMixKey,
  type GpaTierKey,
  type ReadinessKey,
  type UnitDeepAnalytics,
} from '../../lib/unit-analytics';
import { lineFromOption, rowsFromDataset, slicesFromOption, type LineData, type Slice } from '../../lib/unit-dashboard';
import ChartJs from '../chart/ChartJs';
import { ChartCard, RankCard, TrendCard } from '../chart/ChartPanels';
import Kpi from '../chart/Kpi';
import { Badge } from '../ui/badge';
import { Skeleton } from '../ui/skeleton';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../ui/table';

const card = 'rounded-xs border border-card-line bg-card shadow-2xs';

const dec = (n: number) => formatNumber(n, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const dec1 = (n: number) => formatNumber(n, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const intFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 0 });

const gpaClass = (g: number) =>
  g >= 3.5
    ? 'text-emerald-600 dark:text-emerald-400'
    : g >= 3
      ? 'text-amber-600 dark:text-amber-400'
      : 'text-red-600 dark:text-red-400';

const ratioClass = (r: number) =>
  isIdealLecturerStudentRatio(r)
    ? 'text-emerald-600 dark:text-emerald-400'
    : 'text-red-600 dark:text-red-400';

export const UNIT_NAV_LINKS = [
  { href: '#overview', label: 'cd.navOverview' },
  { href: '#trends', label: 'cd.navTrends' },
  { href: '#demographics', label: 'cd.navDemographics' },
  { href: '#performance', label: 'cd.navPerformance' },
  { href: '#cohorts', label: 'cd.navCohorts' },
  { href: '#curriculum', label: 'cd.navCurriculum' },
  { href: '#lecturers', label: 'cd.navLecturers' },
] as const;

export function Stat(props: { label: string; value: string; caption?: string; valueClass?: string }) {
  return (
    <div class={`${card} min-w-0 p-4`}>
      <p class="truncate text-xs font-medium uppercase text-muted-foreground-1">{props.label}</p>
      <p class={['mt-1 text-2xl font-semibold tabular-nums', props.valueClass ?? 'text-foreground']}>{props.value}</p>
      <Show when={props.caption}>
        <p class="mt-1 truncate text-xs text-muted-foreground-1">{props.caption}</p>
      </Show>
    </div>
  );
}

function Field(props: { label: string; value?: string | null }) {
  return (
    <div class="py-2.5 sm:grid sm:grid-cols-3 sm:gap-4">
      <dt class="text-sm text-muted-foreground-1">{props.label}</dt>
      <dd class="mt-1 text-sm text-foreground sm:col-span-2 sm:mt-0">{props.value || '-'}</dd>
    </div>
  );
}

export function Panel(props: { title: string; wide?: boolean; children: any }) {
  return (
    <section class={`${card} min-w-0 p-5 ${props.wide ? 'lg:col-span-2' : ''}`}>
      <h2 class="mb-3 font-semibold text-foreground">{props.title}</h2>
      {props.children}
    </section>
  );
}

function SectionHeader(props: { id: string; title: string; description?: string; right?: any }) {
  return (
    <div id={props.id} class="flex scroll-mt-20 flex-wrap items-end justify-between gap-3 border-b border-card-divider pb-2">
      <div>
        <h2 class="text-lg font-semibold text-foreground">{props.title}</h2>
        <Show when={props.description}>
          <p class="text-xs text-muted-foreground-1">{props.description}</p>
        </Show>
      </div>
      <Show when={props.right}>{props.right}</Show>
    </div>
  );
}

function InsightCard(props: { label: string; title: string; metric: string; caption?: string; metricClass?: string }) {
  return (
    <div class={`${card} min-w-0 p-4`}>
      <p class="truncate text-[11px] font-medium uppercase tracking-wide text-muted-foreground-1">{props.label}</p>
      <p class="mt-1 truncate text-sm font-semibold text-foreground" title={props.title}>{props.title}</p>
      <div class="mt-1.5 flex flex-wrap items-baseline justify-between gap-x-2">
        <span class={['text-lg font-semibold tabular-nums', props.metricClass ?? 'text-primary']}>{props.metric}</span>
        <Show when={props.caption}>
          <span class="truncate text-xs text-muted-foreground-1">{props.caption}</span>
        </Show>
      </div>
    </div>
  );
}

/**
 * Doughnut chart paired with an exact count + percentage share breakdown list.
 * Ideal for focal demographic distributions (Religion, Marital Status, IPK Tiers).
 */
function BreakdownCard(props: {
  title: string;
  hint?: string;
  items: Slice[];
  wide?: boolean;
  limit?: number;
}) {
  const displaySlices = createMemo(() => withOthers(props.items, props.limit ?? 7, t('cd.others')));
  const rows = createMemo(() => withShare(props.items));
  const maxVal = createMemo(() => Math.max(1, ...props.items.map((i) => i.value)));

  return (
    <Show when={props.items.length > 0}>
      <ChartCard title={props.title} hint={props.hint} wide={props.wide}>
        <div class="grid grid-cols-1 items-center gap-5 md:grid-cols-2">
          <ChartJs
            ariaLabel={props.title}
            height={230}
            spec={slicesSpec(displaySlices(), 'doughnut', { label: props.title, format: intFmt })}
          />
          <div class="max-h-60 overflow-y-auto">
            <table class="w-full text-xs">
              <thead>
                <tr class="border-b border-card-divider text-muted-foreground-1">
                  <th class="pb-1.5 text-start font-medium">{t('cd.colCategory')}</th>
                  <th class="pb-1.5 text-end font-medium">{t('cd.colCount')}</th>
                  <th class="pb-1.5 text-end font-medium">{t('cd.colShare')}</th>
                </tr>
              </thead>
              <tbody class="divide-y divide-card-divider">
                <For each={rows()}>
                  {(row, idx) => (
                    <tr>
                      <td class="py-1.5 pe-2">
                        <div class="flex items-center gap-2">
                          <span
                            class="inline-block size-2 shrink-0 rounded-full"
                            style={{ background: colorOf(idx()) }}
                          />
                          <span class="truncate font-medium text-foreground" title={row.name}>{row.name}</span>
                        </div>
                        <div class="mt-1 h-1 w-full overflow-hidden rounded-full bg-surface">
                          <div
                            class="h-full rounded-full"
                            style={{
                              width: `${Math.min(100, Math.round((row.value / maxVal()) * 100))}%`,
                              background: colorOf(idx()),
                            }}
                          />
                        </div>
                      </td>
                      <td class="py-1.5 text-end font-semibold tabular-nums text-foreground">{intFmt(row.value)}</td>
                      <td class="py-1.5 ps-2 text-end tabular-nums text-muted-foreground-1">{dec1(row.pct)}%</td>
                    </tr>
                  )}
                </For>
              </tbody>
            </table>
          </div>
        </div>
      </ChartCard>
    </Show>
  );
}

/** Stacked-bar or line toggleable period trend card. */
function ToggleTrendCard(props: { title: string; hint?: string; line: LineData | null; wide?: boolean }) {
  const [mode, setMode] = createSignal<'bar' | 'line'>('bar');
  return (
    <Show when={props.line}>
      {(l) => (
        <section class={['min-w-0 rounded-xs border border-card-line bg-card p-5 shadow-2xs', { 'lg:col-span-2': props.wide }]}>
          <div class="flex flex-wrap items-start justify-between gap-2">
            <div>
              <h2 class="font-semibold text-foreground">{props.title}</h2>
              <Show when={props.hint}>
                <p class="mt-0.5 text-xs text-muted-foreground-1">{props.hint}</p>
              </Show>
            </div>
            <div class="inline-flex rounded-xs border border-layer-line bg-surface p-0.5 text-[11px]">
              <button
                type="button"
                onClick={() => setMode('bar')}
                class={[
                  'rounded-xs px-2 py-0.5 font-medium transition-colors',
                  mode() === 'bar' ? 'bg-card text-foreground shadow-2xs' : 'text-muted-foreground-1 hover:text-foreground',
                ]}
              >
                {t('cd.viewStackedBar')}
              </button>
              <button
                type="button"
                onClick={() => setMode('line')}
                class={[
                  'rounded-xs px-2 py-0.5 font-medium transition-colors',
                  mode() === 'line' ? 'bg-card text-foreground shadow-2xs' : 'text-muted-foreground-1 hover:text-foreground',
                ]}
              >
                {t('cd.viewLine')}
              </button>
            </div>
          </div>
          <div class="mt-3">
            <ChartJs
              ariaLabel={props.title}
              spec={seriesSpec(l(), mode(), {
                stacked: mode() === 'bar',
                precision: 0,
                format: intFmt,
              })}
            />
          </div>
        </section>
      )}
    </Show>
  );
}

function DeepSkeleton(props: { count?: number }) {
  return (
    <div class="space-y-3" aria-busy="true">
      <p class="text-xs text-muted-foreground-1">{t('cd.loadingDeepAnalytics')}</p>
      <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <For each={Array.from({ length: props.count ?? 4 })}>
          {() => (
            <div class={`${card} space-y-4 p-5`}>
              <Skeleton class="h-4 w-48" />
              <Skeleton class="h-52 w-full" />
            </div>
          )}
        </For>
      </div>
    </div>
  );
}

const COMPLETENESS_LABELS: Record<CompletenessKey, string> = {
  gender: 'cd.attrGender',
  religion: 'cd.attrReligion',
  maritalStatus: 'cd.attrMaritalStatus',
  birthDate: 'cd.attrBirthDate',
  education: 'cd.attrEducation',
  occupation: 'cd.attrOccupation',
  income: 'cd.attrIncome',
  identificationType: 'cd.attrIdType',
};

const GPA_TIER_LABELS: Record<GpaTierKey, string> = {
  cumLaude: 'cd.tierCumLaude',
  veryGood: 'cd.tierVeryGood',
  good: 'cd.tierGood',
  fair: 'cd.tierFair',
  atRisk: 'cd.tierAtRisk',
};

const CREDIT_MIX_LABELS: Record<CreditMixKey, string> = {
  lecture: 'cd.creditLecture',
  practice: 'cd.creditPractice',
  fieldPractice: 'cd.creditField',
  simulation: 'cd.creditSimulation',
};

const READINESS_LABELS: Record<ReadinessKey, string> = {
  syllabus: 'cd.readySyllabus',
  material: 'cd.readyMaterial',
  practice: 'cd.readyPractice',
  dictation: 'cd.readyDictation',
  unit: 'cd.readyUnit',
  feeder: 'cd.readyFeeder',
};

type CohortSortKey = 'year-desc' | 'year-asc' | 'students-desc' | 'gpa-desc';

/**
 * In-depth study-program (unit) analytical dashboard:
 * Executive KPIs & insight cards, multi-period enrollment & GPA combo trends,
 * full student demographics (religion, marital status, gender, age, regency/province,
 * education, occupation, income, inclusivity flags, data completeness), academic performance
 * (IPK tiers, IPS vs IPK, SKS load), admission pathways & interactive cohort breakdown,
 * curriculum/course quality readiness, lecturer composition, and unit staff/identity.
 */
export default function UnitAnalytics(props: {
  unit: Record<string, any>;
  deep?: UnitDeepAnalytics | null;
  deepLoading?: boolean;
  hideIdentity?: boolean;
  activeStudents?: number;
  homebaseLecturers?: number;
}) {
  const u = () => props.unit;
  const deep = () => props.deep ?? null;

  // Core period series from the unit dashboard endpoint (full census)
  const statusLine = createMemo(() => withData(trimTrailingEmpty(lineFromOption(u().student_academic_year_chart))));
  const genderLine = createMemo(() => withData(trimTrailingEmpty(lineFromOption(u().registered_student_academic_year_chart))));
  const religionLine = createMemo(() => withData(trimTrailingEmpty(lineFromOption(u().student_religion_distribution))));
  const gpaLine = createMemo(() => withData(trimTrailingEmpty(lineFromOption(u().average_gpa_trend))));

  // Core distributions from the unit dashboard endpoint
  const courseCategories = createMemo(() => slicesFromOption(u().course_category_distribution));
  const studentRegions = createMemo(() =>
    rowsFromDataset(u().student_regency_distribution || u().student_sub_district_distribution),
  );
  const lecturerGroups = createMemo(() => slicesFromOption(u().lecturer_academic_group_distribution));
  const lecturerRanks = createMemo(() => slicesFromOption(u().lecturer_academic_rank_distribution));
  const staffList = createMemo(() => (Array.isArray(u().staffes) ? (u().staffes as Record<string, any>[]) : []));

  // Headline deltas & totals
  const studentDelta = createMemo(() => deltaOf(nonZero(totalsPerCategory(statusLine()))));
  const registrantDelta = createMemo(() => deltaOf(nonZero(totalsPerCategory(genderLine()))));
  const gpaDelta = createMemo(() => deltaOf(nonZero(gpaLine()?.series[0]?.values ?? [])));

  const statusTotals = createMemo(() => seriesTotals(statusLine()));
  const totalStudentsCensus = createMemo(() => {
    const fromDeep = deep()?.totalStudents ?? 0;
    const fromStatus = statusTotals().reduce((s, x) => s + x.value, 0);
    return Math.max(fromDeep, fromStatus);
  });

  const activeStudentsCount = createMemo(() => {
    if (props.activeStudents !== undefined) return props.activeStudents;
    const activeFromChart = statusTotals().filter((x) => statusTone(x.name) === 'green');
    if (activeFromChart.length > 0) return activeFromChart.reduce((s, x) => s + x.value, 0);
    const activeFromDeep = (deep()?.students.byStatus ?? []).filter((x) => statusTone(x.name) === 'green');
    if (activeFromDeep.length > 0) return activeFromDeep.reduce((s, x) => s + x.value, 0);
    return totalStudentsCensus();
  });

  const lecturerCount = createMemo(() => {
    if (props.homebaseLecturers !== undefined) return props.homebaseLecturers;
    const d = deep();
    if (d) return d.lecturers.homebaseCount;
    return lecturerGroups().reduce((s, x) => s + x.value, 0);
  });

  const studentLecturerRatio = createMemo(() => {
    const l = lecturerCount();
    const s = activeStudentsCount();
    return l > 0 && s > 0 ? Math.round((s / l) * 10) / 10 : null;
  });

  const totalCourses = createMemo(() => Number(u().matakuliah?.total_matakuliah) || deep()?.courses.totalCourses || 0);
  const totalCredits = createMemo(() => Number(u().matakuliah?.total_credit) || deep()?.courses.totalCredits || 0);
  const avgCreditsPerCourse = createMemo(() =>
    totalCourses() > 0 ? Math.round((totalCredits() / totalCourses()) * 10) / 10 : null,
  );

  // Overall Religion slices: prefer full-census sums from student_religion_distribution; fall back to deep analytics
  const religionSlices = createMemo<Slice[]>(() => {
    const fromLine = seriesTotals(religionLine());
    if (fromLine.length > 0) return fromLine;
    return localizeSlices(deep()?.religion ?? [], t('cd.unknownLabel'));
  });

  // Overall Gender slices: prefer full-census sums from registered_student_academic_year_chart; fall back to deep
  const genderSlices = createMemo<Slice[]>(() => {
    const fromLine = seriesTotals(genderLine());
    if (fromLine.length > 0) return fromLine;
    return localizeSlices(deep()?.gender ?? [], t('cd.unknownLabel'));
  });

  // Deep demographic slices (localised)
  const maritalSlices = createMemo(() => localizeSlices(deep()?.maritalStatus ?? [], t('cd.unknownLabel')));
  const knownMaritalSlices = createMemo(() => localizeSlices(deep()?.maritalStatus ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const ageClassSlices = createMemo(() => localizeSlices(deep()?.ageClassification ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const educationSlices = createMemo(() => localizeSlices(deep()?.education ?? [], t('cd.unknownLabel')));
  const occupationSlices = createMemo(() => localizeSlices(deep()?.occupation ?? [], t('cd.unknownLabel')));
  const professionSlices = createMemo(() => localizeSlices(deep()?.profession ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const incomeSlices = createMemo(() => localizeSlices(deep()?.income ?? [], t('cd.unknownLabel')));
  const idTypeSlices = createMemo(() => localizeSlices(deep()?.identificationType ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const provinceSlices = createMemo(() => localizeSlices(deep()?.residenceProvince ?? [], t('cd.unknownLabel'), { dropUnknown: true }));

  // Cross-tab specs
  const religionByGenderSpec = createMemo(() =>
    crossTabSpec(localizeLine(deep()?.religionByGender ?? null, t('cd.unknownLabel')), intFmt),
  );
  const maritalByGenderSpec = createMemo(() =>
    crossTabSpec(localizeLine(deep()?.maritalStatusByGender ?? null, t('cd.unknownLabel')), intFmt),
  );
  const maritalByCohortSpec = createMemo(() =>
    crossTabSpec(localizeLine(deep()?.maritalStatusByCohort ?? null, t('cd.unknownLabel')), intFmt, {
      stacked: true,
      formatCategory: periodLabel,
    }),
  );

  // Age & completeness specs
  const ageSpec = createMemo(() =>
    ageDistributionSpec(deep()?.age.buckets ?? [], t('cd.kpiStudents'), intFmt),
  );
  const completenessSpec = createMemo(() => {
    const items = (deep()?.completeness.items ?? []).map((i) => ({
      name: t(COMPLETENESS_LABELS[i.key]),
      value: i.pct,
    }));
    return percentageBarsSpec(items, t('cd.demographicCompleteness'), '#0d9488');
  });

  // Trend combo specs
  const enrollmentGpaChart = createMemo(() =>
    enrollmentVsGpaSpec(statusLine(), gpaLine(), t('cd.kpiStudents'), t('cd.kpiAverageGpa'), intFmt, dec),
  );
  const growthChart = createMemo(() => yoyGrowthSpec(statusLine(), t('cd.yoyGrowth')));

  // Performance specs
  const gpaTierSlices = createMemo<Slice[]>(() =>
    (deep()?.gpa.tiers ?? []).map((item) => ({ name: t(GPA_TIER_LABELS[item.key]), value: item.value })),
  );
  const ipsIpkChart = createMemo(() =>
    ipsVsIpkSpec(deep()?.gpa.ipsVsIpkTrend ?? null, 'IPS', 'IPK', dec),
  );
  const sksChart = createMemo(() =>
    sksLoadSpec(deep()?.gpa.sksBuckets ?? [], t('cd.kpiStudents'), intFmt),
  );
  const activityStatusSlices = createMemo(() => localizeSlices(deep()?.activityStatus ?? [], t('cd.unknownLabel')));
  const financingSlices = createMemo(() => localizeSlices(deep()?.financing ?? [], t('cd.unknownLabel'), { dropUnknown: true }));

  // Admission & Pathways slices
  const statusOverallSlices = createMemo(() => {
    if (statusTotals().length > 0) return statusTotals();
    return localizeSlices(deep()?.byStatus ?? [], t('cd.unknownLabel'));
  });
  const selectionSlices = createMemo(() => localizeSlices(deep()?.bySelectionType ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const registrationSlices = createMemo(() => localizeSlices(deep()?.byRegistrationType ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const curriculumAdoptionSlices = createMemo(() => localizeSlices(deep()?.byCurriculum ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const funnelChart = createMemo(() => {
    const f = deep()?.operations.funnel;
    return f
      ? admissionFunnelSpec(
          f,
          {
            target: t('cd.fStudentTarget'),
            candidates: t('cd.fCandidates'),
            passed: t('cd.fCandidatesPass'),
            enrolled: t('cd.fBecameStudent'),
            transfer: t('cd.fTransfer'),
          },
          intFmt,
        )
      : null;
  });

  // Curriculum & Course quality specs
  const creditMixSlices = createMemo<Slice[]>(() =>
    (deep()?.courses.creditMix ?? []).map((m) => ({ name: t(CREDIT_MIX_LABELS[m.key]), value: m.value })),
  );
  const courseReadinessSpec = createMemo(() => {
    const items = (deep()?.courses.readiness ?? []).map((r) => ({
      name: t(READINESS_LABELS[r.key]),
      value: r.pct,
    }));
    return percentageBarsSpec(items, t('cd.courseReadinessTitle'), '#6366f1');
  });

  // Lecturer & operations slices
  const contractSlices = createMemo(() => localizeSlices(deep()?.lecturers.byContract ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const lecturerStatusSlices = createMemo(() => localizeSlices(deep()?.lecturers.byStatus ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const classLockSlices = createMemo<Slice[]>(() => {
    const ops = deep()?.operations;
    if (!ops || ops.totalClasses === 0) return [];
    return [
      { name: t('cd.lockedClasses'), value: ops.lockedClasses },
      { name: t('cd.openClasses'), value: ops.openClasses },
    ].filter((s) => s.value > 0);
  });

  // Executive Insight Cards (4 cards)
  const dominantReligion = createMemo(() => {
    const known = religionSlices().filter((r) => !isUnknownLabel(r.name));
    const total = religionSlices().reduce((s, r) => s + r.value, 0);
    if (known.length === 0 || total <= 0) return null;
    return { name: known[0].name, count: known[0].value, pct: (known[0].value / total) * 100 };
  });

  const dominantMarital = createMemo(() => {
    const list = knownMaritalSlices().length > 0 ? knownMaritalSlices() : maritalSlices();
    const total = maritalSlices().reduce((s, r) => s + r.value, 0);
    if (list.length === 0 || total <= 0) return null;
    return { name: list[0].name, count: list[0].value, pct: (list[0].value / total) * 100 };
  });

  const genderHighlight = createMemo(() => {
    const list = genderSlices().filter((g) => !isUnknownLabel(g.name));
    const total = list.reduce((s, g) => s + g.value, 0);
    if (list.length === 0 || total <= 0) return null;
    const top = list[0];
    const second = list[1];
    return {
      title: second ? `${top.name} / ${second.name}` : top.name,
      metric: second ? `${dec1((top.value / total) * 100)}% / ${dec1((second.value / total) * 100)}%` : `${dec1((top.value / total) * 100)}%`,
      caption: `${intFmt(top.value)}${second ? ` / ${intFmt(second.value)}` : ''}`,
    };
  });

  const topRegion = createMemo(() => {
    const list = studentRegions();
    const total = list.reduce((s, r) => s + r.value, 0);
    if (list.length === 0 || total <= 0) return null;
    return { name: list[0].name, count: list[0].value, pct: (list[0].value / total) * 100 };
  });

  // Interactive Academic Year Cohort Breakdown Table
  const [cohortSearch, setCohortSearch] = createSignal('');
  const [cohortSort, setCohortSort] = createSignal<CohortSortKey>('year-desc');
  const cohortRows = createMemo(() => buildCohortRows(statusLine(), genderLine(), religionLine(), gpaLine()));
  const filteredCohorts = createMemo(() => {
    const q = cohortSearch().toLowerCase().trim();
    const key = cohortSort();
    const list = q
      ? cohortRows().filter(
          (r) =>
            r.label.toLowerCase().includes(q) ||
            r.code.toLowerCase().includes(q) ||
            (r.topReligion?.name.toLowerCase().includes(q) ?? false) ||
            (r.topStatus?.name.toLowerCase().includes(q) ?? false),
        )
      : cohortRows();
    return [...list].sort((a, b) => {
      switch (key) {
        case 'year-asc':
          return a.code.localeCompare(b.code);
        case 'students-desc':
          return b.total - a.total || b.code.localeCompare(a.code);
        case 'gpa-desc':
          return (b.gpa ?? -1) - (a.gpa ?? -1) || b.code.localeCompare(a.code);
        default:
          return b.code.localeCompare(a.code);
      }
    });
  });
  const maxCohortStudents = createMemo(() => Math.max(1, ...filteredCohorts().map((r) => r.total)));

  // Coverage helpers for special flags panel
  const pctOf = (n: number, total: number) => (total > 0 ? dec1((n / total) * 100) : '0.0');

  const hasPerformanceData = createMemo(
    () =>
      gpaTierSlices().length > 0 ||
      ipsIpkChart() !== null ||
      sksChart() !== null ||
      activityStatusSlices().length > 0 ||
      financingSlices().length > 0,
  );

  const hasCohortSection = createMemo(
    () =>
      statusOverallSlices().length > 0 ||
      selectionSlices().length > 0 ||
      registrationSlices().length > 0 ||
      curriculumAdoptionSlices().length > 0 ||
      funnelChart() !== null ||
      cohortRows().length > 0,
  );

  const hasCurriculumSection = createMemo(
    () =>
      courseCategories().length > 0 ||
      (deep()?.courses.byCreditWeight.length ?? 0) > 0 ||
      creditMixSlices().length > 0 ||
      courseReadinessSpec() !== null,
  );

  return (
    <div class="space-y-8">
      {/* 1. Executive Overview */}
      <section id="overview" class="scroll-mt-20 space-y-4">
        <div class="grid grid-cols-2 gap-4 md:grid-cols-4">
          <Kpi
            label={t('cd.kpiTotalStudents')}
            value={intFmt(totalStudentsCensus())}
            caption={
              deep() && deep()!.fetchedStudents > 0
                ? t('cd.feederSyncedCaption', {
                    synced: intFmt(deep()!.feederSyncedStudents),
                    pct: pctOf(deep()!.feederSyncedStudents, deep()!.fetchedStudents),
                  })
                : statusLine()
                  ? periodLabel(statusLine()!.categories.at(-1))
                  : undefined
            }
            delta={studentDelta()}
          />
          <Show
            when={registrantDelta()}
            fallback={<Stat label={t('cd.kpiNewStudents')} value="-" />}
          >
            {(d) => (
              <Kpi
                label={t('cd.kpiNewStudents')}
                value={intFmt(d().latest)}
                caption={periodLabel(genderLine()?.categories.at(-1))}
                delta={d()}
              />
            )}
          </Show>
          <Show
            when={gpaDelta()}
            fallback={
              <Kpi
                label={t('cd.kpiAverageGpa')}
                value={deep()?.gpa.meanIpk != null ? dec(deep()!.gpa.meanIpk as number) : '-'}
                caption={
                  deep()?.gpa.cumLaudePct != null && deep()?.gpa.medianIpk != null
                    ? t('cd.cumLaudeCaption', {
                        pct: dec1(deep()!.gpa.cumLaudePct as number),
                        median: dec(deep()!.gpa.medianIpk as number),
                      })
                    : undefined
                }
              />
            }
          >
            {(d) => (
              <Kpi
                label={t('cd.kpiAverageGpa')}
                value={dec(d().latest)}
                caption={
                  deep()?.gpa.cumLaudePct != null && deep()?.gpa.medianIpk != null
                    ? t('cd.cumLaudeCaption', {
                        pct: dec1(deep()!.gpa.cumLaudePct as number),
                        median: dec(deep()!.gpa.medianIpk as number),
                      })
                    : periodLabel(gpaLine()?.categories.at(-1))
                }
                delta={d()}
                decimals={2}
              />
            )}
          </Show>
          <Kpi
            label={t('cd.kpiLecturers')}
            value={intFmt(lecturerCount())}
            caption={studentLecturerRatio() !== null ? t('cd.ratioCaption', { ratio: dec1(studentLecturerRatio() as number) }) : undefined}
          />
          <Stat
            label={t('cd.totalCourses')}
            value={intFmt(totalCourses())}
            caption={
              avgCreditsPerCourse() !== null
                ? t('cd.avgSksCaption', { credits: intFmt(totalCredits()), avg: dec1(avgCreditsPerCourse() as number) })
                : `${intFmt(totalCredits())} SKS`
            }
          />
          <Stat
            label={t('cd.totalCurriculum')}
            value={intFmt(Number(u().total_curriculum) || 0)}
            caption={t('cd.curriculaStaffCaption', {
              curricula: intFmt(Number(u().total_curriculum) || 0),
              staff: intFmt(staffList().length),
            })}
          />
          <Show
            when={deep()?.operations.totalClasses}
            fallback={<Stat label={t('cd.totalCreditsSKS')} value={intFmt(totalCredits())} />}
          >
            <Stat
              label={t('cd.kpiTeachingClasses')}
              value={intFmt(deep()!.operations.totalClasses)}
              caption={t('cd.lockedOpenCaption', {
                locked: intFmt(deep()!.operations.lockedClasses),
                open: intFmt(deep()!.operations.openClasses),
              })}
            />
          </Show>
          <Show
            when={deep()?.age.median != null}
            fallback={
              <Stat
                label={t('cd.kpiDataQuality')}
                value={deep() && deep()!.completeness.items.length > 0 ? `${dec1(deep()!.completeness.overallPct)}%` : '-'}
                caption={
                  deep() && deep()!.demographicSample.sampled > 0
                    ? t('cd.ofCount', { count: intFmt(deep()!.demographicSample.sampled), total: intFmt(deep()!.demographicSample.total) })
                    : undefined
                }
              />
            }
          >
            <Stat
              label={t('cd.kpiMedianAge')}
              value={t('cd.yearsUnit', { n: dec1(deep()!.age.median as number) })}
              caption={t('cd.ageRangeCaption', {
                avg: dec1(deep()!.age.average as number),
                min: intFmt(deep()!.age.min as number),
                max: intFmt(deep()!.age.max as number),
              })}
            />
          </Show>
        </div>

        {/* Executive Demographic & Academic Highlight Cards */}
        <Show when={dominantReligion() || dominantMarital() || genderHighlight() || topRegion() || deep()?.gpa.cumLaudePct != null}>
          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <Show when={dominantReligion()}>
              {(item) => (
                <InsightCard
                  label={t('cd.insightDominantReligion')}
                  title={item().name}
                  metric={`${dec1(item().pct)}%`}
                  caption={intFmt(item().count)}
                />
              )}
            </Show>
            <Show when={dominantMarital()}>
              {(item) => (
                <InsightCard
                  label={t('cd.insightMaritalStatus')}
                  title={item().name}
                  metric={`${dec1(item().pct)}%`}
                  caption={intFmt(item().count)}
                  metricClass="text-sky-600 dark:text-sky-400"
                />
              )}
            </Show>
            <Show when={genderHighlight()}>
              {(item) => (
                <InsightCard
                  label={t('cd.insightGenderBalance')}
                  title={item().title}
                  metric={item().metric}
                  caption={item().caption}
                  metricClass="text-teal-600 dark:text-teal-400"
                />
              )}
            </Show>
            <Show
              when={deep()?.gpa.cumLaudePct != null && deep()?.gpa.meanIpk != null}
              fallback={
                <Show when={topRegion()}>
                  {(item) => (
                    <InsightCard
                      label={t('cd.insightTopRegion')}
                      title={item().name}
                      metric={`${dec1(item().pct)}%`}
                      caption={intFmt(item().count)}
                      metricClass="text-amber-600 dark:text-amber-400"
                    />
                  )}
                </Show>
              }
            >
              <InsightCard
                label={t('cd.insightAcademicExcellence')}
                title={`${t('cd.tierCumLaude')}`}
                metric={`${dec1(deep()!.gpa.cumLaudePct as number)}%`}
                caption={`IPK ${dec(deep()!.gpa.meanIpk as number)}`}
                metricClass={gpaClass(deep()!.gpa.meanIpk as number)}
              />
            </Show>
          </div>
        </Show>
      </section>

      {/* 2. Enrollment & GPA Trends */}
      <Show when={statusLine() || genderLine() || gpaLine()}>
        <section class="space-y-4">
          <SectionHeader id="trends" title={t('cd.secTrends')} description={t('cd.secTrendsDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <Show when={enrollmentGpaChart()}>
              {(spec) => (
                <ChartCard title={t('cd.enrollmentVsGpa')} hint={t('cd.enrollmentVsGpaHint')} wide>
                  <ChartJs ariaLabel={t('cd.enrollmentVsGpa')} height={280} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <ToggleTrendCard title={t('cd.studentTrendByAcademicYear')} line={statusLine()} />
            <ToggleTrendCard title={t('cd.registeredStudentByGenderTrend')} line={genderLine()} />
            <Show when={growthChart()}>
              {(spec) => (
                <ChartCard title={t('cd.yoyGrowth')} hint={t('cd.yoyGrowthHint')}>
                  <ChartJs ariaLabel={t('cd.yoyGrowth')} height={260} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <TrendCard
              title={t('cd.averageGPAIPKTrend')}
              line={gpaLine()}
              kind="line"
              yMax={4}
              decimals={2}
              wide={!growthChart()}
            />
          </div>
        </section>
      </Show>

      {/* 3. Student Demographics & Socioeconomic Profile */}
      <section class="space-y-4">
        <SectionHeader
          id="demographics"
          title={t('cd.secDemographics')}
          description={t('cd.secDemographicsDesc')}
          right={
            <Show when={deep() && deep()!.demographicSample.sampled > 0}>
              <Badge variant={deep()!.demographicSample.isSampled ? 'secondary' : 'success'}>
                {deep()!.demographicSample.isSampled
                  ? t('cd.sampleBadge', {
                      sampled: intFmt(deep()!.demographicSample.sampled),
                      total: intFmt(deep()!.demographicSample.total),
                    })
                  : t('cd.censusBadge', { total: intFmt(deep()!.demographicSample.total) })}
              </Badge>
            </Show>
          }
        />

        {/* Religion & Marital Status Focal Grid */}
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <BreakdownCard
            title={t('cd.religionOverall')}
            hint={t('cd.religionOverallHint')}
            items={religionSlices()}
            wide
          />
          <ToggleTrendCard
            title={t('cd.studentDistributionByReligion')}
            hint={t('cd.religionTrendHint')}
            line={religionLine()}
            wide={!religionByGenderSpec()}
          />
          <Show when={religionByGenderSpec()}>
            {(spec) => (
              <ChartCard title={t('cd.religionByGender')} hint={t('cd.religionByGenderHint')}>
                <ChartJs ariaLabel={t('cd.religionByGender')} height={260} spec={spec()} />
              </ChartCard>
            )}
          </Show>

          <Show when={props.deepLoading && !deep()}>
            <div class="lg:col-span-2">
              <DeepSkeleton count={4} />
            </div>
          </Show>

          <BreakdownCard
            title={t('cd.maritalStatusDist')}
            hint={t('cd.maritalStatusHint')}
            items={maritalSlices()}
            wide
          />
          <Show when={maritalByGenderSpec()}>
            {(spec) => (
              <ChartCard title={t('cd.maritalByGender')} hint={t('cd.maritalByGenderHint')}>
                <ChartJs ariaLabel={t('cd.maritalByGender')} height={260} spec={spec()} />
              </ChartCard>
            )}
          </Show>
          <Show when={maritalByCohortSpec()}>
            {(spec) => (
              <ChartCard title={t('cd.maritalByCohort')} hint={t('cd.maritalByCohortHint')}>
                <ChartJs ariaLabel={t('cd.maritalByCohort')} height={260} spec={spec()} />
              </ChartCard>
            )}
          </Show>

          {/* Gender, Age & Geographic Origin */}
          <BreakdownCard
            title={t('cd.genderComposition')}
            hint={t('cd.genderCompositionHint')}
            items={genderSlices()}
          />
          <Show when={ageSpec()}>
            {(spec) => (
              <ChartCard
                title={t('cd.ageDistribution')}
                hint={
                  deep()?.age.average != null && deep()?.age.median != null
                    ? t('cd.ageDistributionHint', {
                        avg: dec1(deep()!.age.average as number),
                        median: dec1(deep()!.age.median as number),
                      })
                    : undefined
                }
              >
                <ChartJs ariaLabel={t('cd.ageDistribution')} height={250} spec={spec()} />
              </ChartCard>
            )}
          </Show>
          <Show when={studentRegions().length > 0}>
            <ChartCard title={t('cd.studentDistributionByRegion')} wide>
              <ChartJs
                ariaLabel={t('cd.studentDistributionByRegion')}
                height={Math.min(460, Math.max(240, 60 + Math.min(studentRegions().length, 15) * 28))}
                spec={slicesSpec(studentRegions(), 'bar', { limit: 15, label: t('cd.kpiStudents'), format: intFmt })}
              />
            </ChartCard>
          </Show>
          <RankCard title={t('cd.residenceProvince')} items={provinceSlices()} kind="bar" limit={12} />
          <RankCard title={t('cd.ageClassification')} items={withOthers(ageClassSlices(), 7, t('cd.others'))} />

          {/* Socioeconomic Background */}
          <RankCard title={t('cd.priorEducation')} items={withOthers(educationSlices(), 7, t('cd.others'))} />
          <RankCard title={t('cd.studentOccupation')} items={occupationSlices()} kind="bar" limit={12} />
          <RankCard title={t('cd.studentProfession')} items={professionSlices()} kind="bar" limit={12} />
          <RankCard title={t('cd.incomeBracket')} items={incomeSlices()} kind="bar" limit={10} />
          <RankCard title={t('cd.identificationType')} items={withOthers(idTypeSlices(), 6, t('cd.others'))} />

          {/* Social Protection, Inclusivity & Data Coverage */}
          <Show when={deep() && (deep()!.demographicSample.sampled > 0 || deep()!.fetchedStudents > 0)}>
            <ChartCard title={t('cd.specialFlagsTitle')} wide={!completenessSpec()}>
              <div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
                <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                  <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagKipKps')}</p>
                  <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">{intFmt(deep()!.flags.kipKps)}</p>
                  <p class="text-xs text-muted-foreground-1">
                    {pctOf(deep()!.flags.kipKps, deep()!.demographicSample.sampled)}%
                  </p>
                </div>
                <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                  <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagSpecialNeed')}</p>
                  <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">{intFmt(deep()!.flags.specialNeed)}</p>
                  <p class="text-xs text-muted-foreground-1">
                    {pctOf(deep()!.flags.specialNeed, deep()!.demographicSample.sampled)}%
                  </p>
                </div>
                <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                  <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagDeceased')}</p>
                  <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">{intFmt(deep()!.flags.deceased)}</p>
                  <p class="text-xs text-muted-foreground-1">
                    {pctOf(deep()!.flags.deceased, deep()!.demographicSample.sampled)}%
                  </p>
                </div>
                <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                  <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagFeederSynced')}</p>
                  <p class="mt-1 text-xl font-semibold tabular-nums text-emerald-600 dark:text-emerald-400">
                    {pctOf(deep()!.feederSyncedStudents, deep()!.fetchedStudents)}%
                  </p>
                  <p class="text-xs text-muted-foreground-1">
                    {t('cd.ofCount', { count: intFmt(deep()!.feederSyncedStudents), total: intFmt(deep()!.fetchedStudents) })}
                  </p>
                </div>
                <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                  <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagNisn')}</p>
                  <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">
                    {pctOf(deep()!.nisnStudents, deep()!.fetchedStudents)}%
                  </p>
                  <p class="text-xs text-muted-foreground-1">
                    {t('cd.ofCount', { count: intFmt(deep()!.nisnStudents), total: intFmt(deep()!.fetchedStudents) })}
                  </p>
                </div>
                <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                  <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagRegistered')}</p>
                  <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">
                    {pctOf(deep()!.registeredStudents, deep()!.fetchedStudents)}%
                  </p>
                  <p class="text-xs text-muted-foreground-1">
                    {t('cd.ofCount', { count: intFmt(deep()!.registeredStudents), total: intFmt(deep()!.fetchedStudents) })}
                  </p>
                </div>
              </div>
            </ChartCard>
          </Show>

          <Show when={completenessSpec()}>
            {(spec) => (
              <ChartCard
                title={t('cd.demographicCompleteness')}
                hint={t('cd.demographicCompletenessHint', { pct: dec1(deep()!.completeness.overallPct) })}
              >
                <ChartJs
                  ariaLabel={t('cd.demographicCompleteness')}
                  height={Math.min(340, Math.max(220, 60 + spec().labels.length * 28))}
                  spec={spec()}
                />
              </ChartCard>
            )}
          </Show>
        </div>
      </section>

      {/* 4. Academic Performance & Credit Load */}
      <Show when={hasPerformanceData()}>
        <section class="space-y-4">
          <SectionHeader id="performance" title={t('cd.secPerformance')} description={t('cd.secPerformanceDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <BreakdownCard
              title={t('cd.gpaTiersTitle')}
              hint={
                deep()?.gpa.meanIpk != null && deep()?.gpa.medianIpk != null
                  ? t('cd.gpaTiersHint', {
                      count: intFmt(deep()!.gpa.recordedStudents),
                      mean: dec(deep()!.gpa.meanIpk as number),
                      median: dec(deep()!.gpa.medianIpk as number),
                      risk: dec1(deep()!.gpa.atRiskPct ?? 0),
                    })
                  : undefined
              }
              items={gpaTierSlices()}
              wide
            />
            <Show when={ipsIpkChart()}>
              {(spec) => (
                <ChartCard title={t('cd.ipsVsIpkTitle')} hint={t('cd.ipsVsIpkHint')} wide>
                  <ChartJs ariaLabel={t('cd.ipsVsIpkTitle')} height={260} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <Show when={sksChart()}>
              {(spec) => (
                <ChartCard
                  title={t('cd.sksLoadTitle')}
                  hint={
                    deep()?.gpa.meanSemesterSks != null
                      ? t('cd.sksLoadHint', { mean: dec1(deep()!.gpa.meanSemesterSks as number) })
                      : undefined
                  }
                >
                  <ChartJs ariaLabel={t('cd.sksLoadTitle')} height={250} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <RankCard title={t('cd.activityStatusTitle')} items={withOthers(activityStatusSlices(), 7, t('cd.others'))} />
            <RankCard title={t('cd.financingTitle')} items={withOthers(financingSlices(), 7, t('cd.others'))} />
          </div>
        </section>
      </Show>

      {/* 5. Admission, Pathways & Interactive Cohort Breakdown */}
      <Show when={hasCohortSection()}>
        <section class="space-y-4">
          <SectionHeader id="cohorts" title={t('cd.secCohorts')} description={t('cd.secCohortsDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <RankCard title={t('cd.statusOverallTitle')} items={withOthers(statusOverallSlices(), 7, t('cd.others'))} />
            <RankCard title={t('cd.selectionTypeTitle')} items={withOthers(selectionSlices(), 7, t('cd.others'))} />
            <RankCard title={t('cd.registrationTypeTitle')} items={withOthers(registrationSlices(), 7, t('cd.others'))} />
            <RankCard title={t('cd.curriculumAdoptionTitle')} items={curriculumAdoptionSlices()} kind="bar" limit={10} />
            <Show when={funnelChart()}>
              {(spec) => (
                <ChartCard
                  title={t('cd.admissionFunnelTitle')}
                  hint={t('cd.admissionFunnelHint', { campaigns: intFmt(deep()!.operations.totalCampaigns) })}
                  wide
                >
                  <ChartJs ariaLabel={t('cd.admissionFunnelTitle')} height={240} spec={spec()} />
                </ChartCard>
              )}
            </Show>
          </div>

          {/* Interactive Academic Year Cohort Table */}
          <Show when={cohortRows().length > 0}>
            <div class="space-y-3 pt-2">
              <div class="flex flex-wrap items-end justify-between gap-3">
                <div>
                  <h3 class="text-base font-semibold text-foreground">{t('cd.cohortTableTitle')}</h3>
                  <p class="text-xs text-muted-foreground-1">{t('cd.cohortTableDesc')}</p>
                </div>
                <div class="flex flex-wrap items-center gap-2">
                  <input
                    type="search"
                    value={cohortSearch()}
                    onInput={(e) => setCohortSearch(e.currentTarget.value)}
                    placeholder={t('cd.searchCohort')}
                    aria-label={t('cd.searchCohort')}
                    class="h-9 min-w-40 rounded-xs border border-layer-line bg-layer px-3 text-sm text-foreground focus:outline-hidden"
                  />
                  <select
                    value={cohortSort()}
                    onChange={(e) => setCohortSort(e.currentTarget.value as CohortSortKey)}
                    aria-label={t('cd.colCohort')}
                    class="h-9 rounded-xs border border-layer-line bg-layer px-2.5 text-xs text-foreground focus:outline-hidden"
                  >
                    <option value="year-desc">{t('cd.sortYearDesc')}</option>
                    <option value="year-asc">{t('cd.sortYearAsc')}</option>
                    <option value="students-desc">{t('cd.sortStudentsDesc')}</option>
                    <option value="gpa-desc">{t('cd.sortGpaDesc')}</option>
                  </select>
                </div>
              </div>

              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>{t('cd.colCohort')}</TableHead>
                    <TableHead class="text-end">{t('cd.colTotal')}</TableHead>
                    <TableHead class="text-end">{t('cd.colGrowth')}</TableHead>
                    <TableHead>{t('cd.colTopStatus')}</TableHead>
                    <TableHead>{t('cd.colGenderSplit')}</TableHead>
                    <TableHead>{t('cd.colTopReligion')}</TableHead>
                    <TableHead class="text-end">{t('cd.colAvgIpk')}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  <For each={filteredCohorts()}>
                    {(row) => (
                      <TableRow>
                        <TableCell class="font-mono font-medium" label={t('cd.colCohort')}>{row.label}</TableCell>
                        <TableCell class="text-end tabular-nums" label={t('cd.colTotal')}>
                          <div>{intFmt(row.total)}</div>
                          <Show when={row.total > 0}>
                            <div class="mt-1 flex items-center justify-end">
                              <span class="h-1 w-16 overflow-hidden rounded-full bg-surface">
                                <span
                                  class="block h-full rounded-full bg-primary"
                                  style={{ width: `${Math.min(100, Math.round((row.total / maxCohortStudents()) * 100))}%` }}
                                />
                              </span>
                            </div>
                          </Show>
                        </TableCell>
                        <TableCell class="text-end tabular-nums" label={t('cd.colGrowth')}>
                          <Show when={row.yoyPct !== null} fallback="-">
                            <span
                              class={[
                                'font-medium',
                                (row.yoyPct as number) > 0
                                  ? 'text-emerald-600 dark:text-emerald-400'
                                  : (row.yoyPct as number) < 0
                                    ? 'text-red-600 dark:text-red-400'
                                    : 'text-muted-foreground-1',
                              ]}
                            >
                              {(row.yoyPct as number) > 0 ? '+' : ''}{dec1(row.yoyPct as number)}%
                            </span>
                          </Show>
                        </TableCell>
                        <TableCell label={t('cd.colTopStatus')}>
                          <Show when={row.topStatus} fallback="-">
                            {(st) => (
                              <span class="text-xs">
                                <span class="font-medium text-foreground">{st().name}</span>{' '}
                                <span class="text-muted-foreground-1">({intFmt(st().count)})</span>
                              </span>
                            )}
                          </Show>
                        </TableCell>
                        <TableCell label={t('cd.colGenderSplit')}>
                          <Show when={row.genders.length > 0} fallback="-">
                            <div class="flex flex-wrap gap-1.5 text-xs">
                              <For each={row.genders}>
                                {(g) => (
                                  <span class="rounded-xs bg-surface px-1.5 py-0.5 tabular-nums text-foreground">
                                    {g.name}: {intFmt(g.count)}
                                  </span>
                                )}
                              </For>
                            </div>
                          </Show>
                        </TableCell>
                        <TableCell label={t('cd.colTopReligion')}>
                          <Show when={row.topReligion} fallback="-">
                            {(rel) => (
                              <span class="text-xs">
                                <span class="font-medium text-foreground">{rel().name}</span>{' '}
                                <span class="text-muted-foreground-1">({intFmt(rel().count)})</span>
                              </span>
                            )}
                          </Show>
                        </TableCell>
                        <TableCell class="text-end tabular-nums" label={t('cd.colAvgIpk')}>
                          <Show when={row.gpa !== null} fallback="-">
                            <span class={['font-semibold', gpaClass(row.gpa as number)]}>{dec(row.gpa as number)}</span>
                            <Show when={row.gpaDiff !== null && Math.abs(row.gpaDiff as number) >= 0.01}>
                              <span
                                class={[
                                  'ms-1 text-[10px] font-medium',
                                  (row.gpaDiff as number) > 0 ? 'text-emerald-600 dark:text-emerald-400' : 'text-red-600 dark:text-red-400',
                                ]}
                              >
                                {(row.gpaDiff as number) > 0 ? '▲' : '▼'}
                              </span>
                            </Show>
                          </Show>
                        </TableCell>
                      </TableRow>
                    )}
                  </For>
                </TableBody>
              </Table>
            </div>
          </Show>
        </section>
      </Show>

      {/* 6. Curriculum & Course Quality */}
      <Show when={hasCurriculumSection()}>
        <section class="space-y-4">
          <SectionHeader id="curriculum" title={t('cd.secCurriculum')} description={t('cd.secCurriculumDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <RankCard title={t('cd.courseCategoryDistribution')} items={withOthers(courseCategories(), 7, t('cd.others'))} />
            <RankCard title={t('cd.courseCreditMixTitle')} items={creditMixSlices()} />
            <RankCard title={t('cd.courseCreditWeightTitle')} items={deep()?.courses.byCreditWeight ?? []} kind="bar" limit={8} />
            <Show when={courseReadinessSpec()}>
              {(spec) => (
                <ChartCard
                  title={t('cd.courseReadinessTitle')}
                  hint={t('cd.courseReadinessHint', { total: intFmt(deep()!.courses.totalCourses) })}
                >
                  <ChartJs
                    ariaLabel={t('cd.courseReadinessTitle')}
                    height={Math.min(300, Math.max(200, 60 + spec().labels.length * 30))}
                    spec={spec()}
                  />
                </ChartCard>
              )}
            </Show>
          </div>
        </section>
      </Show>

      {/* 7. Lecturers, Operations, Staff & Unit Identity */}
      <section class="space-y-4">
        <SectionHeader id="lecturers" title={t('cd.secLecturers')} description={t('cd.secLecturersDesc')} />
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <RankCard title={t('cd.lecturerAcademicGroup')} items={withOthers(lecturerGroups(), 7, t('cd.others'))} />
          <RankCard title={t('cd.lecturerAcademicRankHomebase')} items={lecturerRanks()} kind="bar" limit={12} />
          <RankCard title={t('cd.lecturerContractTitle')} items={withOthers(contractSlices(), 6, t('cd.others'))} />
          <RankCard title={t('cd.lecturerStatusTitle')} items={withOthers(lecturerStatusSlices(), 6, t('cd.others'))} />
          <RankCard title={t('cd.classLockTitle')} items={classLockSlices()} />
        </div>

        {/* Unit Administrative Staff */}
        <Show when={staffList().length > 0}>
          <ChartCard title={`${t('cd.unitStaffTitle')} (${intFmt(staffList().length)})`}>
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{t('cd.fCode')}</TableHead>
                  <TableHead>{t('cd.fName')}</TableHead>
                  <TableHead>{t('cd.fDecreeNumber')}</TableHead>
                  <TableHead>{t('cd.fStartDate')}</TableHead>
                  <TableHead>{t('cd.fEndDate')}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={staffList()}>
                  {(st) => (
                    <TableRow>
                      <TableCell class="font-mono text-xs" label={t('cd.fCode')}>{st.code || '-'}</TableCell>
                      <TableCell class="font-medium" label={t('cd.fName')}>{st.name || '-'}</TableCell>
                      <TableCell class="text-xs" label={t('cd.fDecreeNumber')}>{st.decree_number || '-'}</TableCell>
                      <TableCell class="text-xs tabular-nums" label={t('cd.fStartDate')}>{st.start_date ? formatDate(st.start_date) : '-'}</TableCell>
                      <TableCell class="text-xs tabular-nums" label={t('cd.fEndDate')}>{st.end_date ? formatDate(st.end_date) : '-'}</TableCell>
                    </TableRow>
                  )}
                </For>
              </TableBody>
            </Table>
          </ChartCard>
        </Show>

        {/* Unit Identity & Metadata */}
        <Show when={!props.hideIdentity}>
          <section class={`${card} px-5 py-3`}>
            <div class="flex flex-wrap items-center justify-between gap-2 border-b border-card-divider pb-3">
              <div>
                <h3 class="font-semibold text-foreground">{t('cd.unitIdentityTitle')}</h3>
                <p class="text-xs text-muted-foreground-1">
                  {t('cd.code2')} <span class="font-mono font-medium text-foreground">{u().code || '-'}</span>
                </p>
              </div>
              <div class="flex flex-wrap items-center gap-2">
                <Show when={studentLecturerRatio() !== null}>
                  <span class={['text-xs font-medium tabular-nums', ratioClass(studentLecturerRatio() as number)]}>
                    {t('cd.ratioCaption', { ratio: dec1(studentLecturerRatio() as number) })}
                  </span>
                </Show>
                <Badge variant={u().feeder_id ? 'success' : 'secondary'}>
                  {t('cd.feederSync')}: {u().feeder_id ? t('cd.synced') : t('cd.notSynced')}
                </Badge>
                <Badge variant={u().is_active ? 'success' : 'secondary'}>
                  {u().is_active ? t('cd.active') : t('cd.inactive')}
                </Badge>
              </div>
            </div>
            <dl class="divide-y divide-card-divider">
              <Field label={t('cd.institution')} value={u().institution?.name} />
              <Field label={t('cd.unitType')} value={u().unit_type?.name} />
              <Field label={t('cd.educationLevel')} value={u().education?.name} />
              <Field label={t('cd.parentUnit')} value={u().parent?.name} />
              <Field label={t('cd.lastSync')} value={u().sync_at ? formatDate(u().sync_at) : null} />
              <Field label={t('cd.createdAt')} value={u().created_at ? formatDate(u().created_at) : null} />
              <Field label={t('cd.updatedAt')} value={u().updated_at ? formatDate(u().updated_at) : null} />
            </dl>
          </section>
        </Show>
      </section>
    </div>
  );
}
