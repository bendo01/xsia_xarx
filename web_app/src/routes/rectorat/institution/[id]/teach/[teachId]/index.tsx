import { Title } from '@solidjs/meta';
import type { RouteDefinition } from '@solidjs/router';
import { useParams } from '@solidjs/router';
import type { JSX } from '@solidjs/web';
import { Errored, For, Show, createMemo } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import ChartJs from '../../../../../../components/chart/ChartJs';
import { ChartCard, RankCard } from '../../../../../../components/chart/ChartPanels';
import Kpi from '../../../../../../components/chart/Kpi';
import LockStatus from '../../../../../../components/student/LockStatus';
import PageHeader from '../../../../../../components/student/PageHeader';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../../../../../components/ui/table';
import { formatNumber, t } from '../../../../../../i18n';
import { slicesSpec } from '../../../../../../lib/chart-specs';
import { CHILD_COLUMNS } from '../../../../../../lib/crud-views';
import { getInstitutionTeachDetail } from '../../../../../../lib/institution-data';
import { lecturerSessionsSpec, markBucketsSpec, summarizeTeach } from '../../../../../../lib/teach-analytics';

export const route = {
  preload: ({ params }) => {
    void getInstitutionTeachDetail(params.id as string, params.teachId as string);
  },
} satisfies RouteDefinition;

const card = 'rounded-xs border border-card-line bg-card shadow-2xs';
const day = (v: unknown) => (typeof v === 'string' && v ? v.slice(0, 10) : '-');
const period = (a: unknown, b: unknown) => (!a && !b ? '-' : `${day(a)} – ${b ? day(b) : '…'}`);
const dec1 = (n: number) => formatNumber(n, { maximumFractionDigits: 1, minimumFractionDigits: 1 });
const intFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 0, minimumFractionDigits: 0 });
const pctFmt = (n: number) => `${formatNumber(n, { maximumFractionDigits: 1 })}%`;

function Field(props: { label: string; children: JSX.Element }) {
  return (
    <div class="py-2.5 sm:grid sm:grid-cols-3 sm:gap-4">
      <dt class="text-sm text-muted-foreground-1">{props.label}</dt>
      <dd class="mt-1 text-sm text-foreground sm:col-span-2 sm:mt-0">{props.children}</dd>
    </div>
  );
}

function SectionCard(props: { title: string; count?: number | string; children: JSX.Element }) {
  return (
    <section class={card}>
      <div class="flex flex-wrap items-center justify-between gap-2 border-b border-card-line px-5 py-4">
        <h2 class="font-semibold text-foreground">{props.title}</h2>
        <Show when={props.count !== undefined}>
          <p class="text-sm text-muted-foreground-1">{props.count}</p>
        </Show>
      </div>
      {props.children}
    </section>
  );
}

/** Read-only teaching class detail for rectorat: KPIs, charts, metadata, schedules, evaluations, lecturers, and students. */
export default function InstitutionTeachDetail() {
  const params = useParams();
  const data = createMemo(() => getInstitutionTeachDetail(params.id as string, params.teachId as string));
  const teach = () => data().teach;
  const instBase = () => `/rectorat/institution/${encodeURIComponent(params.id as string)}`;
  const title = () =>
    `${teach().course?.code ?? ''} ${teach().course?.name ?? teach().name ?? ''}`.trim() ||
    t('menu.rectorat.teachActivityList');
  const description = () => [data().unitName, teach().class_code?.name].filter(Boolean).join(' · ') || undefined;
  const activityId = () => teach().activity?.id ?? teach().activity_id ?? '';
  const activityHref = () => (activityId() ? `${instBase()}/activity/${encodeURIComponent(String(activityId()))}` : '');
  const classCodeId = () => teach().class_code?.id ?? teach().class_code_id ?? '';
  const classCodeHref = () => (classCodeId() ? `${instBase()}/class-code/${encodeURIComponent(String(classCodeId()))}` : '');
  const courseId = () => teach().course?.id ?? teach().course_id ?? '';
  const courseHref = () => (courseId() ? `${instBase()}/course/${encodeURIComponent(String(courseId()))}` : '');
  const teachesHref = () => {
    const qs = new URLSearchParams();
    if (data().unitId) qs.set('unit', data().unitId);
    if (activityId()) qs.set('activity', String(activityId()));
    const q = qs.toString();
    return q ? `${instBase()}/teach?${q}` : `${instBase()}/teach`;
  };
  const scheduleCtx = createMemo(() => ({ ...data().scheduleNames, _text: { unknownWeekday: `⚠ ${t('cd.weekdayUnknown')}` } }));
  const lecturers = () => (teach().teach_lecturers ?? []) as any[];
  const students = () => (teach().detail_activities ?? []) as any[];
  const evals = createMemo(() =>
    ((teach().teach_evaluations ?? []) as any[]).slice().sort((a, b) => (a.thread ?? 0) - (b.thread ?? 0)),
  );
  const summary = createMemo(() => summarizeTeach(teach(), { ungradedLabel: t('rt.belumDinilai') }));
  const occupancySlices = createMemo(() => {
    const s = summary();
    if (!s.capacity || s.gradeDistribution.length > 0 || s.markBuckets) return [];
    const remaining = Math.max(0, s.capacity - s.enrolled);
    return [
      { name: t('rt.kursiTerisi'), value: s.enrolled },
      { name: t('rt.sisaKuota'), value: remaining },
    ].filter((r) => r.value > 0);
  });
  const hasCharts = createMemo(() => {
    const s = summary();
    return (
      s.gradeDistribution.length > 0 ||
      s.markBuckets !== null ||
      s.evaluationWeights.length > 0 ||
      s.lecturerSessions !== null ||
      s.componentAverages.length > 0 ||
      occupancySlices().length > 0
    );
  });
  const decreeText = () => {
    const d = teach().teach_decree;
    if (!d) return '-';
    return [d.decree_number, d.decree_date ? day(d.decree_date) : ''].filter(Boolean).join(' · ') || '-';
  };

  return (
    <Errored
      fallback={(err) => (
        <div role="alert" class="rounded-xs border border-destructive/30 bg-destructive/10 p-4 text-sm text-destructive">
          <p>{(err() as Error).message}</p>
        </div>
      )}
    >
      <Title>{`${title()} - ${env.VITE_APP_NAME}`}</Title>
      <div class="space-y-6">
        <PageHeader
          title={title()}
          description={description()}
          actions={
            <>
              <LockStatus locked={!!teach().is_lock} />
              <Show when={activityHref()}>
                {(href) => (
                  <a href={href()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
                    {t('cd.fActivity')}
                  </a>
                )}
              </Show>
              <a href={teachesHref()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
                {t('menu.rectorat.teachActivityList')}
              </a>
            </>
          }
        />

        <section class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <Kpi
            label={t('cd.teachMembers')}
            value={
              summary().capacity
                ? `${intFmt(summary().enrolled)} / ${intFmt(summary().capacity as number)}`
                : intFmt(summary().enrolled)
            }
            caption={
              summary().occupancyPct !== null && summary().capacity !== null
                ? t('rt.dariKapasitas', { pct: summary().occupancyPct as number, max: intFmt(summary().capacity as number) })
                : undefined
            }
          />
          <Kpi
            label={t('rt.rataRataNilai')}
            value={summary().avgMark !== null ? dec1(summary().avgMark as number) : '-'}
            caption={
              students().length > 0
                ? t('rt.dinilaiDari', { graded: summary().gradedCount, total: students().length })
                : undefined
            }
          />
          <Kpi
            label={t('rt.realisasiPertemuan')}
            value={
              summary().plannedSessions > 0 || summary().realizedSessions > 0
                ? `${intFmt(summary().realizedSessions)} / ${intFmt(summary().plannedSessions)}`
                : '-'
            }
            caption={
              summary().sessionPct !== null
                ? t('rt.realisasiPersen', { pct: summary().sessionPct as number })
                : undefined
            }
          />
          <Kpi
            label={t('cd.totalWeight')}
            value={pctFmt(summary().totalWeight)}
            caption={t('rt.jumlahKomponen', { count: evals().length })}
          />
        </section>

        <Show when={hasCharts()}>
          <div class="grid gap-6 lg:grid-cols-2">
            <RankCard
              title={t('rt.distribusiNilaiHuruf')}
              hint={t('rt.distribusiNilaiHurufHint')}
              items={summary().gradeDistribution}
            />

            <Show when={summary().markBuckets}>
              {(buckets) => (
                <ChartCard
                  title={t('rt.sebaranNilaiAngka')}
                  hint={
                    summary().minMark !== null && summary().avgMark !== null && summary().maxMark !== null
                      ? t('rt.sebaranNilaiAngkaHint', {
                          min: dec1(summary().minMark as number),
                          avg: dec1(summary().avgMark as number),
                          max: dec1(summary().maxMark as number),
                        })
                      : undefined
                  }
                >
                  <ChartJs
                    ariaLabel={t('rt.sebaranNilaiAngka')}
                    height={240}
                    spec={markBucketsSpec(buckets(), t('cd.teachMembers'), intFmt)}
                  />
                </ChartCard>
              )}
            </Show>

            <Show when={summary().evaluationWeights.length > 0}>
              <ChartCard
                title={t('rt.bobotKomponenEvaluasi')}
                hint={`${t('cd.totalWeight')}: ${pctFmt(summary().totalWeight)}`}
              >
                <ChartJs
                  ariaLabel={t('rt.bobotKomponenEvaluasi')}
                  height={240}
                  spec={slicesSpec(summary().evaluationWeights, 'doughnut', {
                    label: t('rt.bobotKomponenEvaluasi'),
                    format: pctFmt,
                    precision: 1,
                  })}
                />
              </ChartCard>
            </Show>

            <Show when={summary().lecturerSessions}>
              {(sessions) => (
                <ChartCard title={t('rt.rencanaVsRealisasiPertemuan')}>
                  <ChartJs
                    ariaLabel={t('rt.rencanaVsRealisasiPertemuan')}
                    height={sessions().labels.length > 3 ? Math.min(380, 72 + sessions().labels.length * 40) : 240}
                    spec={lecturerSessionsSpec(sessions(), t('lc.plannedSessions'), t('lc.realizedSessions'), intFmt)}
                  />
                </ChartCard>
              )}
            </Show>

            <RankCard
              title={t('rt.rataRataPerKomponen')}
              items={summary().componentAverages}
              kind="bar"
              yMax={100}
              decimals={1}
            />

            <RankCard
              title={t('rt.keterisianKelas')}
              hint={
                summary().occupancyPct !== null && summary().capacity !== null
                  ? t('rt.dariKapasitas', { pct: summary().occupancyPct as number, max: intFmt(summary().capacity as number) })
                  : undefined
              }
              items={occupancySlices()}
            />
          </div>
        </Show>

        <SectionCard title={t('rt.basicInformation')}>
          <div class="px-5 py-2">
            <dl class="divide-y divide-card-divider">
              <Field label={t('cd.teachCourse')}>
                <Show
                  when={courseHref()}
                  fallback={`${teach().course?.code ? `${teach().course.code} · ` : ''}${teach().course?.name ?? teach().name ?? '-'}`}
                >
                  {(href) => (
                    <a href={href()} class="text-primary hover:underline">
                      {teach().course?.code ? `${teach().course.code} · ` : ''}
                      {teach().course?.name ?? teach().name ?? String(courseId())}
                    </a>
                  )}
                </Show>
              </Field>
              <Field label={t('cd.teachClassCode')}>
                <Show when={classCodeHref()} fallback={teach().class_code?.name ?? '-'}>
                  {(href) => (
                    <a href={href()} class="text-primary hover:underline">
                      {teach().class_code?.name ?? String(classCodeId())}
                    </a>
                  )}
                </Show>
              </Field>
              <Field label={t('cd.fActivity')}>
                <Show when={activityHref()} fallback={teach().activity?.name ?? '-'}>
                  {(href) => (
                    <a href={href()} class="text-primary hover:underline">
                      {teach().activity?.name ?? String(activityId())}
                    </a>
                  )}
                </Show>
              </Field>
              <Field label={t('cd.fCredit')}>{teach().course?.total_credit ?? '-'}</Field>
              <Field label={t('cd.fStartDate')}>{period(teach().start_date, teach().end_date)}</Field>
              <Show when={teach().practice_start_date || teach().practice_end_date}>
                <Field label={t('cd.fPracticeStart')}>{period(teach().practice_start_date, teach().practice_end_date)}</Field>
              </Show>
              <Field label={t('cd.fDecreeEntity')}>{decreeText()}</Field>
              <Show when={teach().encounter_category?.name}>
                {(name) => <Field label={t('cd.fEncounter')}>{name()}</Field>}
              </Show>
              <Show when={teach().scope?.name}>
                {(name) => <Field label={t('cd.fScope')}>{name()}</Field>}
              </Show>
              <Field label={t('cd.fCapacity')}>{teach().max_member ?? '-'}</Field>
              <Field label={t('cd.teachMembers')}>{summary().enrolled}</Field>
              <Field label={t('st.lockStatus')}><LockStatus locked={!!teach().is_lock} /></Field>
              <Show when={teach().description}>
                {(desc) => <Field label={t('cd.fDescription')}>{desc()}</Field>}
              </Show>
            </dl>
          </div>
        </SectionCard>

        <div class="grid gap-6 lg:grid-cols-2">
          <SectionCard title={t('cd.teachSchedules')} count={data().schedules.length}>
            <Show
              when={data().schedules.length > 0}
              fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
            >
              <Table>
                <TableHeader>
                  <TableRow>
                    <For each={CHILD_COLUMNS.teachSchedule}>{(c) => <TableHead>{t(c.label)}</TableHead>}</For>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  <For each={data().schedules}>
                    {(s) => (
                      <TableRow>
                        <For each={CHILD_COLUMNS.teachSchedule}>
                          {(c, i) => (
                            <TableCell class={i() === 0 ? 'font-medium' : undefined} label={t(c.label)}>
                              {c.cell(s, scheduleCtx())}
                            </TableCell>
                          )}
                        </For>
                      </TableRow>
                    )}
                  </For>
                </TableBody>
              </Table>
            </Show>
          </SectionCard>

          <SectionCard title={t('cd.teachEvaluation')} count={`${pctFmt(summary().totalWeight)}`}>
            <Show
              when={evals().length > 0}
              fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('lc.gradeNoComponents')}</p>}
            >
              <ul class="divide-y divide-card-divider">
                <For each={evals()}>
                  {(e) => (
                    <li class="flex items-center justify-between gap-2 px-5 py-2.5 text-sm">
                      <span class="font-medium">{e.name}</span>
                      <span class="font-mono">{formatNumber(Number(e.evaluation_weight) || 0)}%</span>
                    </li>
                  )}
                </For>
              </ul>
            </Show>
          </SectionCard>
        </div>

        <SectionCard title={t('cd.teachLecturers')} count={lecturers().length}>
          <Show
            when={lecturers().length > 0}
            fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
          >
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{t('cd.fName')}</TableHead>
                  <TableHead>{t('lc.plannedSessions')}</TableHead>
                  <TableHead>{t('lc.realizedSessions')}</TableHead>
                  <TableHead>{t('cd.fCredit')}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={lecturers()}>
                  {(l) => (
                    <TableRow>
                      <TableCell class="font-medium" label={t('cd.fName')}>
                        <Show when={l.lecturer_id} fallback={l.name ?? l.code ?? '-'}>
                          {(lid) => (
                            <a href={`${instBase()}/lecturer/${encodeURIComponent(String(lid()))}`} class="text-primary hover:underline">
                              {l.name ?? l.code ?? '-'}
                            </a>
                          )}
                        </Show>
                        {l.is_lecturer_home_base ? ' ★' : ''}
                      </TableCell>
                      <TableCell label={t('lc.plannedSessions')}>{l.planning ?? 0}</TableCell>
                      <TableCell label={t('lc.realizedSessions')}>{l.realization ?? 0}</TableCell>
                      <TableCell label={t('cd.fCredit')}>{l.credit ?? '-'}</TableCell>
                    </TableRow>
                  )}
                </For>
              </TableBody>
            </Table>
          </Show>
        </SectionCard>

        <SectionCard title={t('cd.teachMembers')} count={students().length}>
          <Show
            when={students().length > 0}
            fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('lc.belumAdaMahasiswaTerdaftar')}</p>}
          >
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{t('cd.nim')}</TableHead>
                  <TableHead>{t('cd.mahasiswa')}</TableHead>
                  <TableHead>{t('lc.nilaiAkhir')}</TableHead>
                  <TableHead>{t('lc.grade')}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={students()}>
                  {(d) => (
                    <TableRow>
                      <TableCell class="font-mono" label={t('cd.nim')}>{d.student_nim ?? '-'}</TableCell>
                      <TableCell class="font-medium" label={t('cd.mahasiswa')}>
                        <Show when={d.activity_id} fallback={d.student_name ?? d.name ?? '-'}>
                          {(aid) => (
                            <a href={`${instBase()}/student-activity/${encodeURIComponent(String(aid()))}`} class="text-primary hover:underline">
                              {d.student_name ?? d.name ?? '-'}
                            </a>
                          )}
                        </Show>
                      </TableCell>
                      <TableCell label={t('lc.nilaiAkhir')}>{d.mark ?? '-'}</TableCell>
                      <TableCell label={t('lc.grade')}>{d.grade?.alphabet_code ?? d.grade?.name ?? '-'}</TableCell>
                    </TableRow>
                  )}
                </For>
              </TableBody>
            </Table>
          </Show>
        </SectionCard>
      </div>
    </Errored>
  );
}
