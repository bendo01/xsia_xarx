import { fireEvent, render } from '@solidjs/testing-library';
import { flush } from 'solid-js';
import { beforeEach, describe, expect, it, vi } from 'vitest';

import { LOCALE_COOKIE, setLocale } from '../../i18n';
import LandingPage from './LandingPage';

describe('LandingPage', () => {
  beforeEach(() => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
    document.cookie = `${LOCALE_COOKIE}=; Path=/; Max-Age=0`;
    setLocale('id');
    flush();
  });

  it('shows all 4 authentication guides by default and filters by category', () => {
    const { container, getByRole } = render(() => <LandingPage appName="XSIA XARX" authenticated={false} />);

    expect(container.querySelector('#guide-login')).not.toBeNull();
    expect(container.querySelector('#guide-acquisition')).not.toBeNull();
    expect(container.querySelector('#guide-forgot')).not.toBeNull();
    expect(container.querySelector('#guide-reset')).not.toBeNull();

    fireEvent.click(getByRole('button', { name: '1. Masuk Sesi' }));
    flush();

    expect(container.querySelector('#guide-login')).not.toBeNull();
    expect(container.querySelector('#guide-acquisition')).toBeNull();
    expect(container.querySelector('#guide-forgot')).toBeNull();
    expect(container.querySelector('#guide-reset')).toBeNull();

    fireEvent.click(getByRole('button', { name: '3. Lupa Sandi' }));
    flush();

    expect(container.querySelector('#guide-login')).toBeNull();
    expect(container.querySelector('#guide-forgot')).not.toBeNull();

    fireEvent.click(getByRole('button', { name: 'Semua Panduan (4)' }));
    flush();

    expect(container.querySelector('#guide-login')).not.toBeNull();
    expect(container.querySelector('#guide-acquisition')).not.toBeNull();
    expect(container.querySelector('#guide-forgot')).not.toBeNull();
    expect(container.querySelector('#guide-reset')).not.toBeNull();
  });

  it('displays the authenticated workspace card when signed in', () => {
    const { getByText, getByRole } = render(() => (
      <LandingPage
        appName="XSIA XARX"
        authenticated={true}
        userName="Siti Aminah"
        userEmail="siti@kampus.ac.id"
        activeRole="lecturer"
        dashboardHref="/lecturer/dashboard"
        signOutAction="/sign-out"
      />
    ));

    expect(getByText('Siti Aminah')).toBeInTheDocument();
    expect(getByText('siti@kampus.ac.id')).toBeInTheDocument();
    expect(getByText('SA')).toBeInTheDocument();
    expect(getByRole('button', { name: 'Keluar' })).toBeInTheDocument();
  });

  it('updates landing copy when switching locale to English', () => {
    setLocale('en');
    flush();

    const { getByText } = render(() => <LandingPage appName="XSIA XARX" authenticated={false} />);

    expect(getByText('Complete Guide to Logging In and Managing Your Portal Account')).toBeInTheDocument();
    expect(getByText('Quick Portal Access')).toBeInTheDocument();
    expect(getByText('Activate Your Account & Reset Passwords Faster via Telegram Bot')).toBeInTheDocument();
  });
});
