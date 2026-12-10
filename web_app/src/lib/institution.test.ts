import { describe, expect, it } from 'vitest';

import {
  getInstitutionAppleTouchIcon,
  getInstitutionFavicon,
  getInstitutionLogo,
  getInstitutionLogoDir,
} from './institution';

describe('institution icon helpers', () => {
  it('resolves logo, favicon, and apple touch icon URLs for valid institution codes', () => {
    expect(getInstitutionLogoDir('092010')).toBe('/img/logo/092010');
    expect(getInstitutionLogo('092010')).toBe('/img/logo/092010/android-chrome-512x512.png');
    expect(getInstitutionFavicon('092010')).toBe('/img/logo/092010/favicon.ico');
    expect(getInstitutionAppleTouchIcon('092010')).toBe('/img/logo/092010/apple-touch-icon.png');
  });

  it('strips surrounding quotes around institution codes', () => {
    expect(getInstitutionFavicon('"091017"')).toBe('/img/logo/091017/favicon.ico');
    expect(getInstitutionLogo("'091074'")).toBe('/img/logo/091074/android-chrome-512x512.png');
  });

  it('falls back safely when code is empty or contains unsafe path characters', () => {
    expect(getInstitutionLogoDir('')).toBeNull();
    expect(getInstitutionLogoDir('../etc')).toBeNull();
    expect(getInstitutionLogo('../etc')).toBeNull();
    expect(getInstitutionFavicon('')).toBe('/favicon.ico');
    expect(getInstitutionFavicon('../etc')).toBe('/favicon.ico');
    expect(getInstitutionAppleTouchIcon('')).toBeNull();
  });
});
