// Signed cookie sessions: `@remix-run/cookie` (signed HMAC-SHA256 on pure
// WebCrypto — node/deno/bun/workerd — with secret rotation built in)
// composed over @solidjs/web's request event. There is no Solid session API
// on purpose: cookies are a web standard, so sessions compose from a
// standard cookie library instead of a framework opinion.
//
// Reads come off `event.request`; writes append to the `event.response`
// stub and ride whatever response leaves, thrown redirects included (the
// set-session-then-`throw redirect()` login flow works by construction).
//
// Signed, NOT encrypted: the payload is tamper-proof but client-readable.
// Never put secrets in it. (The virtual:solid-env/server import is also the
// server-only boundary: pulling this module into client code fails the
// build, naming the importer.)
import { deflateRawSync, inflateRawSync } from 'node:zlib';
import { getRequestEvent } from '@solidjs/web';
import type { RequestEvent, ResponseStub } from '@solidjs/web';
import { createCookie } from '@remix-run/cookie';
import { env } from 'virtual:solid-env/server';

import type { SessionUser, UserRoleItem } from '../lib/roles';

/** Augment with whatever the app stores; keep it small (cookies cap at ~4KB). */
export interface SessionData {
  userId?: string;
  /** Rust API JWT. Lives only in this httpOnly cookie, never in the browser's JS. */
  token?: string;
  user?: SessionUser;
  roles?: UserRoleItem[];
  activeRoleId?: string;
}

const MAX_AGE = 60 * 60 * 24 * 7; // seconds — drives cookie Max-Age AND the enforced expiry
const COMPRESSED_PREFIX = 'z_';

// Deflate + base64url shrinks multi-role sessions (~3-4x) and avoids double
// base64 encoding, keeping accounts with many roles well under the 4096-byte
// browser cookie limit (RFC 6265) while still reading legacy base64 cookies.
function encodeSessionValue(value: string): string {
  return COMPRESSED_PREFIX + deflateRawSync(value).toString('base64url');
}

function decodeSessionValue(value: string): string {
  if (value.startsWith(COMPRESSED_PREFIX)) {
    return inflateRawSync(Buffer.from(value.slice(COMPRESSED_PREFIX.length), 'base64url')).toString('utf8');
  }
  return Buffer.from(value, 'base64').toString('utf8');
}

// Rotation: SESSION_SECRET is comma-separated, newest first — the first
// entry signs, every entry verifies. To rotate, prepend the new secret
// (`SESSION_SECRET="new,old"`) and drop the old one after a MAX_AGE
// window. Dropping every old secret logs every outstanding session out.
const secrets = (env.SESSION_SECRET ?? '')
  .split(',')
  .map((s) => s.trim())
  .filter(Boolean);
if (secrets.length === 0) {
  throw new Error(
    'session: SESSION_SECRET is not set — generate one with `openssl rand -base64 32`',
  );
}

const cookie = createCookie('session', {
  secrets,
  httpOnly: true, // explicit: @remix-run/cookie defaults httpOnly/secure to FALSE
  secure: true,
  sameSite: 'Lax',
  maxAge: MAX_AGE,
  encode: encodeSessionValue,
  decode: decodeSessionValue,
});

function event(): RequestEvent & { response: ResponseStub } {
  const e = getRequestEvent();
  if (!e) {
    throw new Error(
      'session: no request event — call within a server function, SSR handler, or middleware',
    );
  }
  return e as RequestEvent & { response: ResponseStub };
}

/**
 * The current session, or `null` — absent, tampered, signed by a
 * rotated-out secret, and expired all read the same. Reads the REQUEST's
 * cookie only: a `setSession` in the same request does not read back
 * (the request is what arrived; the response is what you're building).
 */
export async function getSession(): Promise<SessionData | null> {
  const raw = await cookie.parse(event().request.headers.get('cookie'));
  if (!raw) return null;
  try {
    const { data, exp } = JSON.parse(raw) as { data: SessionData; exp: number };
    // Expiry is enforced HERE, server-side: the signed format carries no
    // expiry of its own (the MAC covers the value only), and cookie
    // Max-Age is browser hygiene a client is free to ignore.
    return typeof exp === 'number' && Date.now() < exp * 1000 ? data : null;
  } catch {
    return null;
  }
}

/** The `Set-Cookie` value for a session payload (for hand-built responses). */
export async function serializeSession(data: SessionData): Promise<string> {
  const exp = Math.floor(Date.now() / 1000) + MAX_AGE;
  return cookie.serialize(JSON.stringify({ data, exp }));
}

/** Replaces the session (whole-payload write) on the outgoing response. */
export async function setSession(data: SessionData): Promise<void> {
  event().response.headers.append('set-cookie', await serializeSession(data));
}

/** Expires the session cookie on the outgoing response. */
export async function clearSession(): Promise<void> {
  event().response.headers.append(
    'set-cookie',
    await cookie.serialize('', { maxAge: 0 }),
  );
}
