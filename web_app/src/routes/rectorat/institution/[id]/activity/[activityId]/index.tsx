import { Title } from '@solidjs/meta';
import type { RouteDefinition } from '@solidjs/router';
import { useParams } from '@solidjs/router';
import { Errored, For, Show, createMemo } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import ChartJs from '../../../../../../components/chart/ChartJs';
import { ChartCard, RankCard } from '../../../../../../components/chart/ChartPanels';
import Kpi from '../../../../../../components/chart/Kpi';
import LockStatus from '../../../../../../components/student/LockStatus';
import PageHeader from '../../../../../../components/student/PageHeader';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../../../../../components/ui/table';
import { formatNumber, t } from '../../../../../../i18n';
import { funnelSpec, summarizeActivity } from '../../../../../../lib/activity-analytics';
import { CHILD_COLUMNS, DETAIL } from '../../../../../../lib/crud-views';
import { getInstitutionActivityDetail } from '../../../../../../lib/institution-data';

export const route = {
  preload: ({ params }) => {
    void getInstitutionActivityDetail(params.id as string, params.activityId as string);
  },
} satisfies RouteDefinition;

const intFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 0, minimumFractionDigits: 0 });

/** Read-only unit activity (semester campaign) detail for rectorat: KPIs, charts, metadata, decrees, and classes. */
export default function InstitutionActivityDetail() {
  const params = useParams();
  const data = createMemo(() => getInstitutionActivityDetail(params.id as string, params.activityId as string));
  const title = () => String(data().activity?.name ?? t('menu.rectorat.activityUnitList'));
  const instBase = () => `/rectorat/institution/${encodeURIComponent(params.id as string)}`;
  const backHref = () => {
    const unitId = data().activity?.unit_id;
    return unitId ? `${instBase()}/activity?unit=${encodeURIComponent(String(unitId))}` : `${instBase()}/activity`;
  };
  const teachesHref = () => {
    const unitId = data().activity?.unit_id;
    const actId = data().activity?.id;
    const qs = new URLSearchParams();
    if (unitId) qs.set('unit', String(unitId));
    if (actId) qs.set('activity', String(actId));
    const q = qs.toString();
    return q ? `${instBase()}/teach?${q}` : `${instBase()}/teach`;
  };
  const summary = createMemo(() =>
    summarizeActivity(data().activity ?? {}, data().teaches, {
      target: t('cd.fStudentTarget'),
      candidates: t('cd.fCandidates'),
      passed: t('cd.fCandidatesPass'),
      enrolled: t('cd.fBecameStudent'),
      transfer: t('cd.fTransfer'),
      locked: t('rt.nilaiTerkunciFinal'),
      open: t('rt.inputNilaiTerbuka'),
    }),
  );
  const showClassCodeChart = createMemo(() => {
    const s = summary();
    return s.byClassCode.length > 1 || (s.byClassCode.length === 1 && s.topEnrolled.length === 0);
  });
  const hasCharts = createMemo(() => {
    const s = summary();
    return s.funnel !== null || s.lockStatus.length > 0 || s.topEnrolled.length > 0 || showClassCodeChart();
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
              <a href={teachesHref()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
                {t('menu.rectorat.teachActivityList')}
              </a>
            </>
          }
        />

        <section class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <Kpi
            label={t('menu.rectorat.teachActivityList')}
            value={intFmt(summary().teachCount)}
            caption={
              summary().teachCount > 0
                ? t('rt.terkunciTerbuka', { locked: summary().lockedCount, open: summary().openCount })
                : undefined
            }
          />
          <Kpi
            label={t('cd.teachMembers')}
            value={
              summary().totalCapacity
                ? `${intFmt(summary().totalEnrolled)} / ${intFmt(summary().totalCapacity as number)}`
                : intFmt(summary().totalEnrolled)
            }
            caption={
              summary().occupancyPct !== null && summary().totalCapacity !== null
                ? t('rt.dariKapasitas', { pct: summary().occupancyPct as number, max: intFmt(summary().totalCapacity as number) })
                : undefined
            }
          />
          <Kpi
            label={t('rt.totalSKS')}
            value={formatNumber(summary().totalCredits, { maximumFractionDigits: 2 })}
            caption={`${intFmt(data().decrees.length)} ${t('cd.teachDecrees')}`}
          />
          <Kpi
            label={t('rt.targetMahasiswa')}
            value={
              summary().studentTarget
                ? `${intFmt(summary().becameStudent)} / ${intFmt(summary().studentTarget as number)}`
                : summary().becameStudent > 0
                  ? intFmt(summary().becameStudent)
                  : '-'
            }
            caption={
              summary().targetPct !== null
                ? t('rt.capaianPersen', { pct: summary().targetPct as number })
                : undefined
            }
          />
        </section>

        <Show when={hasCharts()}>
          <div class="grid gap-6 lg:grid-cols-2">
            <Show when={summary().funnel}>
              {(funnel) => (
                <ChartCard
                  title={t('rt.corongKonversiCapaianKuota')}
                  hint={t('rt.tahapanAlurSeleksiDariPendaftaranHingga')}
                >
                  <ChartJs
                    ariaLabel={t('rt.corongKonversiCapaianKuota')}
                    height={240}
                    spec={funnelSpec(funnel(), t('rt.totalMahasiswa'), intFmt)}
                  />
                </ChartCard>
              )}
            </Show>

            <RankCard
              title={t('rt.statusPenguncianKelas')}
              hint={
                summary().teachCount > 0
                  ? t('rt.terkunciTerbuka', { locked: summary().lockedCount, open: summary().openCount })
                  : undefined
              }
              items={summary().lockStatus}
            />

            <RankCard
              title={t('rt.pesertaPerKelas')}
              hint={t('rt.pesertaPerKelasHint')}
              items={summary().topEnrolled}
              kind="bar"
              limit={12}
            />

            <Show when={showClassCodeChart()}>
              <RankCard
                title={t('rt.kelasPerKodeKelas')}
                items={summary().byClassCode}
                kind={summary().byClassCode.length > 6 ? 'bar' : 'doughnut'}
                limit={12}
              />
            </Show>
          </div>
        </Show>

        <section class="rounded-xs border border-card-line bg-card px-5 py-2 shadow-2xs">
          <dl class="divide-y divide-card-divider">
            <For each={DETAIL.activity}>
              {(c) => (
                <div class="py-2.5 sm:grid sm:grid-cols-3 sm:gap-4">
                  <dt class="text-sm text-muted-foreground-1">{t(c.label)}</dt>
                  <dd class="mt-1 text-sm text-foreground sm:col-span-2 sm:mt-0">{c.cell(data().activity ?? {})}</dd>
                </div>
              )}
            </For>
          </dl>
        </section>

        <section class="rounded-xs border border-card-line bg-card shadow-2xs">
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-card-line px-5 py-4">
            <h2 class="font-semibold text-foreground">{t('cd.teachDecrees')}</h2>
            <p class="text-sm text-muted-foreground-1">{data().decrees.length}</p>
          </div>
          <Show
            when={data().decrees.length > 0}
            fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
          >
            <Table>
              <TableHeader>
                <TableRow>
                  <For each={CHILD_COLUMNS.teachDecree}>{(c) => <TableHead>{t(c.label)}</TableHead>}</For>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={data().decrees}>
                  {(d) => (
                    <TableRow>
                      <For each={CHILD_COLUMNS.teachDecree}>
                        {(c, i) => <TableCell class={i() === 0 ? 'font-medium' : undefined} label={t(c.label)}>{c.cell(d)}</TableCell>}
                      </For>
                    </TableRow>
                  )}
                </For>
              </TableBody>
            </Table>
          </Show>
        </section>

        <section class="rounded-xs border border-card-line bg-card shadow-2xs">
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-card-line px-5 py-4">
            <h2 class="font-semibold text-foreground">{t('menu.rectorat.teachActivityList')}</h2>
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
                  <TableHead>{t('cd.teachClassCode')}</TableHead>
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
                      <TableCell label={t('cd.teachClassCode')}>
                        <Show when={r.class_code?.id ?? r.class_code_id} fallback={r.class_code?.name ?? '-'}>
                          {(cid) => (
                            <a
                              href={`${instBase()}/class-code/${encodeURIComponent(String(cid()))}`}
                              class="text-primary hover:underline"
                            >
                              {r.class_code?.name ?? String(cid())}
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
