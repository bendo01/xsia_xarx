import { beforeEach, describe, expect, it, vi } from 'vitest';

const apiFetchMock = vi.fn();

vi.mock('./api', () => ({
  apiFetch: (...args: unknown[]) => apiFetchMock(...args),
}));

import { scanAttendanceQr } from './student-attendance';

describe('scanAttendanceQr', () => {
  beforeEach(() => {
    apiFetchMock.mockReset();
  });

  it('rejects empty or whitespace-only QR tokens before calling the API', async () => {
    await expect(scanAttendanceQr('   ')).rejects.toThrow('QR code is invalid or expired');
    expect(apiFetchMock).not.toHaveBeenCalled();
  });

  it('trims the token and posts to the attendance-scan endpoint', async () => {
    const result = {
      meeting_id: '11111111-1111-4111-8111-111111111111',
      teach_id: '22222222-2222-4222-8222-222222222222',
      sequence: 5,
      attend_type: { id: '33333333-3333-4333-8333-333333333333', code: 1, alphabet_code: 'H', name: 'Hadir' },
    };
    apiFetchMock.mockResolvedValueOnce(result);

    const out = await scanAttendanceQr('  abc-token-123  ');
    expect(out).toEqual(result);
    expect(apiFetchMock).toHaveBeenCalledWith('academic/campaign/transaction/attendance-scan', {
      method: 'POST',
      body: { token: 'abc-token-123' },
    });
  });
});
