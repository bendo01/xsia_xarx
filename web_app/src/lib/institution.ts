import { env } from 'virtual:solid-env/client';

/** Base public directory for the configured institution logo pack, or null if none is set. */
export function getInstitutionLogoDir(code: string = env.VITE_INSTITUTION_CODE): string | null {
  const clean = code.replace(/^["']|["']$/g, '').trim();
  // Codes name a folder under public/img/logo: keep the URL to a single safe segment.
  if (!/^[A-Za-z0-9_-]+$/.test(clean)) return null;
  return `/img/logo/${clean}`;
}

/** Public URL of the institution logo for the configured code, or null if none is set. */
export function getInstitutionLogo(code: string = env.VITE_INSTITUTION_CODE): string | null {
  const dir = getInstitutionLogoDir(code);
  return dir ? `${dir}/android-chrome-512x512.png` : null;
}

/** Browser tab favicon URL for the configured institution, falling back to /favicon.ico. */
export function getInstitutionFavicon(code: string = env.VITE_INSTITUTION_CODE): string {
  const dir = getInstitutionLogoDir(code);
  return dir ? `${dir}/favicon.ico` : '/favicon.ico';
}

/** Apple touch icon URL for the configured institution, or null if none is set. */
export function getInstitutionAppleTouchIcon(code: string = env.VITE_INSTITUTION_CODE): string | null {
  const dir = getInstitutionLogoDir(code);
  return dir ? `${dir}/apple-touch-icon.png` : null;
}
