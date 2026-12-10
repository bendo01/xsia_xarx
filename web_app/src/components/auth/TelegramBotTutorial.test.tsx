import { fireEvent, render } from '@solidjs/testing-library';
import { flush } from 'solid-js';
import { beforeEach, describe, expect, it, vi } from 'vitest';

vi.mock('qrcode', () => ({
  default: {
    toCanvas: vi.fn().mockResolvedValue(undefined),
  },
}));

import { LOCALE_COOKIE, setLocale } from '../../i18n';
import { TELEGRAM_BOT_URL } from '../../lib/telegram-bot';
import TelegramBotTutorial from './TelegramBotTutorial';

describe('TelegramBotTutorial', () => {
  beforeEach(() => {
    document.cookie = `${LOCALE_COOKIE}=; Path=/; Max-Age=0`;
    setLocale('id');
    flush();
  });

  it('renders both acquisition and recovery sections by default and filters by tab', () => {
    const { container, getByRole } = render(() => <TelegramBotTutorial />);

    expect(container.querySelector('#account-acquisition')).not.toBeNull();
    expect(container.querySelector('#password-recovery')).not.toBeNull();
    expect(container.querySelector('#commands')).not.toBeNull();
    expect(container.querySelector('#faq')).not.toBeNull();

    fireEvent.click(getByRole('button', { name: '1. Akuisisi Akun (/akuisisi)' }));
    flush();

    expect(container.querySelector('#account-acquisition')).not.toBeNull();
    expect(container.querySelector('#password-recovery')).toBeNull();
    expect(container.querySelector('#commands')).toBeNull();
    expect(container.querySelector('#faq')).toBeNull();

    fireEvent.click(getByRole('button', { name: '2. Pemulihan Sandi (/reset)' }));
    flush();

    expect(container.querySelector('#account-acquisition')).toBeNull();
    expect(container.querySelector('#password-recovery')).not.toBeNull();

    fireEvent.click(getByRole('button', { name: 'Semua Panduan' }));
    flush();

    expect(container.querySelector('#account-acquisition')).not.toBeNull();
    expect(container.querySelector('#password-recovery')).not.toBeNull();
  });

  it('respects initialTab prop', () => {
    const { container } = render(() => <TelegramBotTutorial initialTab="recovery" />);
    flush();

    expect(container.querySelector('#account-acquisition')).toBeNull();
    expect(container.querySelector('#password-recovery')).not.toBeNull();
  });

  it('copies commands and bot URL to clipboard', async () => {
    const writeText = vi.fn().mockResolvedValue(undefined);
    Object.defineProperty(navigator, 'clipboard', {
      configurable: true,
      value: { writeText },
    });

    const { getByRole, getAllByRole } = render(() => <TelegramBotTutorial />);

    fireEvent.click(getByRole('button', { name: 'Salin Tautan' }));
    flush();
    expect(writeText).toHaveBeenCalledWith(TELEGRAM_BOT_URL);

    const copyAkuisisiButtons = getAllByRole('button', { name: 'Salin perintah /akuisisi' });
    fireEvent.click(copyAkuisisiButtons[0]);
    flush();
    expect(writeText).toHaveBeenCalledWith('/akuisisi');
  });

  it('switches copy when locale changes to English', () => {
    setLocale('en');
    flush();

    const { getByText } = render(() => <TelegramBotTutorial />);
    expect(getByText('How to Claim Your Account & Recover Your Password via Telegram Bot')).toBeInTheDocument();
    expect(getByText('Student Account Acquisition / Activation (/akuisisi)')).toBeInTheDocument();
    expect(getByText('Password Recovery / Reset (/reset)')).toBeInTheDocument();
  });
});
