import { describe, expect, it } from 'vitest';

import { lecturerSessionsSpec, markBucketsSpec, summarizeTeach } from './teach-analytics';

describe('summarizeTeach', () => {
  it('computes KPIs, grade distribution, score buckets, evaluation weights, sessions, and component averages', () => {
    const s = summarizeTeach(
      {
        enrolled_count: 5,
        max_member: 10,
        detail_activities: [
          { mark: 90, grade: { alphabet_code: 'A', grade: 4 } },
          { mark: 82, grade: { alphabet_code: 'A-', grade: 3.7 } },
          { mark: 75, grade: { alphabet_code: 'B', grade: 3 } },
          { mark: 50, grade: { alphabet_code: 'D', grade: 1 } },
          { mark: null, grade: null },
        ],
        teach_evaluations: [
          { thread: 2, name: 'UAS', evaluation_weight: 40 },
          { thread: 1, name: 'UTS', evaluation_weight: 35 },
          { thread: 3, name: 'Tugas', evaluation_weight: 25 },
        ],
        teach_lecturers: [
          { name: 'Dr. Budi', planning: 8, realization: 7 },
          { name: 'Dr. Sari', planning: 8, realization: 8 },
        ],
        detail_activity_evaluation_components: [
          { name: 'UTS', mark: 80 },
          { name: 'UTS', mark: 70 },
          { name: 'UAS', mark: 90 },
        ],
      },
      { ungradedLabel: 'Belum Dinilai' },
    );

    expect(s.enrolled).toBe(5);
    expect(s.capacity).toBe(10);
    expect(s.occupancyPct).toBe(50);
    expect(s.gradedCount).toBe(4);
    expect(s.avgMark).toBeCloseTo(74.25, 2);
    expect(s.minMark).toBe(50);
    expect(s.maxMark).toBe(90);
    expect(s.plannedSessions).toBe(16);
    expect(s.realizedSessions).toBe(15);
    expect(s.sessionPct).toBe(94);
    expect(s.totalWeight).toBe(100);

    expect(s.gradeDistribution).toEqual([
      { name: 'A', value: 1 },
      { name: 'A-', value: 1 },
      { name: 'B', value: 1 },
      { name: 'D', value: 1 },
      { name: 'Belum Dinilai', value: 1 },
    ]);
    expect(s.markBuckets).toEqual({
      labels: ['< 40', '40–54', '55–69', '70–84', '85–100'],
      counts: [0, 1, 0, 2, 1],
    });
    expect(s.evaluationWeights).toEqual([
      { name: 'UTS', value: 35 },
      { name: 'UAS', value: 40 },
      { name: 'Tugas', value: 25 },
    ]);
    expect(s.lecturerSessions).toEqual({
      labels: ['Dr. Budi', 'Dr. Sari'],
      planned: [8, 8],
      realized: [7, 8],
    });
    expect(s.componentAverages).toEqual([
      { name: 'UTS', value: 75 },
      { name: 'UAS', value: 90 },
    ]);
  });

  it('handles empty / ungraded teaching classes gracefully', () => {
    const s = summarizeTeach(
      {
        detail_activities: [{ mark: null, grade: null }],
        teach_evaluations: [],
        teach_lecturers: [{ name: 'Dr. Budi', planning: 0, realization: 0 }],
      },
      { ungradedLabel: 'Not Graded' },
    );
    expect(s.enrolled).toBe(1);
    expect(s.capacity).toBeNull();
    expect(s.occupancyPct).toBeNull();
    expect(s.gradedCount).toBe(0);
    expect(s.avgMark).toBeNull();
    expect(s.gradeDistribution).toEqual([]);
    expect(s.markBuckets).toBeNull();
    expect(s.evaluationWeights).toEqual([]);
    expect(s.lecturerSessions).toBeNull();
    expect(s.componentAverages).toEqual([]);
  });

  it('builds valid ChartSpecs for mark buckets and lecturer sessions', () => {
    const b = markBucketsSpec({ labels: ['< 40', '85–100'], counts: [1, 4] }, 'Mahasiswa', String);
    expect(b.kind).toBe('bar');
    expect(b.noLegend).toBe(true);
    expect(b.datasets[0].data).toEqual([1, 4]);

    const l = lecturerSessionsSpec({ labels: ['A', 'B', 'C', 'D'], planned: [4, 4, 4, 4], realized: [3, 4, 2, 4] }, 'Plan', 'Real', String);
    expect(l.kind).toBe('bar');
    expect(l.horizontal).toBe(true);
    expect(l.datasets).toHaveLength(2);
  });
});
