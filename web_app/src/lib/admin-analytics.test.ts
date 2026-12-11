import { describe, expect, it } from 'vitest';

import {
  ageGroupsSpec,
  completenessSpec,
  demographicCompleteness,
  feederParitySpec,
  groupUnitsByType,
  normaliseFeederParity,
  normaliseKnowledgeSummary,
} from './admin-analytics';

describe('demographicCompleteness', () => {
  it('computes completeness percentages excluding unknown entries and sorts lowest first', () => {
    const res = demographicCompleteness([
      {
        key: 'gender',
        label: 'Gender',
        items: [
          { name: 'Laki-laki', value: 60 },
          { name: 'Perempuan', value: 30 },
          { name: 'Tidak Diketahui', value: 10 },
        ],
      },
      {
        key: 'income',
        label: 'Income',
        items: [
          { name: 'Tidak Diketahui', value: 80 },
          { name: '1-2 Juta', value: 20 },
        ],
      },
      { key: 'empty', label: 'Empty', items: [] },
    ]);
    expect(res.items).toEqual([
      { name: 'Income', value: 20 },
      { name: 'Gender', value: 90 },
    ]);
    expect(res.overallPct).toBe(55);
  });

  it('handles empty distributions cleanly', () => {
    expect(demographicCompleteness([])).toEqual({ items: [], overallPct: 0 });
  });
});

describe('groupUnitsByType', () => {
  it('groups by unit_type name and counts active/inactive', () => {
    const res = groupUnitsByType([
      { is_active: true, unit_type: { name: 'Program Studi' } },
      { is_active: true, unit_type: { name: 'Program Studi' } },
      { is_active: false, unit_type: { name: 'Fakultas' } },
      { is_active: true, unit_type: null },
    ], 'Other');
    expect(res).toEqual({
      byType: [
        { name: 'Program Studi', value: 2 },
        { name: 'Fakultas', value: 1 },
        { name: 'Other', value: 1 },
      ],
      active: 3,
      inactive: 1,
    });
  });
});

describe('normaliseFeederParity & feederParitySpec', () => {
  it('filters empty rows, computes diff/coverage, and sorts largest first', () => {
    const rows = normaliseFeederParity([
      { name: 'Mata Kuliah', total_app: 200, total_feeder: 250 },
      { name: 'Mahasiswa', total_app: 1000, total_feeder: 1000 },
      { name: 'Empty', total_app: 0, total_feeder: 0 },
    ]);
    expect(rows).toEqual([
      { name: 'Mahasiswa', app: 1000, feeder: 1000, diff: 0, coveragePct: 100 },
      { name: 'Mata Kuliah', app: 200, feeder: 250, diff: -50, coveragePct: 80 },
    ]);
    const spec = feederParitySpec(rows, 'App', 'Feeder', String);
    expect(spec.kind).toBe('bar');
    expect(spec.horizontal).toBe(true);
    expect(spec.datasets).toHaveLength(2);
    expect(spec.datasets[0].data).toEqual([1000, 200]);
    expect(spec.datasets[1].data).toEqual([1000, 250]);
  });
});

describe('normaliseKnowledgeSummary', () => {
  it('summarises chunks, indexed/unindexed counts, and queue length', () => {
    const res = normaliseKnowledgeSummary({
      total_chunks: 42,
      queue_length: 2,
      docling_available: true,
      items: [
        { name: 'Doc A', chunk_count: 12 },
        { name: 'Doc B', chunk_count: 30 },
        { name: 'Doc C', chunk_count: 0 },
      ],
    });
    expect(res).toEqual({
      items: [
        { name: 'Doc B', value: 30 },
        { name: 'Doc A', value: 12 },
      ],
      totalChunks: 42,
      indexedDocs: 2,
      unindexedDocs: 1,
      queueLength: 2,
      doclingAvailable: true,
    });
  });
});

describe('completenessSpec & ageGroupsSpec', () => {
  it('builds valid ChartSpecs', () => {
    const cs = completenessSpec([{ name: 'Gender', value: 92.5 }], 'Completeness');
    expect(cs.yMax).toBe(100);
    expect(cs.format?.(92.5)).toBe('92.5%');

    const ag = ageGroupsSpec([{ name: '17-24', value: 500 }], 'Individuals', String);
    expect(ag.kind).toBe('bar');
    expect(ag.horizontal).toBeUndefined();
    expect(ag.datasets[0].data).toEqual([500]);
  });
});
