import { describe, expect, it } from 'vitest';

import { summarizeClassCode } from './class-code-analytics';

const LABELS = { locked: 'Terkunci', open: 'Terbuka' };

describe('summarizeClassCode', () => {
  it('computes KPIs, enrollment ranking, lock status, activity breakdown, and credits per course', () => {
    const s = summarizeClassCode(
      { capacity: 40 },
      [
        {
          id: 't1',
          is_lock: true,
          enrolled_count: 30,
          course: { code: 'IF101', name: 'Algoritma', total_credit: 3 },
          activity: { name: '2024/1' },
        },
        {
          id: 't2',
          is_lock: false,
          enrolled_count: 38,
          course: { code: 'IF102', name: 'Basis Data', total_credit: 4 },
          activity: { name: '2024/1' },
        },
        {
          id: 't3',
          is_lock: true,
          enrolled_count: 22,
          course: { code: 'IF201', name: 'Jaringan', total_credit: 2 },
          activity: { name: '2024/2' },
        },
      ],
      LABELS,
    );

    expect(s.teachCount).toBe(3);
    expect(s.lockedCount).toBe(2);
    expect(s.openCount).toBe(1);
    expect(s.capacity).toBe(40);
    expect(s.totalEnrolled).toBe(90);
    expect(s.avgEnrolled).toBe(30);
    expect(s.avgOccupancyPct).toBe(75);
    expect(s.totalCredits).toBe(9);
    expect(s.activityCount).toBe(2);

    expect(s.lockStatus).toEqual([
      { name: 'Terkunci', value: 2 },
      { name: 'Terbuka', value: 1 },
    ]);
    expect(s.enrolledByCourse.map((x) => [x.name, x.value])).toEqual([
      ['IF102 Basis Data', 38],
      ['IF101 Algoritma', 30],
      ['IF201 Jaringan', 22],
    ]);
    expect(s.byActivity).toEqual([
      { name: '2024/1', value: 2 },
      { name: '2024/2', value: 1 },
    ]);
    expect(s.creditsByCourse.map((x) => [x.name, x.value])).toEqual([
      ['IF102 Basis Data', 4],
      ['IF101 Algoritma', 3],
      ['IF201 Jaringan', 2],
    ]);
  });

  it('handles empty classes gracefully', () => {
    const s = summarizeClassCode({}, [], LABELS);
    expect(s.teachCount).toBe(0);
    expect(s.capacity).toBeNull();
    expect(s.avgEnrolled).toBeNull();
    expect(s.avgOccupancyPct).toBeNull();
    expect(s.lockStatus).toEqual([]);
    expect(s.enrolledByCourse).toEqual([]);
    expect(s.byActivity).toEqual([]);
    expect(s.creditsByCourse).toEqual([]);
  });
});
