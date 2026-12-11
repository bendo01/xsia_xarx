import { Title } from '@solidjs/meta';
import { useSearchParams, type RouteDefinition } from '@solidjs/router';
import { Errored, For, Loading, Show, createMemo, isPending } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import ChartJs from '../../components/chart/ChartJs';
import { ChartCard, RankCard, TrendCard } from '../../components/chart/ChartPanels';
import Kpi from '../../components/chart/Kpi';
import PageHeader from '../../components/student/PageHeader';
import { Skeleton } from '../../components/ui/skeleton';
import { formatNumber, t } from '../../i18n';
import {
  ageGroupsSpec,
  completenessSpec,
  demographicCompleteness,
  feederParitySpec,
} from '../../lib/admin-analytics';
import {
  getAdministratorCounts,
  getAdministratorInstitutionAnalytics,
  getAdministratorSystemAnalytics,
  getPersonStatistics,
} from '../../lib/administrator-data';
import { ADMIN_OVERVIEWS, ADMIN_RESOURCES, adminUrl } from '../../lib/admin-resources';
import { deltaOf, nonZero, periodLabel, totalsPerCategory, withOthers } from '../../lib/analytics';
import { chartVariant, sharePercent, type StatItem } from '../../lib/person-statistics';
import type { AdministratorCounts } from '../../server/administrator';

interface Module {
  group: string;
  /** The area's own overview page, when it has one. */
  href?: string;
  links: { href: string; title: string }[];
}

const overviewHref = (group: string) => {
  const path = Object.keys(ADMIN_OVERVIEWS).find((p) => ADMIN_OVERVIEWS[p] === group);
  return path ? `/administrator/${path}` : undefined;
};

/** Module cards: registered resources by their top-level menu group, then the custom pages. */
const MODULES: Module[] = (() => {
  const by = new Map<string, Module>();
  for (const r of ADMIN_RESOURCES) {
    const g = r.group?.[0];
    if (g) (by.get(g) ?? by.set(g, { group: g, href: overviewHref(g), links: [] }).get(g)!).links.push({ href: adminUrl(r), title: r.titleKey });
  }
  return [
    ...by.values(),
    { group: 'ad.feederPDDikti', links: [{ href: '/administrator/feeder', title: 'ad.feederPDDikti' }] },
    { group: 'ad.agent', links: [{ href: '/administrator/agent/chatbot', title: 'ad.ragTitle' }] },
    { group: 'ad.preference', links: [{ href: '/administrator/preference/application', title: 'ad.applicationPreference' }] },
  ];
})();

/** What each distribution chart says, by the API's distribution key. */
const DISTRIBUTION_NOTE: Record<string, string> = {
  gender: 'ad.individualsByGender',
  marital_status: 'ad.individualsByMaritalStatus',
  religion: 'ad.individualsByReligion',
  age_classification: 'ad.individualsByAgeClassificationReference',
  education: 'ad.individualsByHighestEducationLevel',
  identification_type: 'ad.individualsByIdentificationDocumentType',
  occupation: 'ad.individualsByOccupation',
  profession: 'ad.individualsByProfession',
  income: 'ad.individualsByIncomeBracket',
};

const dec = (n: number) => formatNumber(n, { minimumFractionDigits: 2, maximumFractionDigits: 2 });
const dec1 = (n: number) => formatNumber(n, { minimumFractionDigits: 1, maximumFractionDigits: 1 });
const one = (v: string | string[] | undefined) => (Array.isArray(v) ? v[0] ?? '' : v ?? '');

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

function ChartsSkeleton(props: { count?: number }) {
  const n = () => props.count ?? 4;
  return (
    <div class="grid grid-cols-1 gap-6 lg:grid-cols-2" aria-busy="true">
      <For each={Array.from({ length: n() })}>
        {() => (
          <div class="space-y-4 rounded-xs border border-card-line bg-card p-5 shadow-2xs">
            <Skeleton class="h-4 w-48" />
            <Skeleton class="h-56 w-full" />
          </div>
        )}
      </For>
    </div>
  );
}

/** Platform footprint, organizational breakdown, Feeder sync parity, and AI knowledge index. */
function PlatformAnalytics(props: { counts: AdministratorCounts }) {
  const sys = createMemo(() => getAdministratorSystemAnalytics());

  const domainVolume = createMemo<StatItem[]>(() => {
    const c = props.counts;
    return [
      { name: t('ad.individuals'), value: c.individuals },
      { name: t('ad.students'), value: c.students },
      { name: t('ad.detailActivities'), value: c.detailActivities },
      { name: t('ad.studentActivities'), value: c.studentActivities },
      { name: t('ad.classes'), value: c.teaches },
      { name: t('ad.candidates'), value: c.candidates },
      { name: t('ad.courses'), value: c.courses },
      { name: t('ad.users'), value: c.users },
      { name: t('ad.roles'), value: c.roles },
      { name: t('ad.permissions'), value: c.permissions },
      { name: t('ad.lecturers'), value: c.lecturers },
      { name: t('ad.employees'), value: c.employees },
      { name: t('ad.archives'), value: c.archives },
      { name: t('ad.surveyConducts'), value: c.surveyConducts },
    ].filter((r) => r.value > 0).sort((a, b) => b.value - a.value);
  });

  const academicPipeline = createMemo<StatItem[]>(() => {
    const c = props.counts;
    return [
      { name: t('ad.candidates'), value: c.candidates },
      { name: t('ad.students'), value: c.students },
      { name: t('ad.studentActivities'), value: c.studentActivities },
      { name: t('ad.detailActivities'), value: c.detailActivities },
      { name: t('ad.classes'), value: c.teaches },
      { name: t('ad.curriculums'), value: c.curriculums },
      { name: t('ad.submissions'), value: c.submissions },
      { name: t('ad.surveyConducts'), value: c.surveyConducts },
    ].filter((r) => r.value > 0);
  });

  const infraItems = createMemo<StatItem[]>(() => {
    const c = props.counts;
    return [
      { name: t('ad.institutions'), value: c.institutions },
      { name: t('ad.units'), value: c.units },
      { name: t('ad.employees'), value: c.employees },
      { name: t('ad.staff'), value: c.staff },
      { name: t('ad.buildings'), value: c.buildings },
      { name: t('ad.rooms'), value: c.rooms },
    ].filter((r) => r.value > 0).sort((a, b) => b.value - a.value);
  });

  return (
    <section class="space-y-4">
      <SectionHeader id="platform" title={t('ad.systemAnalytics')} description={t('ad.systemAnalyticsDesc')} />
      <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
        <RankCard title={t('ad.recordVolumeByDomain')} hint={t('ad.recordVolumeByDomainHint')} items={domainVolume()} kind="bar" limit={14} />
        <RankCard title={t('ad.academicPipeline')} hint={t('ad.academicPipelineHint')} items={academicPipeline()} kind="bar" limit={10} />
        <RankCard title={t('ad.infrastructureBreakdown')} hint={t('ad.infrastructureBreakdownHint')} items={infraItems()} kind="doughnut" />

        <Errored fallback={() => null}>
          <Loading fallback={<div class="space-y-4 rounded-xs border border-card-line bg-card p-5 shadow-2xs"><Skeleton class="h-4 w-48" /><Skeleton class="h-56 w-full" /></div>}>
            <Show when={sys().units.byType.length > 0}>
              <RankCard
                title={t('ad.unitsByType')}
                hint={`${t('ad.unitsByTypeHint')} (${t('ad.unitActiveSummary', { active: formatNumber(sys().units.active), inactive: formatNumber(sys().units.inactive) })})`}
                items={withOthers(sys().units.byType, 7, t('rt.others'))}
                kind="doughnut"
              />
            </Show>
            <Show when={sys().feederParity.length > 0}>
              <ChartCard title={t('ad.feederSyncParity')} hint={t('ad.feederSyncParityHint')} wide={sys().knowledge.items.length === 0}>
                <ChartJs
                  ariaLabel={t('ad.feederSyncParity')}
                  height={Math.min(460, Math.max(240, 60 + Math.min(sys().feederParity.length, 14) * 30))}
                  spec={feederParitySpec(sys().feederParity, t('ad.appRecords'), t('ad.feederRecords'), formatNumber, 14)}
                />
              </ChartCard>
            </Show>
            <Show when={sys().knowledge.items.length > 0}>
              <RankCard
                title={t('ad.knowledgeIndexChart')}
                hint={`${t('ad.knowledgeIndexChartHint')} (${t('ad.knowledgeSummaryCaption', { chunks: formatNumber(sys().knowledge.totalChunks), indexed: formatNumber(sys().knowledge.indexedDocs), queue: formatNumber(sys().knowledge.queueLength) })})`}
                items={sys().knowledge.items}
                kind="bar"
                limit={10}
              />
            </Show>
          </Loading>
        </Errored>
      </div>
    </section>
  );
}

/** Executive academic & institutional analytics rolled up across study programs. */
function AcademicAnalytics(props: { institutionId: string; onSelectInstitution: (id: string) => void }) {
  const sys = createMemo(() => getAdministratorSystemAnalytics());
  const data = createMemo(() => getAdministratorInstitutionAnalytics(props.institutionId));

  return (
    <section class="space-y-4">
      <SectionHeader
        id="academic"
        title={t('ad.academicPerformance')}
        description={t('ad.academicPerformanceDesc')}
        right={
          <Errored fallback={() => null}>
            <Loading fallback={null}>
              <Show when={sys().institutions.length > 1}>
                <label class="flex items-center gap-2 text-xs text-muted-foreground-1">
                  <span>{t('ad.institutionScope')}</span>
                  <select
                    aria-label={t('ad.institutionScope')}
                    value={props.institutionId || data()?.institutionId || ''}
                    onChange={(e) => props.onSelectInstitution(e.currentTarget.value)}
                    class="h-8 rounded-xs border border-layer-line bg-layer px-2.5 text-xs font-medium text-foreground focus:outline-hidden"
                  >
                    <For each={sys().institutions}>
                      {(inst) => <option value={inst.id}>{inst.name}</option>}
                    </For>
                  </select>
                </label>
              </Show>
            </Loading>
          </Errored>
        }
      />

      <Errored fallback={() => <p class="rounded-xs border border-card-line bg-card p-6 text-center text-sm text-muted-foreground-1">{t('ad.academicAnalyticsUnavailable')}</p>}>
        <Loading fallback={<ChartsSkeleton count={4} />}>
          <Show when={data()} fallback={<p class="rounded-xs border border-card-line bg-card p-6 text-center text-sm text-muted-foreground-1">{t('ad.academicAnalyticsUnavailable')}</p>}>
            {(bundle) => {
              const d = () => bundle().analytics;
              const programs = () => d().programs;
              const studentsDelta = () => deltaOf(nonZero(totalsPerCategory(d().studentTrend)));
              const registrantsDelta = () => deltaOf(nonZero(totalsPerCategory(d().registrantTrend)));
              const gpaDelta = () => deltaOf(nonZero(d().gpaTrend?.series[0]?.values ?? []));
              const lastLabel = (l: { categories: string[] } | null) => periodLabel(l?.categories.at(-1));
              const ranked = (pick: (p: ReturnType<typeof programs>[number]) => number) =>
                programs().map((p) => ({ name: p.name, value: pick(p) })).filter((r) => r.value > 0).sort((a, b) => b.value - a.value);

              return (
                <div class="space-y-6">
                  <div class="grid grid-cols-2 gap-4 lg:grid-cols-4">
                    <Show
                      when={studentsDelta()}
                      fallback={<Kpi label={t('rt.totalMahasiswa')} value={formatNumber(d().totals.students)} />}
                    >
                      {(x) => <Kpi label={t('cd.kpiStudents')} value={formatNumber(x().latest)} caption={lastLabel(d().studentTrend)} delta={x()} />}
                    </Show>
                    <Show
                      when={registrantsDelta()}
                      fallback={<Kpi label={t('rt.totalProdi')} value={formatNumber(d().totals.programs)} caption={`${d().totals.active} ${t('rt.aktif').toLowerCase()}`} />}
                    >
                      {(x) => <Kpi label={t('cd.kpiNewStudents')} value={formatNumber(x().latest)} caption={lastLabel(d().registrantTrend)} delta={x()} />}
                    </Show>
                    <Show
                      when={gpaDelta()}
                      fallback={<Kpi label={t('rt.rataRataIPK')} value={d().totals.gpa === null ? '-' : dec(d().totals.gpa as number)} />}
                    >
                      {(x) => <Kpi label={t('cd.kpiAverageGpa')} value={dec(x().latest)} caption={lastLabel(d().gpaTrend)} delta={x()} decimals={2} />}
                    </Show>
                    <Kpi
                      label={t('cd.kpiLecturers')}
                      value={formatNumber(d().totals.lecturers)}
                      caption={t('rt.ofTotalStudyPrograms', { total: d().totals.programs })}
                    />
                  </div>

                  <div class="grid grid-cols-1 gap-6 lg:grid-cols-2">
                    <TrendCard title={t('cd.studentTrendByAcademicYear')} line={d().studentTrend} />
                    <TrendCard title={t('cd.registeredStudentByGenderTrend')} line={d().registrantTrend} />
                    <TrendCard title={t('cd.averageGPAIPKTrend')} line={d().gpaTrend} kind="line" yMax={4} decimals={2} />
                    <RankCard title={t('rt.studentsPerStatus')} items={withOthers(bundle().statuses, 7, t('rt.others'))} />
                    <RankCard title={t('rt.jumlahMahasiswaPerProdi')} hint={t('rt.studentsPerProgram')} items={ranked((p) => p.students)} kind="bar" />
                    <RankCard title={t('rt.distribusiMahasiswa')} hint={t('rt.proporsiMahasiswaAntarProgramStudi')} items={withOthers(ranked((p) => p.students), 7, t('rt.others'))} />
                    <RankCard title={t('rt.rataRataIPKPerProdi')} hint={t('rt.ipkTerakhirTercatatPerProgramStudi')} items={ranked((p) => p.gpa ?? 0)} kind="bar" yMax={4} decimals={2} />
                    <RankCard title={t('rt.jumlahMatakuliahPerProdi')} hint={t('rt.totalMatakuliahAktifDalamKurikulum')} items={ranked((p) => p.courses)} kind="bar" />
                    <RankCard title={t('cd.courseCategoryDistribution')} items={withOthers(d().courseCategories, 7, t('rt.others'))} />
                    <RankCard title={t('cd.lecturerAcademicGroup')} items={withOthers(d().lecturerGroups, 7, t('rt.others'))} />
                    <RankCard title={t('cd.lecturerAcademicRankHomebase')} items={d().lecturerRanks} kind="bar" />
                  </div>
                </div>
              );
            }}
          </Show>
        </Loading>
      </Errored>
    </section>
  );
}

/** Headline numbers, data-quality completeness, and distributions of individual master records. */
function Demographics() {
  const stats = createMemo(() => getPersonStatistics());
  const completeness = createMemo(() => demographicCompleteness(stats().distributions));
  const living = () => stats().total - stats().deceased;
  const cards = () => [
    { label: t('ad.livingIndividuals'), value: formatNumber(living()), caption: t('ad.shareOfIndividuals', { pct: sharePercent(living(), stats().total) }) },
    { label: t('ad.deceased'), value: formatNumber(stats().deceased), caption: t('ad.shareOfIndividuals', { pct: sharePercent(stats().deceased, stats().total) }) },
    { label: t('ad.specialNeeds'), value: formatNumber(stats().specialNeed), caption: t('ad.shareOfIndividuals', { pct: sharePercent(stats().specialNeed, stats().total) }) },
    { label: t('ad.kpsRecipients'), value: formatNumber(stats().socialProtectionCardRecipient), caption: t('ad.shareOfIndividuals', { pct: sharePercent(stats().socialProtectionCardRecipient, stats().total) }) },
    { label: t('ad.profileCompleteness'), value: `${dec1(completeness().overallPct)}%`, caption: t('ad.avgCompleteness', { count: completeness().items.length }) },
  ];

  return (
    <section class="space-y-4">
      <SectionHeader id="demographics" title={t('ad.personDemographics')} description={t('ad.distributionOfIndividualMasterRecordsAcross')} />
      <Errored fallback={() => <p class="rounded-xs border border-card-line bg-card p-6 text-center text-sm text-muted-foreground-1">{t('ad.demographicStatisticsAreUnavailable')}</p>}>
        <Loading fallback={<ChartsSkeleton count={4} />}>
          <div class="grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-5">
            <For each={cards()}>{(c) => <Kpi label={c.label} value={c.value} caption={c.caption} />}</For>
          </div>
          <div class="grid grid-cols-1 gap-6 md:grid-cols-2 xl:grid-cols-3">
            <Show when={completeness().items.length > 0}>
              <ChartCard title={t('ad.demographicCompleteness')} hint={t('ad.demographicCompletenessHint')}>
                <ChartJs
                  ariaLabel={t('ad.demographicCompleteness')}
                  height={Math.min(380, Math.max(240, 50 + completeness().items.length * 28))}
                  spec={completenessSpec(completeness().items, t('ad.profileCompleteness'))}
                />
              </ChartCard>
            </Show>
            <Show when={stats().ageGroups.some((i) => i.value > 0)}>
              <ChartCard title={t('ad.kelompokUmur')} hint={t('ad.livingIndividualsByAgeComputedFrom')}>
                <ChartJs
                  ariaLabel={t('ad.kelompokUmur')}
                  height={260}
                  spec={ageGroupsSpec(stats().ageGroups, t('ad.individuals'), formatNumber)}
                />
              </ChartCard>
            </Show>
            <For each={stats().distributions}>
              {(d) => {
                const kind = () => (chartVariant(d.key, d.items.length) === 'bar' ? 'bar' : 'doughnut') as 'bar' | 'doughnut';
                const rows = () => (kind() === 'doughnut' ? withOthers(d.items, 6, t('rt.others')) : d.items);
                return (
                  <RankCard
                    title={d.label}
                    hint={DISTRIBUTION_NOTE[d.key] ? t(DISTRIBUTION_NOTE[d.key]) : undefined}
                    items={rows()}
                    kind={kind()}
                    limit={12}
                  />
                );
              }}
            </For>
          </div>
        </Loading>
      </Errored>
    </section>
  );
}

export const route = {
  preload: ({ location }) => {
    const inst = one((location.query as Record<string, string | string[] | undefined>).institution);
    void getAdministratorCounts();
    void getAdministratorSystemAnalytics();
    void getAdministratorInstitutionAnalytics(inst);
    void getPersonStatistics();
  },
} satisfies RouteDefinition;

/** Administrator home: in-depth system, academic, demographic, and data-quality analytics plus module shortcuts. */
export default function AdministratorDashboard() {
  const [searchParams, setSearchParams] = useSearchParams();
  const institutionId = () => one(searchParams.institution);
  const counts = createMemo(() => getAdministratorCounts());
  const refreshing = () => isPending(() => counts());

  const headlineCards = createMemo(() => {
    const c = counts();
    const rolesPerUser = c.users > 0 ? dec1(c.roles / c.users) : '-';
    return [
      { key: 'users', label: t('ad.users'), value: formatNumber(c.users) },
      { key: 'roles', label: t('ad.roles'), value: formatNumber(c.roles), caption: c.users > 0 ? t('ad.rolesPerUser', { ratio: rolesPerUser }) : undefined },
      { key: 'permissions', label: t('ad.permissions'), value: formatNumber(c.permissions) },
      { key: 'individuals', label: t('ad.individuals'), value: formatNumber(c.individuals) },
      { key: 'institutions', label: t('ad.institutions'), value: formatNumber(c.institutions) },
      { key: 'units', label: t('ad.units'), value: formatNumber(c.units) },
      { key: 'students', label: t('ad.students'), value: formatNumber(c.students) },
      { key: 'lecturers', label: t('ad.lecturers'), value: formatNumber(c.lecturers) },
      { key: 'courses', label: t('ad.courses'), value: formatNumber(c.courses) },
      { key: 'archives', label: t('ad.archives'), value: formatNumber(c.archives) },
    ];
  });

  const navLinks = [
    { href: '#overview', label: 'ad.navOverview' },
    { href: '#platform', label: 'ad.navPlatform' },
    { href: '#academic', label: 'ad.navAcademic' },
    { href: '#demographics', label: 'ad.navDemographics' },
    { href: '#modules', label: 'ad.navModules' },
  ];

  return (
    <Errored
      fallback={(err) => (
        <div role="alert" class="rounded-xs border border-destructive/30 bg-destructive/10 p-4 text-sm text-destructive">
          <p class="mt-1">{(err() as Error).message}</p>
        </div>
      )}
    >
      <Title>{`${t('ad.administratorDashboard')} - ${env.VITE_APP_NAME}`}</Title>
      <div class={['space-y-8 transition-opacity', { 'opacity-60': refreshing() }]} aria-busy={refreshing() ? 'true' : 'false'}>
        <div id="overview" class="scroll-mt-20 space-y-4">
          <PageHeader
            title={t('ad.administratorDashboard')}
            description={t('ad.quickAccessToTheMainAdministration')}
            actions={
              <nav aria-label={t('ad.administratorDashboard')} class="flex flex-wrap gap-1.5">
                <For each={navLinks}>
                  {(n) => (
                    <a
                      href={n.href}
                      class="rounded-xs border border-card-line bg-surface px-2.5 py-1 text-xs font-medium text-surface-foreground transition-colors hover:bg-surface-hover hover:text-primary"
                    >
                      {t(n.label)}
                    </a>
                  )}
                </For>
              </nav>
            }
          />
          <div class="grid grid-cols-2 gap-4 md:grid-cols-3 lg:grid-cols-5">
            <For each={headlineCards()}>{(c) => <Kpi label={c.label} value={c.value} caption={c.caption} />}</For>
          </div>
        </div>

        <PlatformAnalytics counts={counts()} />

        <AcademicAnalytics
          institutionId={institutionId()}
          onSelectInstitution={(id) => setSearchParams({ institution: id || undefined })}
        />

        <Demographics />

        <section class="space-y-4">
          <SectionHeader id="modules" title={t('ad.modules')} />
          <div class="grid grid-cols-1 gap-4 md:grid-cols-2 lg:grid-cols-3">
            <For each={MODULES}>
              {(m) => (
                <section class="rounded-xs border border-card-line bg-card p-4 shadow-2xs">
                  <h3 class="font-semibold text-foreground"><Show when={m.href} fallback={t(m.group)}><a href={m.href} class="hover:text-primary">{t(m.group)}</a></Show></h3>
                  <div class="mt-3 flex flex-wrap gap-2 border-t border-card-divider pt-3">
                    <For each={m.links}>{(l) => <a href={l.href} class="rounded-xs bg-surface px-2 py-1 text-xs font-medium text-surface-foreground transition-colors hover:bg-surface-hover hover:text-primary">{t(l.title)}</a>}</For>
                  </div>
                </section>
              )}
            </For>
          </div>
        </section>
      </div>
    </Errored>
  );
}
