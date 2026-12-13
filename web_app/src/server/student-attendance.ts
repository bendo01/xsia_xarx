// Student attendance QR check-in: thin wrapper over the Rust API.
// Kept separate from server/attendance.ts so api-usage extraction grants
// attendance-scan only to the student role (not lecturer).
import { markSafeError } from '@solidjs/web';

import { apiFetch } from './api';
import type { ScanResult } from '../lib/attendance-types';

const ROOT = 'academic/campaign/transaction';

export async function scanAttendanceQr(token: string): Promise<ScanResult> {
  const trimmed = token.trim();
  if (!trimmed) throw markSafeError(new Error('QR code is invalid or expired'));
  return apiFetch<ScanResult>(`${ROOT}/attendance-scan`, { method: 'POST', body: { token: trimmed } });
}
