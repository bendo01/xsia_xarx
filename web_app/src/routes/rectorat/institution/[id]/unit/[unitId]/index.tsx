import { Title } from '@solidjs/meta';
import { type RouteDefinition, useParams } from '@solidjs/router';
import { Errored, For, Loading, createMemo, isPending } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import PageHeader from '../../../../../../components/student/PageHeader';
import UnitAnalytics, { UNIT_NAV_LINKS } from '../../../../../../components/unit/UnitAnalytics';
import { t } from '../../../../../../i18n';
import { getUnitDashboard, getUnitDeepAnalytics } from '../../../../../../lib/unit';

export const route = {
  preload: ({ params }) => {
    void getUnitDashboard(params.unitId as string);
    void getUnitDeepAnalytics(params.unitId as string);
  },
} satisfies RouteDefinition;

function DeepUnitAnalytics(props: { unit: Record<string, any>; unitId: string }) {
  const deep = createMemo(() => getUnitDeepAnalytics(props.unitId));
  return <UnitAnalytics unit={props.unit} deep={deep()} />;
}

/** Study-program dashboard (shared in-depth analytics view). */
export default function UnitDashboard() {
  const params = useParams();
  const unit = createMemo(() => getUnitDashboard(params.unitId as string));
  const refreshing = () => isPending(() => unit());
  const u = () => unit() as Record<string, any>;
  const unitTitle = () => u().name || u().nama || t('cd.unitDashboard');
  const subtitle = () =>
    [u().education_level?.name, u().unit_type?.name, u().code, t('cd.overviewAndDetailsOfTheSelected')]
      .filter(Boolean)
      .join(' · ');

  return (
    <Errored
      fallback={(err) => (
        <div role="alert" class="rounded-xs border border-destructive/30 bg-destructive/10 p-4 text-sm text-destructive">
          <p class="font-medium">{t('cd.failedToLoadUnitDetailsFrom')}</p>
          <p class="mt-1 opacity-80">{(err() as Error).message}</p>
        </div>
      )}
    >
      <Title>{`${unitTitle()} - ${env.VITE_APP_NAME}`}</Title>
      <div class={['space-y-6 transition-opacity', { 'opacity-60': refreshing() }]} aria-busy={refreshing() ? 'true' : 'false'}>
        <PageHeader
          title={unitTitle()}
          description={subtitle()}
          actions={
            <nav aria-label={t('cd.unitDashboard')} class="flex flex-wrap items-center gap-1.5">
              <a
                href={`/rectorat/institution/${encodeURIComponent((params.id as string) ?? '')}`}
                class="rounded-xs border border-primary/30 bg-primary/10 px-2.5 py-1 text-xs font-medium text-primary transition-colors hover:bg-primary/15"
              >
                ← {t('cd.backToInstitution')}
              </a>
              <For each={UNIT_NAV_LINKS}>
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
        <Errored fallback={() => <UnitAnalytics unit={u()} />}>
          <Loading fallback={<UnitAnalytics unit={u()} deepLoading />}>
            <DeepUnitAnalytics unit={u()} unitId={params.unitId as string} />
          </Loading>
        </Errored>
      </div>
    </Errored>
  );
}
