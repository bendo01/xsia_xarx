import { For, Show, createMemo } from 'solid-js';
import type { JSX } from '@solidjs/web';

import { formatNumber, t } from '../../i18n';
import { withOthers, withShare } from '../../lib/analytics';
import { seriesSpec, slicesSpec } from '../../lib/chart-specs';
import { colorOf } from '../../lib/chartjs';
import type { LineData, Slice } from '../../lib/unit-dashboard';
import ChartJs from './ChartJs';

/** A titled card around one chart. */
export function ChartCard(props: { title: string; hint?: string; wide?: boolean; children: JSX.Element }) {
  return (
    <section class={['min-w-0 rounded-xs border border-card-line bg-card p-5 shadow-2xs', { 'lg:col-span-2': props.wide }]}>
      <h2 class="font-semibold text-foreground">{props.title}</h2>
      <Show when={props.hint}><p class="mb-3 mt-0.5 text-xs text-muted-foreground-1">{props.hint}</p></Show>
      <div class={props.hint ? '' : 'mt-3'}>{props.children}</div>
    </section>
  );
}

/** A period series: stacked bars for counts, a line for rates. Renders nothing without data. */
export function TrendCard(props: { title: string; hint?: string; line: LineData | null; kind?: 'bar' | 'line'; yMax?: number; decimals?: number; wide?: boolean }) {
  return (
    <Show when={props.line}>
      {(l) => (
        <ChartCard title={props.title} hint={props.hint} wide={props.wide}>
          <ChartJs
            ariaLabel={props.title}
            spec={seriesSpec(l(), props.kind ?? 'bar', {
              stacked: (props.kind ?? 'bar') === 'bar',
              gapZeros: props.kind === 'line',
              yMax: props.yMax,
              precision: props.decimals ?? 0,
              format: (n) => formatNumber(n, { maximumFractionDigits: props.decimals ?? 0, minimumFractionDigits: props.decimals ?? 0 }),
            })}
          />
        </ChartCard>
      )}
    </Show>
  );
}

/** Name / value rows as a doughnut (parts of a whole) or horizontal bars (a ranking). Hidden when empty. */
export function RankCard(props: { title: string; hint?: string; items: Slice[]; kind?: 'doughnut' | 'bar'; yMax?: number; decimals?: number; limit?: number }) {
  const kind = () => props.kind ?? 'doughnut';
  const rows = () => props.items.slice(0, props.limit ?? 12);
  return (
    <Show when={props.items.length > 0}>
      <ChartCard title={props.title} hint={props.hint}>
        <ChartJs
          ariaLabel={props.title}
          height={kind() === 'bar' ? Math.min(460, 60 + rows().length * 28) : 240}
          spec={slicesSpec(props.items, kind(), {
            limit: props.limit,
            yMax: props.yMax,
            precision: props.decimals ?? 0,
            label: props.title,
            format: (n) => formatNumber(n, { maximumFractionDigits: props.decimals ?? 0, minimumFractionDigits: props.decimals ?? 0 }),
          })}
        />
      </ChartCard>
    </Show>
  );
}

const intFmt = (n: number) => formatNumber(n, { maximumFractionDigits: 0 });
const dec1 = (n: number) => formatNumber(n, { minimumFractionDigits: 1, maximumFractionDigits: 1 });

/** Doughnut chart paired with an exact count + percentage share breakdown table. */
export function BreakdownCard(props: {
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
