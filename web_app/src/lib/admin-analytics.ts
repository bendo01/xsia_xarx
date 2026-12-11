// Pure analytics helpers and ChartSpec builders for the administrator dashboard.
import type { ChartSpec } from './chartjs';
import type { Distribution, StatItem } from './person-statistics';

type Raw = Record<string, any>;

const UNKNOWN_LABELS = new Set(['', '-', 'tidak diketahui', 'unknown', 'n/a', 'null']);
const isUnknown = (name: string) => UNKNOWN_LABELS.has(name.trim().toLowerCase());
const num = (v: unknown) => (typeof v === 'number' && Number.isFinite(v) && v > 0 ? v : Number(v) > 0 ? Number(v) : 0);

export interface CompletenessSummary {
  /** Completeness percentage (0..100) per demographic attribute, lowest first so gaps stand out. */
  items: StatItem[];
  /** Average completeness across all attributes with records (0..100). */
  overallPct: number;
}

/** Measures how populated each demographic distribution is (excluding "Tidak Diketahui" / unknown). */
export function demographicCompleteness(distributions: Distribution[]): CompletenessSummary {
  const items: StatItem[] = [];
  for (const d of distributions) {
    const total = d.items.reduce((s, i) => s + Math.max(0, i.value), 0);
    if (total <= 0) continue;
    const known = d.items.reduce((s, i) => s + (isUnknown(i.name) ? 0 : Math.max(0, i.value)), 0);
    const pct = Math.round((known / total) * 1000) / 10;
    items.push({ name: d.label, value: pct });
  }
  items.sort((a, b) => a.value - b.value || a.name.localeCompare(b.name));
  const overallPct = items.length ? Math.round((items.reduce((s, i) => s + i.value, 0) / items.length) * 10) / 10 : 0;
  return { items, overallPct };
}

export interface UnitBreakdown {
  byType: StatItem[];
  active: number;
  inactive: number;
}

/** Groups institution units by their `unit_type.name` and counts active vs inactive units. */
export function groupUnitsByType(units: Raw[], unknownLabel = 'Unknown'): UnitBreakdown {
  const counts = new Map<string, number>();
  let active = 0;
  let inactive = 0;
  for (const u of units) {
    if (!u || typeof u !== 'object') continue;
    if (u.is_active === false) inactive++;
    else active++;
    const typeName = String(u.unit_type?.name ?? '').trim() || unknownLabel;
    counts.set(typeName, (counts.get(typeName) ?? 0) + 1);
  }
  const byType = [...counts.entries()]
    .map(([name, value]) => ({ name, value }))
    .sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));
  return { byType, active, inactive };
}

export interface FeederParityRow {
  name: string;
  app: number;
  feeder: number;
  diff: number;
  coveragePct: number | null;
}

/** Normalises `feeder/akumulasi/jumlah-data` rows for App vs Feeder parity charts. */
export function normaliseFeederParity(rows: Raw[]): FeederParityRow[] {
  const out: FeederParityRow[] = [];
  for (const r of rows) {
    if (!r || typeof r !== 'object') continue;
    const name = String(r.name ?? '').trim();
    if (!name) continue;
    const app = Math.floor(num(r.total_app));
    const feeder = Math.floor(num(r.total_feeder));
    if (app === 0 && feeder === 0) continue;
    const coveragePct = feeder > 0 ? Math.round((app / feeder) * 1000) / 10 : null;
    out.push({ name, app, feeder, diff: app - feeder, coveragePct });
  }
  return out.sort((a, b) => Math.max(b.app, b.feeder) - Math.max(a.app, a.feeder) || a.name.localeCompare(b.name));
}

export interface KnowledgeSummary {
  items: StatItem[];
  totalChunks: number;
  indexedDocs: number;
  unindexedDocs: number;
  queueLength: number;
  doclingAvailable: boolean;
}

/** Normalises `document/transaction/archives/knowledge/status` into chart rows and summary counters. */
export function normaliseKnowledgeSummary(raw: Raw | null | undefined): KnowledgeSummary {
  const list = Array.isArray(raw?.items) ? (raw!.items as Raw[]) : [];
  let indexedDocs = 0;
  let unindexedDocs = 0;
  const items: StatItem[] = [];
  for (const i of list) {
    if (!i || typeof i !== 'object') continue;
    const chunks = Math.floor(num(i.chunk_count));
    if (chunks > 0) indexedDocs++;
    else unindexedDocs++;
    const name = String(i.name ?? '').trim();
    if (name && chunks > 0) items.push({ name, value: chunks });
  }
  items.sort((a, b) => b.value - a.value || a.name.localeCompare(b.name));
  return {
    items,
    totalChunks: Math.floor(num(raw?.total_chunks)),
    indexedDocs,
    unindexedDocs,
    queueLength: Math.floor(num(raw?.queue_length)),
    doclingAvailable: Boolean(raw?.docling_available),
  };
}

/** Grouped horizontal bars comparing App record totals vs Feeder PDDikti record totals. */
export function feederParitySpec(
  rows: FeederParityRow[],
  appLabel: string,
  feederLabel: string,
  format: (n: number) => string,
  limit = 14,
): ChartSpec {
  const top = rows.slice(0, limit);
  return {
    kind: 'bar',
    horizontal: true,
    labels: top.map((r) => r.name),
    datasets: [
      { label: appLabel, data: top.map((r) => r.app), color: '#6366f1' },
      { label: feederLabel, data: top.map((r) => r.feeder), color: '#0ea5e9' },
    ],
    format,
  };
}

/** Horizontal 0..100% bars showing demographic field completeness per attribute. */
export function completenessSpec(items: StatItem[], label: string): ChartSpec {
  return {
    kind: 'bar',
    horizontal: true,
    labels: items.map((i) => i.name),
    datasets: [{ label, data: items.map((i) => i.value), color: '#0d9488' }],
    yMin: 0,
    yMax: 100,
    precision: 0,
    noLegend: true,
    format: (n) => `${n}%`,
  };
}

/** Vertical bars for ordered age buckets (<17, 17-24, ..., 65+). */
export function ageGroupsSpec(items: StatItem[], label: string, format: (n: number) => string): ChartSpec {
  return {
    kind: 'bar',
    labels: items.map((i) => i.name),
    datasets: [{ label, data: items.map((i) => i.value), color: '#6366f1' }],
    noLegend: true,
    format,
  };
}
