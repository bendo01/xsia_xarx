import { Title } from '@solidjs/meta';
import type { RouteDefinition } from '@solidjs/router';
import { useParams } from '@solidjs/router';
import type { JSX } from '@solidjs/web';
import { Errored, For, Show, createMemo } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import { RankCard } from '../../../../../../components/chart/ChartPanels';
import Kpi from '../../../../../../components/chart/Kpi';
import LockStatus from '../../../../../../components/student/LockStatus';
import PageHeader from '../../../../../../components/student/PageHeader';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../../../../../components/ui/table';
import { formatNumber, t } from '../../../../../../i18n';
import { summarizeClassCode } from '../../../../../../lib/class-code-analytics';
import { getInstitutionClassCodeDetail } from '../../../../../../lib/institution-data';

export const route = {
  preload: ({ params }) => {
    void getInstitutionClassCodeDetail(params.id as string, params.classCodeId as string);
  },
} satisfies RouteDefinition;

const card = 'rounded-xs border border-card-line bg-card shadow-2xs';
const day = (v: unknown) => (typeof v === 'string' && v ? v.slice(0, 10) : '-');
const period = (a: unknown, b: unknown) => (!a && !b ? '-' : `${day(a)} – ${b ? day(b) : '…'}`);
const intFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 0, minimumFractionDigits: 0 });

function Field(props: { label: string; children: JSX.Element }) {
  return (
    <div class="py-2.5 sm:grid sm:grid-cols-3 sm:gap-4">
      <dt class="text-sm text-muted-foreground-1">{props.label}</dt>
      <dd class="mt-1 text-sm text-foreground sm:col-span-2 sm:mt-0">{props.children}</dd>
    </div>
  );
}

/** Read-only class code (kelas) detail for rectorat: KPIs, charts, metadata, and scheduled teaching classes. */
export default function InstitutionClassCodeDetail() {
  const params = useParams();
  const data = createMemo(() => getInstitutionClassCodeDetail(params.id as string, params.classCodeId as string));
  const classCode = () => data().classCode;
  const instBase = () => `/rectorat/institution/${encodeURIComponent(params.id as string)}`;
  const title = () => String(classCode().name ?? t('menu.rectorat.classCodeUnitList'));
  const backHref = () =>
    data().unitId ? `${instBase()}/class-code?unit=${encodeURIComponent(data().unitId)}` : `${instBase()}/class-code`;
  const activityId = () => classCode().activity?.id ?? classCode().activity_id ?? '';
  const activityHref = () => (activityId() ? `${instBase()}/activity/${encodeURIComponent(String(activityId()))}` : '');
  const summary = createMemo(() =>
    summarizeClassCode(classCode(), data().teaches, {
      locked: t('rt.nilaiTerkunciFinal'),
      open: t('rt.inputNilaiTerbuka'),
    }),
  );
  const showActivityChart = createMemo(() => summary().byActivity.length > 1);
  const showCreditsChart = createMemo(() => {
    const s = summary();
    return s.creditsByCourse.length > 0 && (s.enrolledByCourse.length === 0 || !showActivityChart());
  });
  const hasCharts = createMemo(() => {
    const s = summary();
    return s.enrolledByCourse.length > 0 || s.lockStatus.length > 0 || showActivityChart() || showCreditsChart();
  });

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
          description={data().unitName || undefined}
          actions={
            <>
              <a href={backHref()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
                {t('cd.back')}
              </a>
              <Show when={activityHref()}>
                {(href) => (
                  <a href={href()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
                    {t('cd.fActivity')}
                  </a>
                )}
              </Show>
            </>
          }
        />

        <section class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <Kpi
            label={t('cd.teachesInThisClass')}
            value={intFmt(summary().teachCount)}
            caption={
              summary().teachCount > 0
                ? t('rt.terkunciTerbuka', { locked: summary().lockedCount, open: summary().openCount })
                : undefined
            }
          />
          <Kpi
            label={t('cd.fCapacity')}
            value={summary().capacity !== null ? intFmt(summary().capacity as number) : '-'}
            caption={
              summary().avgOccupancyPct !== null && summary().capacity !== null
                ? t('rt.dariKapasitas', { pct: summary().avgOccupancyPct as number, max: intFmt(summary().capacity as number) })
                : undefined
            }
          />
          <Kpi
            label={t('cd.teachMembers')}
            value={intFmt(summary().totalEnrolled)}
            caption={
              summary().avgEnrolled !== null && summary().totalEnrolled > 0
                ? t('rt.rataRataPesertaPerMk', { avg: formatNumber(summary().avgEnrolled as number, { maximumFractionDigits: 1 }) })
                : undefined
            }
          />
          <Kpi
            label={t('rt.totalSKS')}
            value={formatNumber(summary().totalCredits, { maximumFractionDigits: 2 })}
            caption={
              summary().activityCount > 0
                ? `${intFmt(summary().activityCount)} ${t('cd.fActivity')}`
                : undefined
            }
          />
        </section>

        <Show when={hasCharts()}>
          <div class="grid gap-6 lg:grid-cols-2">
            <RankCard
              title={t('rt.pesertaPerMataKuliah')}
              hint={
                summary().capacity !== null
                  ? `${t('cd.fCapacity')}: ${intFmt(summary().capacity as number)}`
                  : undefined
              }
              items={summary().enrolledByCourse}
              kind="bar"
              limit={12}
            />

            <RankCard
              title={t('rt.statusPenguncianKelas')}
              hint={
                summary().teachCount > 0
                  ? t('rt.terkunciTerbuka', { locked: summary().lockedCount, open: summary().openCount })
                  : undefined
              }
              items={summary().lockStatus}
            />

            <Show when={showActivityChart()}>
              <RankCard
                title={t('rt.pengajaranPerAktivitas')}
                items={summary().byActivity}
                kind={summary().byActivity.length > 6 ? 'bar' : 'doughnut'}
                limit={12}
              />
            </Show>

            <Show when={showCreditsChart()}>
              <RankCard
                title={t('rt.sksPerMataKuliah')}
                items={summary().creditsByCourse}
                kind="bar"
                decimals={1}
                limit={12}
              />
            </Show>
          </div>
        </Show>

        <section class={[card, 'px-5 py-2']}>
          <dl class="divide-y divide-card-divider">
            <Field label={t('cd.fName')}>{classCode().name ?? '-'}</Field>
            <Field label={t('cd.fClassLetter')}>{classCode().alphabet_code ?? classCode().code ?? '-'}</Field>
            <Field label={t('cd.fClassNumber')}>{classCode().code ?? '-'}</Field>
            <Field label={t('cd.fCapacity')}>{classCode().capacity ?? '-'}</Field>
            <Field label={t('cd.fStartEffective')}>
              {period(classCode().start_effective_date, classCode().end_effective_date)}
            </Field>
            <Field label={t('cd.fActivity')}>
              <Show when={activityHref()} fallback={classCode().activity?.name ?? classCode().activity_name ?? '-'}>
                {(href) => (
                  <a href={href()} class="text-primary hover:underline">
                    {classCode().activity?.name ?? classCode().activity_name ?? String(activityId())}
                  </a>
                )}
              </Show>
            </Field>
          </dl>
        </section>

        <section class={card}>
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-card-line px-5 py-4">
            <h2 class="font-semibold text-foreground">{t('cd.teachesInThisClass')}</h2>
            <p class="text-sm text-muted-foreground-1">{data().teaches.length}</p>
          </div>
          <Show
            when={data().teaches.length > 0}
            fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
          >
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{t('cd.teachCourse')}</TableHead>
                  <TableHead>{t('cd.fActivity')}</TableHead>
                  <TableHead>{t('cd.fCredit')}</TableHead>
                  <TableHead>{t('cd.teachMembers')}</TableHead>
                  <TableHead>{t('st.lockStatus')}</TableHead>
                  <TableHead class="text-end">{t('cd.aksi')}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={data().teaches}>
                  {(r) => (
                    <TableRow>
                      <TableCell class="font-medium" label={t('cd.teachCourse')}>
                        <span class="block font-mono text-xs text-muted-foreground-1">{r.course?.code ?? ''}</span>
                        <a
                          href={`${instBase()}/teach/${encodeURIComponent(String(r.id))}`}
                          class="text-primary hover:underline"
                        >
                          {r.course?.name ?? r.name ?? '-'}
                        </a>
                      </TableCell>
                      <TableCell label={t('cd.fActivity')}>
                        <Show when={r.activity?.id ?? r.activity_id} fallback={r.activity?.name ?? '-'}>
                          {(aid) => (
                            <a
                              href={`${instBase()}/activity/${encodeURIComponent(String(aid()))}`}
                              class="text-primary hover:underline"
                            >
                              {r.activity?.name ?? String(aid())}
                            </a>
                          )}
                        </Show>
                      </TableCell>
                      <TableCell label={t('cd.fCredit')}>{r.course?.total_credit ?? '-'}</TableCell>
                      <TableCell label={t('cd.teachMembers')}>
                        {r.enrolled_count ?? 0}{r.max_member ? ` / ${r.max_member}` : ''}
                      </TableCell>
                      <TableCell label={t('st.lockStatus')}><LockStatus locked={!!r.is_lock} /></TableCell>
                      <TableCell class="text-end" label={t('cd.aksi')}>
                        <a
                          href={`${instBase()}/teach/${encodeURIComponent(String(r.id))}`}
                          class="text-sm font-medium text-primary hover:underline"
                        >
                          {t('cd.detail')}
                        </a>
                      </TableCell>
                    </TableRow>
                  )}
                </For>
              </TableBody>
            </Table>
          </Show>
        </section>
      </div>
    </Errored>
  );
}
