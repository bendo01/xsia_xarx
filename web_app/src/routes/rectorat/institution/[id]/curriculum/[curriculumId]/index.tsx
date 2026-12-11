import { Title } from '@solidjs/meta';
import type { RouteDefinition } from '@solidjs/router';
import { useParams } from '@solidjs/router';
import { Errored, For, Show, createMemo } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import PageHeader from '../../../../../../components/student/PageHeader';
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from '../../../../../../components/ui/table';
import { t } from '../../../../../../i18n';
import { CHILD_COLUMNS, DETAIL } from '../../../../../../lib/crud-views';
import { getInstitutionCurriculumDetail } from '../../../../../../lib/institution-data';

export const route = {
  preload: ({ params }) => {
    void getInstitutionCurriculumDetail(params.id as string, params.curriculumId as string);
  },
} satisfies RouteDefinition;

/** Read-only curriculum detail for rectorat: metadata and the list of courses in the curriculum. */
export default function InstitutionCurriculumDetail() {
  const params = useParams();
  const data = createMemo(() => getInstitutionCurriculumDetail(params.id as string, params.curriculumId as string));
  const title = () => String(data().curriculum?.name ?? t('menu.rectorat.curriculumList'));
  const unitName = () => String(data().curriculum?.unit?.name ?? '');
  const instBase = () => `/rectorat/institution/${encodeURIComponent(params.id as string)}`;
  const backHref = () => {
    const base = `${instBase()}/curriculum`;
    const unitId = data().curriculum?.unit_id;
    return unitId ? `${base}?unit=${encodeURIComponent(String(unitId))}` : base;
  };
  const totalCredits = () =>
    data().details.reduce((sum, d) => sum + (Number(d.credit ?? d.course?.total_credit) || 0), 0);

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
          description={unitName() || undefined}
          actions={
            <a href={backHref()} class="rounded-xs border border-layer-line bg-layer px-3 py-1.5 text-sm font-medium hover:bg-layer-hover">
              {t('cd.back')}
            </a>
          }
        />

        <section class="rounded-xs border border-card-line bg-card px-5 py-2 shadow-2xs">
          <dl class="divide-y divide-card-divider">
            <For each={DETAIL.curriculum}>
              {(c) => (
                <div class="py-2.5 sm:grid sm:grid-cols-3 sm:gap-4">
                  <dt class="text-sm text-muted-foreground-1">{t(c.label)}</dt>
                  <dd class="mt-1 text-sm text-foreground sm:col-span-2 sm:mt-0">{c.cell(data().curriculum ?? {})}</dd>
                </div>
              )}
            </For>
          </dl>
        </section>

        <section class="rounded-xs border border-card-line bg-card shadow-2xs">
          <div class="flex flex-wrap items-center justify-between gap-2 border-b border-card-line px-5 py-4">
            <h2 class="font-semibold text-foreground">{t('cd.curriculumCourses')}</h2>
            <p class="text-sm text-muted-foreground-1">
              {data().details.length} · {totalCredits()} {t('st.sks')}
            </p>
          </div>
          <Show
            when={data().details.length > 0}
            fallback={<p class="p-8 text-center text-sm text-muted-foreground-1">{t('cd.noRecords')}</p>}
          >
            <Table>
              <TableHeader>
                <TableRow>
                  <For each={CHILD_COLUMNS.curriculumDetail}>{(c) => <TableHead>{t(c.label)}</TableHead>}</For>
                  <TableHead>{t('cd.fVariety')}</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                <For each={data().details}>
                  {(r) => (
                    <TableRow>
                      <For each={CHILD_COLUMNS.curriculumDetail}>
                        {(c, i) => (
                          <TableCell class={i() === 0 ? 'font-mono font-medium' : undefined} label={t(c.label)}>
                            <Show when={i() === 1 ? String(r.course?.id ?? r.course_id ?? '') : ''} fallback={c.cell(r)}>
                              {(cid) => (
                                <a
                                  href={`${instBase()}/course/${encodeURIComponent(cid())}`}
                                  class="font-medium text-primary hover:underline"
                                >
                                  {c.cell(r)}
                                </a>
                              )}
                            </Show>
                          </TableCell>
                        )}
                      </For>
                      <TableCell label={t('cd.fVariety')}>{String(r.course?.variety?.name ?? '-')}</TableCell>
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
