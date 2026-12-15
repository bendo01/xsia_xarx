import { Title } from '@solidjs/meta';
import { useSearchParams, useSubmissions } from '@solidjs/router';
import { isServer } from '@solidjs/web';
import { Show, createOptimistic, createSignal } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import AuthShell from '../../components/auth/AuthShell';
import { AuthAlert, AuthField, SubmitButton } from '../../components/auth/fields';
import { Spinner } from '../../components/loader/Spinner';
import { t } from '../../i18n';
import { signInAction } from '../../lib/auth';
import { TELEGRAM_TUTORIAL_PATH } from '../../lib/telegram-bot';

export default function LoginWithSession() {
  const [search] = useSearchParams();
  const submissions = useSubmissions(signInAction);
  const [dismissed, setDismissed] = createSignal<unknown>(null);
  const [pending, setPending] = createOptimistic(false);

  if (!isServer) {
    signInAction.onSubmit(() => setPending(true));
  }

  const last = () => submissions.at(-1);
  const error = () => {
    const e = last()?.error;
    return e && e !== dismissed() ? (e as Error) : null;
  };

  return (
    <AuthShell
      badge={t('auth.sessionLogin.title')}
      title={t('auth.sessionLogin.title')}
      subtitle={t('auth.sessionLogin.subtitle')}
      footer={
        <a
          href={TELEGRAM_TUTORIAL_PATH}
          class="text-sky-700 transition-colors hover:text-sky-800 dark:text-sky-400 dark:hover:text-sky-300"
        >
          {t('au.tgBannerLink')}
        </a>
      }
    >
      <Title>{`${t('auth.sessionLogin.title')} - ${env.VITE_APP_NAME}`}</Title>

      <div class="mb-6 w-full rounded-xs border border-emerald-500/20 bg-emerald-50 p-3 text-xs leading-relaxed text-emerald-800 dark:bg-emerald-950/40 dark:text-emerald-200/90">
        {t('auth.sessionLogin.notice')}
      </div>

      <Show when={pending()}>
        <div
          role="status"
          aria-live="polite"
          class="mb-5 flex w-full items-center gap-3 rounded-xs border border-emerald-500/30 bg-emerald-50 p-3.5 text-xs font-medium leading-snug text-emerald-800 dark:bg-emerald-500/15 dark:text-emerald-200"
        >
          <Spinner size="sm" class="shrink-0" />
          <span class="flex-1">{t('au.prosesLoginBerjalan')}</span>
        </div>
      </Show>

      <Show when={!pending() && error()}>
        {(err) => (
          <AuthAlert kind="error">
            <span class="flex-1">{err().message || t('auth.login.networkError')}</span>
            <button type="button" onClick={() => setDismissed(last()?.error)} aria-label={t('au.dismissError')}>
              ×
            </button>
          </AuthAlert>
        )}
      </Show>

      {/* A plain form post: works before hydration; the action redirects on success. */}
      <form action={signInAction} method="post" aria-busy={pending() ? 'true' : undefined} class="mb-6 w-full space-y-4">
        <input type="hidden" name="return_url" value={String(search.return_url ?? '')} />
        <div class={['space-y-4 transition-opacity', { 'pointer-events-none opacity-60': pending() }]}>
          <AuthField
            label={t('auth.login.emailLabel')}
            icon="mail"
            name="email"
            type="email"
            placeholder={t('auth.login.emailPlaceholder')}
            autocomplete="username"
          />
          <AuthField
            label={t('auth.login.passwordLabel')}
            icon="lock"
            name="password"
            type="password"
            placeholder={t('auth.login.passwordPlaceholder')}
            autocomplete="current-password"
          />
          <div class="flex items-center justify-between pt-1 text-xs">
            <a href="/authentification/account-acquisition-request" class="text-neutral-600 transition-colors hover:text-neutral-900 dark:text-white/70 dark:hover:text-white">
              {t('au.dapatkanAkun')}
            </a>
            <a href="/authentification/forgot-password" class="text-emerald-700 transition-colors hover:text-emerald-800 dark:text-emerald-400 dark:hover:text-emerald-300">
              {t('au.forgotPassword')}
            </a>
          </div>
        </div>
        <SubmitButton pending={pending()} pendingLabel={t('auth.sessionLogin.startingSession')}>
          <span>{t('auth.sessionLogin.startSessionButton')}</span>
        </SubmitButton>
      </form>
    </AuthShell>
  );
}
