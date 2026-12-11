import { describe, expect, it } from 'vitest';

import { funnelSpec, summarizeActivity } from './activity-analytics';

const LABELS = {
  target: 'Target',
  candidates: 'Pendaftar',
  passed: 'Lulus',
  enrolled: 'Mahasiswa',
  transfer: 'Pindahan',
  locked: 'Terkunci',
  open: 'Terbuka',
};

describe('summarizeActivity', () => {
  it('computes funnel, lock status, top enrolled classes, and class-code distribution', () => {
    const s = summarizeActivity(
      {
        student_target: 100,
        candidate_number: 180,
        candidate_pass: 120,
        became_student: 95,
        transfer_student: 5,
      },
      [
        {
          id: 't1',
          is_lock: true,
          enrolled_count: 35,
          max_member: 40,
          course: { code: 'IF101', name: 'Algoritma', total_credit: 3 },
          class_code: { name: 'A' },
        },
        {
          id: 't2',
          is_lock: false,
          enrolled_count: 42,
          max_member: 45,
          course: { code: 'IF102', name: 'Basis Data', total_credit: 4 },
          class_code: { name: 'A' },
        },
        {
          id: 't3',
          is_lock: true,
          enrolled_count: 25,
          max_member: 40,
          course: { code: 'IF101', name: 'Algoritma', total_credit: 3 },
          class_code: { name: 'B' },
        },
      ],
      LABELS,
    );

    expect(s.teachCount).toBe(3);
    expect(s.lockedCount).toBe(2);
    expect(s.openCount).toBe(1);
    expect(s.lockedPct).toBe(67);
    expect(s.totalEnrolled).toBe(102);
    expect(s.totalCapacity).toBe(125);
    expect(s.occupancyPct).toBe(82);
    expect(s.totalCredits).toBe(10);
    expect(s.studentTarget).toBe(100);
    expect(s.targetPct).toBe(95);

    expect(s.funnel).toEqual({
      labels: ['Target', 'Pendaftar', 'Lulus', 'Mahasiswa', 'Pindahan'],
      values: [100, 180, 120, 95, 5],
    });
    expect(s.lockStatus).toEqual([
      { name: 'Terkunci', value: 2 },
      { name: 'Terbuka', value: 1 },
    ]);
    expect(s.topEnrolled.map((x) => [x.name, x.value])).toEqual([
      ['IF102 Basis Data (A)', 42],
      ['IF101 Algoritma (A)', 35],
      ['IF101 Algoritma (B)', 25],
    ]);
    expect(s.byClassCode).toEqual([
      { name: 'A', value: 2 },
      { name: 'B', value: 1 },
    ]);
  });

  it('handles empty activities gracefully', () => {
    const s = summarizeActivity({}, [], LABELS);
    expect(s.teachCount).toBe(0);
    expect(s.funnel).toBeNull();
    expect(s.lockStatus).toEqual([]);
    expect(s.topEnrolled).toEqual([]);
    expect(s.byClassCode).toEqual([]);
    expect(s.totalCapacity).toBeNull();
    expect(s.targetPct).toBeNull();
  });

  it('builds a valid funnel ChartSpec', () => {
    const spec = funnelSpec({ labels: ['Target', 'Mahasiswa'], values: [100, 90] }, 'Jumlah', String);
    expect(spec.kind).toBe('bar');
    expect(spec.noLegend).toBe(true);
    expect(spec.datasets[0].data).toEqual([100, 90]);
  });
});
