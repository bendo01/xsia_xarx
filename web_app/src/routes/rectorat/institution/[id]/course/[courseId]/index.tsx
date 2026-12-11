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
import { Badge } from '../../../../../../components/ui/badge';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../../../../../components/ui/table';
import { formatNumber, t } from '../../../../../../i18n';
import { slicesSpec } from '../../../../../../lib/chart-specs';
import { getInstitutionCourseDetail } from '../../../../../../lib/institution-data';
import type { Slice } from '../../../../../../lib/unit-dashboard';

export const route = {
  preload: ({ params }) => {
    void getInstitutionCourseDetail(params.id as string, params.courseId as string);
  },
} satisfies RouteDefinition;

const card = 'rounded-xs border border-card-line bg-card shadow-2xs';
const day = (v: unknown) => (typeof v === 'string' && v ? v.slice(0, 10) : '-');
const period = (a: unknown, b: unknown) => (!a && !b ? '-' : `${day(a)} – ${b ? day(b) : '…'}`);
const num = (v: unknown) => (v === null || v === undefined || v === '' || !Number.isFinite(Number(v)) ? 0 : Number(v));
const sksFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 2 });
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

/** Read-only course (mata kuliah) detail for rectorat: KPIs, charts, metadata, learning/evaluation plans, and classes. */
export default function InstitutionCourseDetail() {
  const params = useParams();
  const data = createMemo(() => getInstitutionCourseDetail(params.id as string, params.courseId as string));
  const course = () => data().course;
  const instBase = () => `/rectorat/institution/${encodeURIComponent(params.id as string)}`;
  const title = () =>
    [course().code, course().name].filter(Boolean).join(' · ') || t('menu.rectorat.courseList');
  const description = () =>
    [data().unitName, course().variety_name].filter(Boolean).join(' · ') || undefined;
  const backHref = () =>
    data().unitId ? `${instBase()}/course?unit=${encodeURIComponent(data().unitId)}` : `${instBase()}/course`;

  const creditSlices = createMemo<Slice[]>(() => {
    const c = course();
    return [
      { name: t('cd.fLecture'), value: num(c.lecture_credit) },
      { name: t('cd.fPractice'), value: num(c.practice_credit) },
      { name: t('cd.fFieldPractice'), value: num(c.field_practice_credit) },
      { name: t('cd.fSimulation'), value: num(c.simulation_credit) },
    ].filter((s) => s.value > 0);
  });

  const evalWeightSlices = createMemo<Slice[]>(() =>
    data()
      .evaluationPlannings.map((e) => ({ name: String(e.name ?? e.evaluation_type_name ?? '-'), value: num(e.percentage) }))
      .filter((s) => s.value > 0),
  );
  const totalEvalWeight = createMemo(() =>
    data().evaluationPlannings.reduce((sum, e) => sum + num(e.percentage), 0),
  );
  const totalEnrolled = createMemo(() =>
    data().teaches.reduce((sum, r) => sum + num(r.enrolled_count), 0),
  );
  const materials = createMemo(() => [
    { label: t('cd.fHasUnit'), present: !!course().has_unit },
    { label: t('cd.fHasSyllabus'), present: !!course().has_syllabus },
    { label: t('cd.fHasMaterial'), present: !!course().has_material },
    { label: t('cd.fHasPractice'), present: !!course().has_practice },
    { label: t('cd.fHasDictation'), present: !!course().has_dictation },
  ]);
  const hasCharts = createMemo(() => creditSlices().length > 0 || evalWeightSlices().length > 0);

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
            <a href={backHref()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
              {t('cd.back')}
            </a>
          }
        />

        <section class="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <Kpi
            label={t('cd.fTotal')}
            value={course().total_credit !== null && course().total_credit !== undefined ? sksFmt(num(course().total_credit)) : '-'}
            caption={course().variety_name || undefined}
          />
          <Kpi
            label={t('cd.learnPlannings')}
            value={formatNumber(data().learnPlannings.length)}
          />
          <Kpi
            label={t('cd.evalPlannings')}
            value={data().evaluationPlannings.length > 0 ? pctFmt(totalEvalWeight()) : '0'}
            caption={t('rt.jumlahKomponen', { count: data().evaluationPlannings.length })}
          />
          <Kpi
            label={t('menu.rectorat.teachActivityList')}
            value={formatNumber(data().teaches.length)}
            caption={
              totalEnrolled() > 0
                ? t('rt.totalPeserta', { count: formatNumber(totalEnrolled()) })
                : undefined
            }
          />
        </section>

        <Show when={hasCharts()}>
          <div class="grid gap-6 lg:grid-cols-2">
            <RankCard
              title={t('rt.komposisiSks')}
              hint={`${t('cd.fTotal')}: ${sksFmt(num(course().total_credit))}`}
              items={creditSlices()}
              decimals={2}
            />

            <Show when={evalWeightSlices().length > 0}>
              <ChartCard
                title={t('cd.evalPlannings')}
                hint={`${t('cd.totalWeight')}: ${pctFmt(totalEvalWeight())}`}
              >
                <ChartJs
                  ariaLabel={t('cd.evalPlannings')}
                  height={240}
                  spec={slicesSpec(evalWeightSlices(), 'doughnut', {
                    label: t('cd.evalPlannings'),
                    format: pctFmt,
                    precision: 1,
                  })}
                />
              </ChartCard>
            </Show>
          </div>
        </Show>

        <SectionCard title={t('rt.basicInformation')}>
          <div class="px-5 py-2">
            <dl class="divide-y divide-card-divider">
              <Field label={t('cd.fCode')}>
                <span class="font-mono">{course().code ?? '-'}</span>
              </Field>
              <Field label={t('cd.fName')}>{course().name ?? '-'}</Field>
              <Field label={t('cd.fVariety')}>{course().variety_name ?? '-'}</Field>
              <Field label={t('cd.fGroup')}>{course().group_name ?? '-'}</Field>
              <Field label={t('cd.fCompetence')}>{course().competence_name ?? '-'}</Field>
              <Field label={t('cd.fMethod')}>{course().implementation_method || '-'}</Field>
              <Field label={t('cd.fTotal')}>{course().total_credit ?? '-'}</Field>
              <Field label={t('cd.fLecture')}>{course().lecture_credit ?? '-'}</Field>
              <Field label={t('cd.fPractice')}>{course().practice_credit ?? '-'}</Field>
              <Field label={t('cd.fFieldPractice')}>{course().field_practice_credit ?? '-'}</Field>
              <Field label={t('cd.fSimulation')}>{course().simulation_credit ?? '-'}</Field>
              <Field label={t('cd.fStartDate')}>{period(course().start_date, course().end_date)}</Field>
              <Field label={t('rt.kelengkapanPerangkat')}>
                <div class="flex flex-wrap gap-1.5">
                  <For each={materials()}>
                    {(m) => (
                      <Badge variant={m.present ? 'default' : 'outline'}>
                        {m.present ? `✓ ${m.label}` : m.label}
                      </Badge>
                    )}
                  </For>
                </div>
              </Field>
            </dl>
          </div>
        </SectionCard>

        <div class="grid gap-6 lg:grid-cols-2">
          <SectionCard
            title={t('cd.evalPlannings')}
            count={data().evaluationPlannings.length > 0 ? pctFmt(totalEvalWeight()) : 0}
          >
            <Show
              when={data().evaluationPlannings.length > 0}
              fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
            >
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>{t('cd.fName')}</TableHead>
                    <TableHead>{t('cd.fEvalType')}</TableHead>
                    <TableHead class="text-end">{t('cd.fPercentage')}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  <For each={data().evaluationPlannings}>
                    {(e) => (
                      <TableRow>
                        <TableCell class="font-medium" label={t('cd.fName')}>
                          <div>{e.name ?? '-'}</div>
                          <Show when={e.decription_indonesian}>
                            {(desc) => <p class="mt-0.5 text-xs font-normal text-muted-foreground-1">{desc()}</p>}
                          </Show>
                        </TableCell>
                        <TableCell label={t('cd.fEvalType')}>{e.evaluation_type_name ?? '-'}</TableCell>
                        <TableCell class="text-end font-mono" label={t('cd.fPercentage')}>
                          {pctFmt(num(e.percentage))}
                        </TableCell>
                      </TableRow>
                    )}
                  </For>
                </TableBody>
              </Table>
            </Show>
          </SectionCard>

          <SectionCard title={t('cd.learnPlannings')} count={data().learnPlannings.length}>
            <Show
              when={data().learnPlannings.length > 0}
              fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
            >
              <Table>
                <TableHeader>
                  <TableRow>
                    <TableHead>{t('cd.fCode')}</TableHead>
                    <TableHead>{t('cd.fName')}</TableHead>
                    <TableHead>{t('cd.fDescId')}</TableHead>
                  </TableRow>
                </TableHeader>
                <TableBody>
                  <For each={data().learnPlannings}>
                    {(lp) => (
                      <TableRow>
                        <TableCell class="font-mono" label={t('cd.fCode')}>{lp.code ?? '-'}</TableCell>
                        <TableCell class="font-medium" label={t('cd.fName')}>{lp.name ?? '-'}</TableCell>
                        <TableCell label={t('cd.fDescId')}>{lp.decription_indonesian || '-'}</TableCell>
                      </TableRow>
                    )}
                  </For>
                </TableBody>
              </Table>
            </Show>
          </SectionCard>
        </div>

        <SectionCard title={t('menu.rectorat.teachActivityList')} count={data().teaches.length}>
          <Show
            when={data().teaches.length > 0}
            fallback={<p class="p-6 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
          >
            <Table>
              <TableHeader>
                <TableRow>
                  <TableHead>{t('cd.fActivity')}</TableHead>
                  <TableHead>{t('cd.teachClassCode')}</TableHead>
                  <TableHead>{t('cd.teachMembers')}</TableHead>
                  <TableHead>{t('st.lockStatus')}</TableHead>
                  <TableHead class="text-end">{t('cd.aksi')}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={data().teaches}>
                  {(r) => (
                    <TableRow>
                      <TableCell class="font-medium" label={t('cd.fActivity')}>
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
        </SectionCard>
      </div>
    </Errored>
  );
}
