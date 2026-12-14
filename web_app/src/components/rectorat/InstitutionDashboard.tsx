import { useNavigate } from '@solidjs/router';
import { For, Show, createEffect, createMemo, createSignal } from 'solid-js';

import { formatNumber, t } from '../../i18n';
import { deltaOf, nonZero, periodLabel, totalsPerCategory, withOthers } from '../../lib/analytics';
import { slicesSpec } from '../../lib/chart-specs';
import {
  computeExecutiveInsights,
  enrollmentVsGpaSpec,
  facultyStudentsVsGpaSpec,
  gpaTierDistribution,
  groupProgramsByEducation,
  groupProgramsByFaculty,
  programCoursesCreditsSpec,
  programRatioSpec,
  programResourcesSpec,
  programStudentsVsGpaSpec,
  seriesTotals,
  yoyGrowthSpec,
} from '../../lib/institution-analytics';
import type { getInstitutionAnalytics } from '../../lib/institution-data';
import {
  ageDistributionSpec,
  crossTabSpec,
  localizeLine,
  localizeSlices,
  percentageBarsSpec,
  type CompletenessKey,
} from '../../lib/unit-analytics';
import type { InstitutionDemographics } from '../../server/institution';
import ChartJs from '../chart/ChartJs';
import { BreakdownCard, ChartCard, RankCard, TrendCard } from '../chart/ChartPanels';
import Kpi from '../chart/Kpi';
import { Badge } from '../ui/badge';
import { Skeleton } from '../ui/skeleton';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../ui/table';

type Data = Awaited<ReturnType<typeof getInstitutionAnalytics>>;
type Row = Data['programs'][number];
type SortKey = 'students' | 'gpa' | 'ratio' | 'courses' | 'lecturers' | 'name';

const gpaClass = (g: number) =>
  g >= 3.5
    ? 'text-emerald-600 dark:text-emerald-400'
    : g >= 3
      ? 'text-amber-600 dark:text-amber-400'
      : 'text-red-600 dark:text-red-400';

const ratioClass = (r: number) =>
  r <= 30
    ? 'text-emerald-600 dark:text-emerald-400'
    : r <= 45
      ? 'text-amber-600 dark:text-amber-400'
      : 'text-red-600 dark:text-red-400';

const dec = (n: number) => formatNumber(n, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const dec1 = (n: number) => formatNumber(n, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const intFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 0 });
const pctOf = (part: number, total: number) => (total > 0 ? dec1((part / total) * 100) : '0.0');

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

function SectionHeader(props: { id: string; title: string; description?: string; right?: any }) {
  return (
    <div id={props.id} class="flex scroll-mt-20 flex-wrap items-end justify-between gap-3 border-b border-card-divider pb-2">
      <div>
        <h2 class="text-lg font-semibold text-foreground">{props.title}</h2>
        <Show when={props.description}><p class="text-xs text-muted-foreground-1">{props.description}</p></Show>
      </div>
      <Show when={props.right}>{props.right}</Show>
    </div>
  );
}

function InsightCard(props: { label: string; title: string; metric: string; caption?: string; metricClass?: string }) {
  return (
    <div class="min-w-0 rounded-xs border border-card-line bg-card p-4 shadow-2xs">
      <p class="truncate text-[11px] font-medium uppercase tracking-wide text-muted-foreground-1">{props.label}</p>
      <p class="mt-1 truncate text-sm font-semibold text-foreground" title={props.title}>{props.title}</p>
      <div class="mt-1.5 flex flex-wrap items-baseline justify-between gap-x-2">
        <span class={['text-lg font-semibold tabular-nums', props.metricClass ?? 'text-primary']}>{props.metric}</span>
        <Show when={props.caption}><span class="truncate text-xs text-muted-foreground-1">{props.caption}</span></Show>
      </div>
    </div>
  );
}

/**
 * The rectorat's executive analytical dashboard: headline KPIs, executive insights,
 * multi-period enrollment & GPA trends, study program benchmarking, faculty & education level
 * roll-ups, student demographics, lecturer & resource analytics, interactive scorecard, and
 * inline per-program drill-down.
 */
export default function InstitutionDashboard(props: {
  institutionId: string;
  data: Data;
  statuses: { name: string; value: number }[];
  summary?: { units: number | null; activities: number | null; candidates: number | null };
  demographics?: InstitutionDemographics | null;
  demographicsLoading?: boolean;
  query: string;
  selectedId: string;
  /** The selected program's dashboard panel, rendered by the page (it loads separately). Read once only. */
  children?: any;
}) {
  const navigate = useNavigate();
  const d = () => props.data;
  const programs = () => d().programs;
  const href = () => `/rectorat/institution/${encodeURIComponent(props.institutionId)}`;

  // Interactive scorecard filters & sorting (seeded from URL query when present).
  const [searchInput, setSearchInput] = createSignal<string | null>(null);
  const searchTerm = () => searchInput() ?? props.query;
  const [facultyFilter, setFacultyFilter] = createSignal('');
  const [educationFilter, setEducationFilter] = createSignal('');
  const [statusFilter, setStatusFilter] = createSignal<'all' | 'active' | 'inactive'>('all');
  const [sortBy, setSortBy] = createSignal<SortKey>('students');

  createEffect(
    () => props.query,
    () => {
      setSearchInput(null);
    },
  );

  // Period-over-period deltas
  const studentsDelta = createMemo(() => deltaOf(nonZero(totalsPerCategory(d().studentTrend))));
  const registrantsDelta = createMemo(() => deltaOf(nonZero(totalsPerCategory(d().registrantTrend))));
  const gpaDelta = createMemo(() => deltaOf(nonZero(d().gpaTrend?.series[0]?.values ?? [])));
  const lastLabel = (l: { categories: string[] } | null) => periodLabel(l?.categories.at(-1));

  // Rollups & insights
  const insights = createMemo(() => computeExecutiveInsights(programs(), d().totals));
  const faculties = createMemo(() => groupProgramsByFaculty(programs(), t('rt.unassignedFaculty')));
  const educations = createMemo(() => groupProgramsByEducation(programs(), t('rt.unassignedLevel')));
  const hasRealFaculties = createMemo(() => programs().some((p) => p.parent.trim().length > 0));
  const hasRealEducations = createMemo(() => programs().some((p) => p.education.trim().length > 0));

  const ranked = (pick: (p: Row) => number) =>
    programs()
      .map((p) => ({ name: p.name, value: pick(p) }))
      .filter((r) => r.value > 0)
      .sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));

  // Chart specs
  const enrollmentGpaChart = createMemo(() =>
    enrollmentVsGpaSpec(d().studentTrend, d().gpaTrend, t('rt.mahasiswa'), t('rt.ipk2'), formatNumber, dec),
  );
  const growthChart = createMemo(() => yoyGrowthSpec(d().studentTrend, t('rt.enrollmentGrowth')));
  const progComboChart = createMemo(() =>
    programStudentsVsGpaSpec(programs(), t('rt.mahasiswa'), t('rt.ipk2'), formatNumber, dec, 12),
  );
  const ratioChart = createMemo(() => programRatioSpec(programs(), t('rt.ratioShort'), 14));
  const coursesCreditsChart = createMemo(() =>
    programCoursesCreditsSpec(programs(), t('rt.mk'), t('rt.sks'), formatNumber, 12),
  );
  const gpaTiers = createMemo(() =>
    gpaTierDistribution(programs(), {
      cumLaude: t('rt.gpaTierCumLaude'),
      veryGood: t('rt.gpaTierVeryGood'),
      good: t('rt.gpaTierGood'),
      needsAttention: t('rt.gpaTierAttention'),
    }),
  );
  const facultyComboChart = createMemo(() =>
    hasRealFaculties()
      ? facultyStudentsVsGpaSpec(faculties(), t('rt.mahasiswa'), t('rt.ipk2'), formatNumber, dec)
      : null,
  );
  const demo = () => props.demographics ?? null;
  const religionSlices = createMemo(() => {
    const fromLine = seriesTotals(d().religionTrend);
    if (fromLine.length > 0) return fromLine;
    return localizeSlices(demo()?.religion ?? [], t('cd.unknownLabel'));
  });
  const genderSlices = createMemo(() => {
    const fromLine = seriesTotals(d().registrantTrend);
    if (fromLine.length > 0) return fromLine;
    return localizeSlices(demo()?.gender ?? [], t('cd.unknownLabel'));
  });
  const maritalSlices = createMemo(() => localizeSlices(demo()?.maritalStatus ?? [], t('cd.unknownLabel')));
  const ageClassSlices = createMemo(() => localizeSlices(demo()?.ageClassification ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const educationSlices = createMemo(() => localizeSlices(demo()?.education ?? [], t('cd.unknownLabel')));
  const occupationSlices = createMemo(() => localizeSlices(demo()?.occupation ?? [], t('cd.unknownLabel')));
  const professionSlices = createMemo(() => localizeSlices(demo()?.profession ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const incomeSlices = createMemo(() => localizeSlices(demo()?.income ?? [], t('cd.unknownLabel')));
  const idTypeSlices = createMemo(() => localizeSlices(demo()?.identificationType ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const provinceSlices = createMemo(() => localizeSlices(demo()?.residenceProvince ?? [], t('cd.unknownLabel'), { dropUnknown: true }));
  const religionByGenderSpec = createMemo(() =>
    crossTabSpec(localizeLine(demo()?.religionByGender ?? null, t('cd.unknownLabel')), intFmt),
  );
  const maritalByGenderSpec = createMemo(() =>
    crossTabSpec(localizeLine(demo()?.maritalStatusByGender ?? null, t('cd.unknownLabel')), intFmt),
  );
  const maritalByCohortSpec = createMemo(() =>
    crossTabSpec(localizeLine(demo()?.maritalStatusByCohort ?? null, t('cd.unknownLabel')), intFmt, {
      stacked: true,
      formatCategory: periodLabel,
    }),
  );
  const ageSpec = createMemo(() =>
    ageDistributionSpec(demo()?.age.buckets ?? [], t('rt.mahasiswa'), intFmt),
  );
  const completenessSpec = createMemo(() => {
    const items = (demo()?.completeness.items ?? []).map((i) => ({
      name: t(COMPLETENESS_LABELS[i.key]),
      value: i.pct,
    }));
    return percentageBarsSpec(items, t('cd.demographicCompleteness'), '#0d9488');
  });
  const hasDemographicsSection = createMemo(
    () =>
      props.statuses.length > 0 ||
      genderSlices().length > 0 ||
      religionSlices().length > 0 ||
      maritalSlices().length > 0 ||
      d().studentRegions.length > 0 ||
      d().religionTrend !== null ||
      d().courseCategories.length > 0 ||
      Boolean(props.demographicsLoading) ||
      (demo()?.demographicSample.sampled ?? 0) > 0,
  );
  const resourcesChart = createMemo(() =>
    programResourcesSpec(programs(), t('rt.kurikulum'), t('rt.unitStaff'), formatNumber, 12),
  );

  // Filter options for scorecard
  const facultyOptions = createMemo(() =>
    [...new Set(programs().map((p) => p.parent.trim()).filter(Boolean))].sort((a, b) => a.localeCompare(b)),
  );
  const educationOptions = createMemo(() =>
    [...new Set(programs().map((p) => p.education.trim()).filter(Boolean))].sort((a, b) => a.localeCompare(b)),
  );

  const filtered = createMemo(() => {
    const q = searchTerm().toLowerCase().trim();
    const fac = facultyFilter();
    const edu = educationFilter();
    const st = statusFilter();
    const key = sortBy();

    const list = programs().filter((p) => {
      if (q && !p.name.toLowerCase().includes(q) && !p.code.toLowerCase().includes(q) && !p.parent.toLowerCase().includes(q)) {
        return false;
      }
      if (fac && p.parent.trim() !== fac) return false;
      if (edu && p.education.trim() !== edu) return false;
      if (st === 'active' && !p.active) return false;
      if (st === 'inactive' && p.active) return false;
      return true;
    });

    return [...list].sort((a, b) => {
      switch (key) {
        case 'gpa':
          return (b.gpa ?? -1) - (a.gpa ?? -1) || b.students - a.students;
        case 'ratio':
          return (b.studentLecturerRatio ?? -1) - (a.studentLecturerRatio ?? -1) || b.students - a.students;
        case 'courses':
          return b.courses - a.courses || b.credits - a.credits;
        case 'lecturers':
          return b.lecturers - a.lecturers || b.students - a.students;
        case 'name':
          return a.name.localeCompare(b.name);
        default:
          return b.students - a.students || a.name.localeCompare(b.name);
      }
    });
  });

  const loadedPrograms = createMemo(() => programs().filter((p) => p.loaded));
  const displayGpa = () => d().totals.weightedGpa ?? d().totals.gpa;
  const gpaCount = () => programs().filter((p) => p.gpa !== null).length;
  const maxStudentsInView = createMemo(() => Math.max(1, ...filtered().map((p) => p.students)));

  return (
    <div class="space-y-8">
      <Show when={d().failed > 0}>
        <p role="status" class="rounded-xs border border-amber-200 bg-amber-50 p-3 text-xs text-amber-800 dark:border-amber-900 dark:bg-amber-950/40 dark:text-amber-300">
          {t('rt.analyticsPartial', { failed: d().failed, total: d().totals.programs })}
        </p>
      </Show>

      {/* 1. Executive Overview */}
      <section id="overview" class="scroll-mt-20 space-y-4">
        <div class="grid grid-cols-2 gap-4 md:grid-cols-4">
          <Kpi
            label={t('rt.totalProdi')}
            value={formatNumber(d().totals.programs)}
            caption={t('rt.feederSyncedCaption', { active: formatNumber(d().totals.active), synced: formatNumber(d().totals.feederSynced) })}
          />
          <Show
            when={studentsDelta()}
            fallback={<Kpi label={t('rt.totalMahasiswa')} value={formatNumber(d().totals.students)} />}
          >
            {(x) => (
              <Kpi
                label={t('rt.totalMahasiswa')}
                value={formatNumber(d().totals.students)}
                caption={lastLabel(d().studentTrend)}
                delta={x()}
              />
            )}
          </Show>
          <Show
            when={registrantsDelta()}
            fallback={
              <Kpi
                label={t('rt.candidates')}
                value={props.summary?.candidates != null ? formatNumber(props.summary.candidates) : '-'}
              />
            }
          >
            {(x) => (
              <Kpi
                label={t('cd.kpiNewStudents')}
                value={formatNumber(x().latest)}
                caption={lastLabel(d().registrantTrend)}
                delta={x()}
              />
            )}
          </Show>
          <Kpi
            label={t('rt.rataRataIPK')}
            value={displayGpa() === null ? '-' : dec(displayGpa() as number)}
            caption={gpaDelta() ? lastLabel(d().gpaTrend) : gpaCount() > 0 ? t('rt.weightedGpaCaption', { count: gpaCount() }) : undefined}
            delta={gpaDelta()}
            decimals={2}
          />
          <Kpi
            label={t('cd.kpiLecturers')}
            value={formatNumber(d().totals.lecturers)}
            caption={d().totals.studentLecturerRatio !== null ? `${t('rt.ratioShort')} 1 : ${dec1(d().totals.studentLecturerRatio as number)}` : undefined}
          />
          <Kpi
            label={t('rt.totalMatakuliah')}
            value={formatNumber(d().totals.courses)}
            caption={
              insights().avgCreditsPerCourse !== null
                ? t('rt.avgCreditsPerCourse', { credits: formatNumber(d().totals.credits), avg: dec1(insights().avgCreditsPerCourse as number) })
                : `${formatNumber(d().totals.credits)} ${t('rt.sks')}`
            }
          />
          <Kpi
            label={t('rt.semesterActivities')}
            value={props.summary?.activities != null ? formatNumber(props.summary.activities) : formatNumber(d().totals.curricula)}
            caption={t('rt.curriculaAndStaff', { curricula: formatNumber(d().totals.curricula), staff: formatNumber(d().totals.staff) })}
          />
          <Kpi
            label={t('rt.candidates')}
            value={props.summary?.candidates != null ? formatNumber(props.summary.candidates) : '-'}
            caption={props.summary?.units != null ? t('rt.totalUnitsCaption', { units: formatNumber(props.summary.units) }) : undefined}
          />
        </div>

        <Show when={insights().largestProgram || insights().highestGpaProgram || insights().highestRatioProgram}>
          <div class="grid grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <Show when={insights().largestProgram}>
              {(item) => (
                <InsightCard
                  label={t('rt.insightLargestProgram')}
                  title={item().name}
                  metric={formatNumber(item().students)}
                  caption={t('rt.shareOfTotal', { pct: dec1(item().sharePct) })}
                />
              )}
            </Show>
            <Show when={insights().highestGpaProgram}>
              {(item) => (
                <InsightCard
                  label={t('rt.insightHighestGpa')}
                  title={item().name}
                  metric={dec(item().gpa)}
                  metricClass={gpaClass(item().gpa)}
                />
              )}
            </Show>
            <Show when={insights().highestRatioProgram}>
              {(item) => (
                <InsightCard
                  label={t('rt.insightHighestRatio')}
                  title={item().name}
                  metric={`1 : ${dec1(item().ratio)}`}
                  caption={`${formatNumber(item().students)} / ${formatNumber(item().lecturers)}`}
                  metricClass={ratioClass(item().ratio)}
                />
              )}
            </Show>
            <InsightCard
              label={t('rt.insightFeederSync')}
              title={`${formatNumber(d().totals.active)} / ${formatNumber(d().totals.programs)} ${t('rt.aktif')}`}
              metric={`${dec1(insights().feederSyncPct)}%`}
              caption={`${formatNumber(d().totals.feederSynced)} ${t('rt.feeder')}`}
              metricClass={insights().feederSyncPct >= 80 ? 'text-emerald-600 dark:text-emerald-400' : 'text-amber-600 dark:text-amber-400'}
            />
          </div>
        </Show>
      </section>

      {/* 2. Enrollment & Academic Performance Trends */}
      <Show when={d().studentTrend || d().registrantTrend || d().gpaTrend}>
        <section class="space-y-4">
          <SectionHeader id="trends" title={t('rt.sectionTrends')} description={t('rt.sectionTrendsDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <Show when={enrollmentGpaChart()}>
              {(spec) => (
                <ChartCard title={t('rt.enrollmentVsGpa')} hint={t('rt.enrollmentVsGpaHint')} wide>
                  <ChartJs ariaLabel={t('rt.enrollmentVsGpa')} height={280} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <TrendCard title={t('cd.studentTrendByAcademicYear')} line={d().studentTrend} />
            <TrendCard title={t('cd.registeredStudentByGenderTrend')} line={d().registrantTrend} />
            <TrendCard title={t('cd.averageGPAIPKTrend')} line={d().gpaTrend} kind="line" yMax={4} decimals={2} />
            <Show when={growthChart()}>
              {(spec) => (
                <ChartCard title={t('rt.enrollmentGrowth')} hint={t('rt.enrollmentGrowthHint')}>
                  <ChartJs ariaLabel={t('rt.enrollmentGrowth')} height={260} spec={spec()} />
                </ChartCard>
              )}
            </Show>
          </div>
        </section>
      </Show>

      {/* 3. Study Program Benchmarking */}
      <section class="space-y-4">
        <SectionHeader id="programs" title={t('rt.sectionPrograms')} description={t('rt.sectionProgramsDesc')} />
        <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
          <Show when={progComboChart()}>
            {(spec) => (
              <ChartCard title={t('rt.programStudentsVsGpa')} hint={t('rt.programStudentsVsGpaHint')} wide>
                <ChartJs ariaLabel={t('rt.programStudentsVsGpa')} height={290} spec={spec()} />
              </ChartCard>
            )}
          </Show>
          <RankCard title={t('rt.jumlahMahasiswaPerProdi')} hint={t('rt.studentsPerProgram')} items={ranked((p) => p.students)} kind="bar" limit={16} />
          <RankCard title={t('rt.distribusiMahasiswa')} hint={t('rt.proporsiMahasiswaAntarProgramStudi')} items={withOthers(ranked((p) => p.students), 7, t('rt.others'))} />
          <RankCard title={t('rt.rataRataIPKPerProdi')} hint={t('rt.ipkTerakhirTercatatPerProgramStudi')} items={ranked((p) => p.gpa ?? 0)} kind="bar" yMax={4} decimals={2} limit={16} />
          <RankCard title={t('rt.gpaTiers')} hint={t('rt.gpaTiersHint')} items={gpaTiers()} />
          <Show when={ratioChart()}>
            {(spec) => (
              <ChartCard title={t('rt.studentLecturerRatio')} hint={t('rt.studentLecturerRatioHint')}>
                <ChartJs
                  ariaLabel={t('rt.studentLecturerRatio')}
                  height={Math.min(460, Math.max(220, 60 + spec().labels.length * 28))}
                  spec={spec()}
                />
              </ChartCard>
            )}
          </Show>
          <Show when={coursesCreditsChart()}>
            {(spec) => (
              <ChartCard title={t('rt.coursesCreditsPerProdi')} hint={t('rt.coursesCreditsPerProdiHint')}>
                <ChartJs
                  ariaLabel={t('rt.coursesCreditsPerProdi')}
                  height={Math.min(460, Math.max(240, 60 + spec().labels.length * 32))}
                  spec={spec()}
                />
              </ChartCard>
            )}
          </Show>
        </div>
      </section>

      {/* 4. Faculty & Education Level Roll-Up */}
      <Show when={hasRealFaculties() || hasRealEducations()}>
        <section class="space-y-4">
          <SectionHeader id="faculties" title={t('rt.sectionFaculties')} description={t('rt.sectionFacultiesDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <Show when={facultyComboChart()}>
              {(spec) => (
                <ChartCard title={t('rt.facultyComparison')} hint={t('rt.facultyComparisonHint')} wide>
                  <ChartJs ariaLabel={t('rt.facultyComparison')} height={270} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <Show when={hasRealFaculties()}>
              <RankCard
                title={t('rt.studentsByFaculty')}
                hint={t('rt.studentsByFacultyHint')}
                items={faculties().filter((f) => f.students > 0).map((f) => ({ name: f.name, value: f.students }))}
                kind="bar"
              />
            </Show>
            <Show when={hasRealEducations()}>
              <RankCard
                title={t('rt.studentsByEducation')}
                hint={t('rt.studentsByEducationHint')}
                items={educations().filter((e) => e.students > 0).map((e) => ({ name: e.name, value: e.students }))}
              />
              <RankCard
                title={t('rt.programsByEducation')}
                hint={t('rt.programsByEducationHint')}
                items={educations().map((e) => ({ name: e.name, value: e.programs }))}
              />
            </Show>
          </div>
        </section>
      </Show>

      {/* 5. Student Demographics, Person Reference Profile & Curriculum Mix */}
      <Show when={hasDemographicsSection()}>
        <section class="space-y-4">
          <SectionHeader
            id="demographics"
            title={t('rt.sectionDemographics')}
            description={t('rt.sectionDemographicsDesc')}
            right={
              <Show when={demo() && demo()!.demographicSample.sampled > 0}>
                <Badge variant={demo()!.demographicSample.isSampled ? 'secondary' : 'success'}>
                  {demo()!.demographicSample.isSampled
                    ? t('cd.sampleBadge', {
                        sampled: intFmt(demo()!.demographicSample.sampled),
                        total: intFmt(demo()!.demographicSample.total),
                      })
                    : t('cd.censusBadge', { total: intFmt(demo()!.demographicSample.total) })}
                </Badge>
              </Show>
            }
          />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <Show when={props.demographicsLoading && !demo()}>
              <div class="space-y-2 lg:col-span-2" aria-busy="true">
                <p class="text-xs text-muted-foreground-1">{t('cd.loadingDeepAnalytics')}</p>
                <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                  <For each={[0, 1, 2, 3]}>
                    {() => (
                      <div class="space-y-4 rounded-xs border border-card-line bg-card p-5 shadow-2xs">
                        <Skeleton class="h-4 w-48" />
                        <Skeleton class="h-52 w-full" />
                      </div>
                    )}
                  </For>
                </div>
              </div>
            </Show>

            {/* Religion & Marital Status Focal Person Reference Charts */}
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

            <BreakdownCard
              title={t('cd.religionOverall')}
              hint={t('cd.religionOverallHint')}
              items={religionSlices()}
              wide
            />
            <TrendCard
              title={t('cd.studentDistributionByReligion')}
              hint={t('cd.religionTrendHint')}
              line={d().religionTrend}
              wide={!religionByGenderSpec()}
            />
            <Show when={religionByGenderSpec()}>
              {(spec) => (
                <ChartCard title={t('cd.religionByGender')} hint={t('cd.religionByGenderHint')}>
                  <ChartJs ariaLabel={t('cd.religionByGender')} height={260} spec={spec()} />
                </ChartCard>
              )}
            </Show>

            {/* Gender, Age, Status & Geographic Origin */}
            <BreakdownCard
              title={t('rt.genderComposition')}
              hint={t('rt.genderCompositionHint')}
              items={genderSlices()}
            />
            <Show when={ageSpec()}>
              {(spec) => (
                <ChartCard
                  title={t('cd.ageDistribution')}
                  hint={
                    demo()?.age.average != null && demo()?.age.median != null
                      ? t('cd.ageDistributionHint', {
                          avg: dec1(demo()!.age.average as number),
                          median: dec1(demo()!.age.median as number),
                        })
                      : undefined
                  }
                >
                  <ChartJs ariaLabel={t('cd.ageDistribution')} height={250} spec={spec()} />
                </ChartCard>
              )}
            </Show>
            <RankCard title={t('rt.studentsPerStatus')} items={withOthers(props.statuses, 7, t('rt.others'))} />
            <RankCard title={t('cd.ageClassification')} items={withOthers(ageClassSlices(), 7, t('rt.others'))} />
            <Show when={d().studentRegions.length > 0}>
              <ChartCard title={t('rt.studentGeoOrigin')} hint={t('rt.studentGeoOriginHint')} wide>
                <ChartJs
                  ariaLabel={t('rt.studentGeoOrigin')}
                  height={Math.min(460, Math.max(240, 60 + Math.min(d().studentRegions.length, 15) * 28))}
                  spec={slicesSpec(d().studentRegions, 'bar', { limit: 15, label: t('rt.mahasiswa'), format: formatNumber })}
                />
              </ChartCard>
            </Show>
            <RankCard title={t('cd.residenceProvince')} items={provinceSlices()} kind="bar" limit={12} />

            {/* Person Reference Socioeconomic Attributes */}
            <RankCard title={t('cd.priorEducation')} items={withOthers(educationSlices(), 7, t('rt.others'))} />
            <RankCard title={t('cd.studentOccupation')} items={occupationSlices()} kind="bar" limit={12} />
            <RankCard title={t('cd.studentProfession')} items={professionSlices()} kind="bar" limit={12} />
            <RankCard title={t('cd.incomeBracket')} items={incomeSlices()} kind="bar" limit={10} />
            <RankCard title={t('cd.identificationType')} items={withOthers(idTypeSlices(), 6, t('rt.others'))} />

            {/* Social Protection, Inclusivity & Data Quality */}
            <Show when={demo() && (demo()!.demographicSample.sampled > 0 || demo()!.fetchedStudents > 0)}>
              <ChartCard title={t('cd.specialFlagsTitle')} wide={!completenessSpec()}>
                <div class="grid grid-cols-2 gap-3 sm:grid-cols-3">
                  <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                    <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagKipKps')}</p>
                    <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">{intFmt(demo()!.flags.kipKps)}</p>
                    <p class="text-xs text-muted-foreground-1">
                      {pctOf(demo()!.flags.kipKps, demo()!.demographicSample.sampled)}%
                    </p>
                  </div>
                  <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                    <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagSpecialNeed')}</p>
                    <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">{intFmt(demo()!.flags.specialNeed)}</p>
                    <p class="text-xs text-muted-foreground-1">
                      {pctOf(demo()!.flags.specialNeed, demo()!.demographicSample.sampled)}%
                    </p>
                  </div>
                  <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                    <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagDeceased')}</p>
                    <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">{intFmt(demo()!.flags.deceased)}</p>
                    <p class="text-xs text-muted-foreground-1">
                      {pctOf(demo()!.flags.deceased, demo()!.demographicSample.sampled)}%
                    </p>
                  </div>
                  <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                    <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagFeederSynced')}</p>
                    <p class="mt-1 text-xl font-semibold tabular-nums text-emerald-600 dark:text-emerald-400">
                      {pctOf(demo()!.feederSyncedStudents, demo()!.fetchedStudents)}%
                    </p>
                    <p class="text-xs text-muted-foreground-1">
                      {t('cd.ofCount', { count: intFmt(demo()!.feederSyncedStudents), total: intFmt(demo()!.fetchedStudents) })}
                    </p>
                  </div>
                  <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                    <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagNisn')}</p>
                    <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">
                      {pctOf(demo()!.nisnStudents, demo()!.fetchedStudents)}%
                    </p>
                    <p class="text-xs text-muted-foreground-1">
                      {t('cd.ofCount', { count: intFmt(demo()!.nisnStudents), total: intFmt(demo()!.fetchedStudents) })}
                    </p>
                  </div>
                  <div class="rounded-xs border border-card-divider bg-surface/50 p-3">
                    <p class="text-[11px] font-medium uppercase text-muted-foreground-1">{t('cd.flagRegistered')}</p>
                    <p class="mt-1 text-xl font-semibold tabular-nums text-foreground">
                      {pctOf(demo()!.registeredStudents, demo()!.fetchedStudents)}%
                    </p>
                    <p class="text-xs text-muted-foreground-1">
                      {t('cd.ofCount', { count: intFmt(demo()!.registeredStudents), total: intFmt(demo()!.fetchedStudents) })}
                    </p>
                  </div>
                </div>
              </ChartCard>
            </Show>

            <Show when={completenessSpec()}>
              {(spec) => (
                <ChartCard
                  title={t('cd.demographicCompleteness')}
                  hint={t('cd.demographicCompletenessHint', { pct: dec1(demo()!.completeness.overallPct) })}
                >
                  <ChartJs
                    ariaLabel={t('cd.demographicCompleteness')}
                    height={Math.min(340, Math.max(220, 60 + spec().labels.length * 28))}
                    spec={spec()}
                  />
                </ChartCard>
              )}
            </Show>

            <RankCard title={t('cd.courseCategoryDistribution')} items={withOthers(d().courseCategories, 7, t('rt.others'))} />
          </div>
        </section>
      </Show>

      {/* 6. Lecturers & Academic Resources */}
      <Show when={d().totals.lecturers > 0 || d().lecturerGroups.length > 0 || d().lecturerRanks.length > 0 || resourcesChart()}>
        <section class="space-y-4">
          <SectionHeader id="lecturers" title={t('rt.sectionLecturers')} description={t('rt.sectionLecturersDesc')} />
          <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
            <RankCard title={t('rt.lecturersPerProgram')} hint={t('rt.lecturersPerProgramHint')} items={ranked((p) => p.lecturers)} kind="bar" limit={16} />
            <RankCard title={t('cd.lecturerAcademicGroup')} items={withOthers(d().lecturerGroups, 7, t('rt.others'))} />
            <RankCard title={t('cd.lecturerAcademicRankHomebase')} items={d().lecturerRanks} kind="bar" />
            <Show when={resourcesChart()}>
              {(spec) => (
                <ChartCard title={t('rt.resourcesPerProgram')} hint={t('rt.resourcesPerProgramHint')}>
                  <ChartJs
                    ariaLabel={t('rt.resourcesPerProgram')}
                    height={Math.min(440, Math.max(220, 60 + spec().labels.length * 30))}
                    spec={spec()}
                  />
                </ChartCard>
              )}
            </Show>
          </div>
        </section>
      </Show>

      {/* 7. Interactive Study Program Scorecard */}
      <section id="directory" class="scroll-mt-20 space-y-3">
        <div class="flex flex-wrap items-end justify-between gap-3 border-b border-card-divider pb-2">
          <div>
            <h2 class="text-lg font-semibold text-foreground">{t('rt.ringkasanSemuaProgramStudi')}</h2>
            <p class="text-xs text-muted-foreground-1">
              {t('rt.klikBarisUntukMelihatDetailDashboard')} · {t('rt.showingRange', { from: filtered().length > 0 ? 1 : 0, to: filtered().length, total: programs().length })}
            </p>
          </div>
          <div class="flex flex-wrap items-center gap-2">
            <input
              type="search"
              value={searchTerm()}
              onInput={(e) => setSearchInput(e.currentTarget.value)}
              placeholder={t('rt.cariProdi')}
              aria-label={t('rt.cariProdi')}
              class="h-9 min-w-44 rounded-xs border border-layer-line bg-layer px-3 text-sm text-foreground focus:outline-hidden"
            />
            <Show when={facultyOptions().length > 1}>
              <select
                value={facultyFilter()}
                onChange={(e) => setFacultyFilter(e.currentTarget.value)}
                aria-label={t('rt.fakultas')}
                class="h-9 max-w-48 rounded-xs border border-layer-line bg-layer px-2.5 text-xs text-foreground focus:outline-hidden"
              >
                <option value="">{t('rt.allFaculties')}</option>
                <For each={facultyOptions()}>{(fac) => <option value={fac}>{fac}</option>}</For>
              </select>
            </Show>
            <Show when={educationOptions().length > 1}>
              <select
                value={educationFilter()}
                onChange={(e) => setEducationFilter(e.currentTarget.value)}
                aria-label={t('rt.jenjang')}
                class="h-9 rounded-xs border border-layer-line bg-layer px-2.5 text-xs text-foreground focus:outline-hidden"
              >
                <option value="">{t('rt.allEducationLevels')}</option>
                <For each={educationOptions()}>{(ed) => <option value={ed}>{ed}</option>}</For>
              </select>
            </Show>
            <select
              value={statusFilter()}
              onChange={(e) => setStatusFilter(e.currentTarget.value as 'all' | 'active' | 'inactive')}
              aria-label={t('rt.status')}
              class="h-9 rounded-xs border border-layer-line bg-layer px-2.5 text-xs text-foreground focus:outline-hidden"
            >
              <option value="all">{t('rt.allStatuses')}</option>
              <option value="active">{t('rt.aktif')}</option>
              <option value="inactive">{t('rt.tidakAktif')}</option>
            </select>
            <select
              value={sortBy()}
              onChange={(e) => setSortBy(e.currentTarget.value as SortKey)}
              aria-label={t('rt.sortBy')}
              class="h-9 rounded-xs border border-layer-line bg-layer px-2.5 text-xs text-foreground focus:outline-hidden"
            >
              <option value="students">{t('rt.sortStudents')}</option>
              <option value="gpa">{t('rt.sortGpa')}</option>
              <option value="ratio">{t('rt.sortRatio')}</option>
              <option value="courses">{t('rt.sortCourses')}</option>
              <option value="lecturers">{t('rt.sortLecturers')}</option>
              <option value="name">{t('rt.sortName')}</option>
            </select>
          </div>
        </div>

        <Show
          when={filtered().length > 0}
          fallback={<p class="rounded-xs border border-card-line bg-card p-8 text-center text-sm text-muted-foreground-1">{t('rt.tidakAdaProgramStudiDitemukan')}</p>}
        >
          <Table>
            <TableHeader>
              <TableRow>
                <TableHead>{t('rt.kode')}</TableHead>
                <TableHead>{t('rt.programStudi')}</TableHead>
                <TableHead>{t('rt.jenjang')}</TableHead>
                <TableHead class="text-end">{t('rt.mahasiswa')}</TableHead>
                <TableHead class="text-end">{t('rt.dosen')}</TableHead>
                <TableHead class="text-end">{t('rt.ratioShort')}</TableHead>
                <TableHead class="text-end">{t('rt.mk')}</TableHead>
                <TableHead class="text-end">{t('rt.sks')}</TableHead>
                <TableHead class="text-end">{t('rt.ipk2')}</TableHead>
                <TableHead>{t('rt.status')}</TableHead>
                <TableHead class="text-end">{t('rt.detail')}</TableHead>
              </TableRow>
            </TableHeader>
            <TableBody>
              <For each={filtered()}>
                {(p) => {
                  const pct = () => (d().totals.students > 0 ? (p.students / d().totals.students) * 100 : 0);
                  const barPct = () => Math.min(100, Math.round((p.students / maxStudentsInView()) * 100));
                  const gpaDiff = () => (p.gpa !== null && p.gpaPrev !== null ? p.gpa - p.gpaPrev : null);
                  return (
                    <TableRow class={p.id === props.selectedId ? 'bg-primary-50 dark:bg-primary-950/30' : ''}>
                      <TableCell class="font-mono text-xs" label={t('rt.kode')}>{p.code || '-'}</TableCell>
                      <TableCell class="font-medium" label={t('rt.programStudi')}>
                        {p.name}
                        <Show when={p.parent}><span class="block text-xs font-normal text-muted-foreground-1">{p.parent}</span></Show>
                      </TableCell>
                      <TableCell label={t('rt.jenjang')}>{p.education || '-'}</TableCell>
                      <TableCell class="text-end tabular-nums" label={t('rt.mahasiswa')}>
                        <div>{formatNumber(p.students)}</div>
                        <Show when={d().totals.students > 0 && p.students > 0}>
                          <div class="mt-1 flex items-center justify-end gap-1.5">
                            <span class="h-1 w-12 overflow-hidden rounded-full bg-surface">
                              <span class="block h-full rounded-full bg-primary" style={{ width: `${barPct()}%` }} />
                            </span>
                            <span class="text-[10px] text-muted-foreground-1">{dec1(pct())}%</span>
                          </div>
                        </Show>
                      </TableCell>
                      <TableCell class="text-end tabular-nums" label={t('rt.dosen')}>{p.loaded ? formatNumber(p.lecturers) : '-'}</TableCell>
                      <TableCell class="text-end tabular-nums" label={t('rt.ratioShort')}>
                        <Show when={p.studentLecturerRatio !== null} fallback="-">
                          <span class={['font-medium', ratioClass(p.studentLecturerRatio as number)]}>1:{dec1(p.studentLecturerRatio as number)}</span>
                        </Show>
                      </TableCell>
                      <TableCell class="text-end tabular-nums" label={t('rt.mk')}>{p.loaded ? formatNumber(p.courses) : '-'}</TableCell>
                      <TableCell class="text-end tabular-nums" label={t('rt.sks')}>{p.loaded ? formatNumber(p.credits) : '-'}</TableCell>
                      <TableCell class="text-end tabular-nums" label={t('rt.ipk2')}>
                        <Show when={p.gpa !== null} fallback="-">
                          <span class={['font-semibold', gpaClass(p.gpa as number)]}>{dec(p.gpa as number)}</span>
                          <Show when={gpaDiff() !== null && Math.abs(gpaDiff() as number) >= 0.01}>
                            <span
                              class={[
                                'ms-1 text-[10px] font-medium',
                                (gpaDiff() as number) > 0 ? 'text-emerald-600 dark:text-emerald-400' : 'text-red-600 dark:text-red-400',
                              ]}
                            >
                              {(gpaDiff() as number) > 0 ? '▲' : '▼'}
                            </span>
                          </Show>
                        </Show>
                      </TableCell>
                      <TableCell label={t('rt.status')}>
                        <Badge variant={p.active ? 'success' : 'secondary'}>{p.active ? t('rt.aktif') : t('rt.tidakAktif')}</Badge>
                      </TableCell>
                      <TableCell class="text-end">
                        <Show when={p.loaded} fallback="-">
                          <a href={`${href()}?program=${encodeURIComponent(p.id)}#program-detail`} class="text-sm font-medium text-primary hover:underline">
                            {t('rt.detail')}
                          </a>
                        </Show>
                      </TableCell>
                    </TableRow>
                  );
                }}
              </For>
            </TableBody>
          </Table>
        </Show>
      </section>

      {/* 8. Study Program Drill-Down */}
      <Show when={props.selectedId}>
        <section id="program-detail" class="scroll-mt-20 space-y-4">
          <ChartCard title={t('rt.detailProgramStudi')}>
            <div class="flex flex-wrap items-center justify-between gap-3">
              <p class="text-sm text-muted-foreground-1">
                <span class="font-medium text-foreground">{programs().find((p) => p.id === props.selectedId)?.name}</span>
                {' · '}
                <a
                  href={`/rectorat/institution/${encodeURIComponent(props.institutionId)}/unit/${encodeURIComponent(props.selectedId)}`}
                  class="text-primary hover:underline"
                >
                  {t('cd.unitDashboard')}
                </a>
              </p>
              <Show when={loadedPrograms().length > 1}>
                <label class="flex items-center gap-2 text-xs text-muted-foreground-1">
                  <span>{t('rt.selectProgramDetail')}</span>
                  <select
                    aria-label={t('rt.selectProgramDetail')}
                    value={props.selectedId}
                    onChange={(e) => {
                      const nextId = e.currentTarget.value;
                      if (nextId) navigate(`${href()}?program=${encodeURIComponent(nextId)}#program-detail`);
                    }}
                    class="h-8 max-w-64 rounded-xs border border-layer-line bg-layer px-2.5 text-xs font-medium text-foreground focus:outline-hidden"
                  >
                    <For each={loadedPrograms()}>{(p) => <option value={p.id}>{p.name}</option>}</For>
                  </select>
                </label>
              </Show>
            </div>
          </ChartCard>
          {props.children}
        </section>
      </Show>
    </div>
  );
}
