// GET /api/realtime/student-attendance  ->  text/event-stream of the signed-in
// student's own attendance notifications (QR scans and lecturer manual edits).
// The student id comes from the signed session, never from the URL.
import type { APIEvent } from 'filesystem-routing/api';
import { env } from 'virtual:solid-env/server';

import { getAuth } from '../../../server/auth';
import { createRelayStream, toWsUrl } from '../../../server/realtime';
import { getSession } from '../../../server/session';
import { isUuid } from '../../../lib/validation';

export async function GET(event: APIEvent) {
  const auth = await getAuth();
  const token = (await getSession())?.token;
  if (!auth.authenticated || !token) return new Response('Unauthorized', { status: 401 });

  const studentId = auth.activeRole === 'student' ? (auth.activeRoleItem?.roleable_id ?? '') : '';
  if (!isUuid(studentId)) return new Response('Forbidden', { status: 403 });

  const request = (event as unknown as { request: Request }).request;
  const stream = createRelayStream({
    url: toWsUrl(env.API_SERVER_URL, token),
    channels: [`student-attendance:${studentId}`],
    signal: request.signal,
  });
  return new Response(stream, {
    headers: {
      'Content-Type': 'text/event-stream; charset=utf-8',
      'Cache-Control': 'no-store, no-transform',
      Connection: 'keep-alive',
      'X-Accel-Buffering': 'no',
    },
  });
}
