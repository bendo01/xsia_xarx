import { createRouter, memoryHistory } from '@solidjs/router';
import { fireEvent, render } from '@solidjs/testing-library';
import { flush } from 'solid-js';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const deferred = vi.hoisted(() => ({
  run: null as null | ((formData: FormData) => Promise<void>),
}));

vi.mock('../../lib/auth', async () => {
  const { formAction: makeFormAction } = await import('@solidjs/router');
  return {
    signInAction: makeFormAction(async (formData: FormData) => {
      if (deferred.run) return deferred.run(formData);
    }, 'test-sign-in'),
  };
});

import { LOCALE_COOKIE, setLocale } from '../../i18n';
import LoginWithSession from './login_with_session';

function renderLogin() {
  const Router = createRouter({
    history: memoryHistory('/authentification/login_with_session'),
    routes: [{ path: '/authentification/login_with_session', component: LoginWithSession }],
  });
  return render(() => <Router />);
}

describe('LoginWithSession', () => {
  beforeEach(() => {
    vi.spyOn(HTMLCanvasElement.prototype, 'getContext').mockReturnValue(null);
    document.cookie = `${LOCALE_COOKIE}=; Path=/; Max-Age=0`;
    setLocale('id');
    flush();
    deferred.run = null;
  });

  it('shows a progress indicator and disables submit while login is in flight, then shows error on failure', async () => {
    let rejectLogin!: (err: Error) => void;
    deferred.run = () =>
      new Promise<void>((_resolve, reject) => {
        rejectLogin = reject;
      });

    const { container, getByRole, queryByRole } = renderLogin();
    flush();

    const submitBtn = getByRole('button', { name: 'Mulai Sesi Aman' }) as HTMLButtonElement;
    expect(submitBtn.disabled).toBe(false);
    expect(queryByRole('status')).toBeNull();

    const form = container.querySelector('form')!;
    fireEvent.submit(form);
    flush();

    // While login request is pending: status banner + disabled button with spinner + aria-busy
    const status = getByRole('status');
    expect(status).toHaveTextContent('Sedang memproses login dan menyiapkan sesi Anda, mohon tunggu...');
    expect(form.getAttribute('aria-busy')).toBe('true');
    const busyBtn = container.querySelector('button[type="submit"]') as HTMLButtonElement;
    expect(busyBtn.disabled).toBe(true);
    expect(busyBtn).toHaveTextContent('Memulai Sesi...');

    // When login fails: optimistic pending state reverts and error alert appears
    rejectLogin(new Error('Email atau kata sandi salah'));
    await new Promise((r) => setTimeout(r, 20));
    flush();

    expect(queryByRole('status')).toBeNull();
    expect(busyBtn.disabled).toBe(false);
    expect(busyBtn).toHaveTextContent('Mulai Sesi Aman');
    expect(getByRole('alert')).toHaveTextContent('Email atau kata sandi salah');
  });
});
