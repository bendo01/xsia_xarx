// Attendance data layer: a query for the meeting list, plain server functions for the rest.
import { query } from '@solidjs/router';
import { markSafeError } from '@solidjs/web';

import { requireAuth } from '../server/auth';
import {
  assertClassOpen, closeQrSession, isClassLocked, currentQrToken, loadMeetings, loadRoster, openQrSession, saveRoster,
} from '../server/attendance';
import { scanAttendanceQr } from '../server/student-attendance';
import type { QrToken, RosterResponse, ScanResult } from './attendance-types';

export const getMeetings = query(async (teachId: string) => {
  'use server';
  await requireAuth();
  const [meetings, locked] = await Promise.all([loadMeetings(teachId), isClassLocked(teachId)]);
  return { meetings, locked };
}, 'teach-meetings');

export async function fetchRoster(meetingId: string): Promise<RosterResponse> {
  'use server';
  await requireAuth();
  return loadRoster(meetingId);
}
export async function saveAttendance(teachId: string, meetingId: string, entries: { student_id: string; attend_type_id: string }[]): Promise<void> {
  'use server';
  await requireAuth();
  await assertClassOpen(teachId, meetingId);
  await saveRoster(meetingId, entries);
}
export async function startQr(teachId: string, meetingId: string): Promise<QrToken> {
  'use server';
  await requireAuth();
  await assertClassOpen(teachId, meetingId);
  return openQrSession(meetingId);
}
export async function nextQr(meetingId: string): Promise<QrToken> {
  'use server';
  await requireAuth();
  return currentQrToken(meetingId);
}
export async function stopQr(meetingId: string): Promise<void> {
  'use server';
  await requireAuth();
  await closeQrSession(meetingId);
}
export async function scanQr(token: string): Promise<ScanResult> {
  'use server';
  const auth = await requireAuth();
  if (auth.activeRole !== 'student') throw markSafeError(new Error('Only students can scan attendance QR codes'));
  return scanAttendanceQr(token);
}
