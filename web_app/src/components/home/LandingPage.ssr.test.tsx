import { renderToString } from '@solidjs/web';
import { describe, expect, it } from 'vitest';

import { LOGIN_PATH } from '../../lib/roles';
import { TELEGRAM_BOT_HANDLE, TELEGRAM_BOT_URL, TELEGRAM_TUTORIAL_PATH } from '../../lib/telegram-bot';
import LandingPage from './LandingPage';

describe('LandingPage SSR', () => {
  it('renders the guest landing page with all key portal and Telegram links', () => {
    const html = renderToString(() => <LandingPage appName="XSIA XARX" authenticated={false} />);

    expect(html).toContain('XSIA XARX');
    expect(html).toContain(LOGIN_PATH);
    expect(html).toContain(TELEGRAM_TUTORIAL_PATH);
    expect(html).toContain(TELEGRAM_BOT_URL);
    expect(html).toContain(TELEGRAM_BOT_HANDLE);
    expect(html).toContain('/authentification/account-acquisition-request');
    expect(html).toContain('/authentification/forgot-password');
    expect(html).toContain('/authentification/password-reset');
    expect(html).toContain('/authentification/candidate-addmission-procedure');
    expect(html).toContain('/authentification/candidate-addmission-form');
    expect(html).toContain('id="guide-login"');
    expect(html).toContain('id="guide-acquisition"');
    expect(html).toContain('id="guide-forgot"');
    expect(html).toContain('id="guide-reset"');
  });

  it('renders the authenticated workspace card with dashboard link and sign-out form', () => {
    const html = renderToString(() => (
      <LandingPage
        appName="XSIA XARX"
        authenticated={true}
        userName="Budi Santoso"
        userEmail="budi@kampus.ac.id"
        activeRole="student"
        dashboardHref="/student/dashboard"
        signOutAction="/sign-out"
      />
    ));

    expect(html).toContain('Budi Santoso');
    expect(html).toContain('budi@kampus.ac.id');
    expect(html).toContain('student');
    expect(html).toContain('/student/dashboard');
    expect(html).toContain('action="/sign-out"');
  });
});
