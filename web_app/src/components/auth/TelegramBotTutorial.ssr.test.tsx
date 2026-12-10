import { renderToString } from '@solidjs/web';
import { describe, expect, it } from 'vitest';

import {
  TELEGRAM_BOT_HANDLE,
  TELEGRAM_BOT_URL,
  TELEGRAM_CANCEL_BUTTON,
  TELEGRAM_SHARE_CONTACT_BUTTON,
} from '../../lib/telegram-bot';
import TelegramBotTutorial, { parseTutorialTab } from './TelegramBotTutorial';

describe('TelegramBotTutorial SSR', () => {
  it('renders the complete guest tutorial on the server', () => {
    const html = renderToString(() => <TelegramBotTutorial />);

    expect(html).toContain(TELEGRAM_BOT_URL);
    expect(html).toContain(TELEGRAM_BOT_HANDLE);
    expect(html).toContain('/akuisisi');
    expect(html).toContain('/reset');
    expect(html).toContain('/cancel');
    expect(html).toContain(TELEGRAM_SHARE_CONTACT_BUTTON);
    expect(html).toContain(TELEGRAM_CANCEL_BUTTON);
    expect(html).toContain('/authentification/password-reset');
    expect(html).toContain('/authentification/login_with_session');
    expect(html).toContain('/authentification/account-acquisition-request');
    expect(html).toContain('/authentification/forgot-password');
    expect(html).toContain('id="account-acquisition"');
    expect(html).toContain('id="password-recovery"');
    expect(html).toContain('id="commands"');
    expect(html).toContain('id="faq"');
  });

  it('parses valid and fallback tab query params', () => {
    expect(parseTutorialTab('acquisition')).toBe('acquisition');
    expect(parseTutorialTab('recovery')).toBe('recovery');
    expect(parseTutorialTab(['commands', 'faq'])).toBe('commands');
    expect(parseTutorialTab('faq')).toBe('faq');
    expect(parseTutorialTab('unknown')).toBe('all');
    expect(parseTutorialTab(undefined)).toBe('all');
  });
});
