import { Title } from '@solidjs/meta';
import type { RouteDefinition } from '@solidjs/router';
import { Show, createMemo } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import { t } from '../i18n';
import { signOutAction, getAuthState } from '../lib/auth';
import { LOGIN_PATH, getDashboardPathForRole } from '../lib/roles';
import { TELEGRAM_TUTORIAL_PATH } from '../lib/telegram-bot';

export const route = {
  preload: () => {
    void getAuthState();
  },
} satisfies RouteDefinition;

export default function Home() {
  const auth = createMemo(() => getAuthState());

  return (
    <main class="mx-auto max-w-md p-8 text-center">
      <Title>{env.VITE_APP_NAME}</Title>
      <h1 class="text-3xl font-bold">{env.VITE_APP_NAME}</h1>
      <Show
        when={auth().authenticated}
        fallback={
          <div class="mt-6 space-y-4">
            <a class="inline-block rounded-xs bg-slate-900 px-4 py-2 text-white dark:bg-emerald-600" href={LOGIN_PATH}>
              Masuk
            </a>
            <div class="rounded-xs border border-sky-500/25 bg-sky-50/70 p-4 text-left dark:bg-sky-950/30">
              <a
                href={TELEGRAM_TUTORIAL_PATH}
                class="block font-semibold text-sky-800 hover:underline dark:text-sky-300"
              >
                {t('au.tgHomeGuideTitle')} →
              </a>
              <p class="mt-1 text-xs text-muted-foreground">{t('au.tgHomeGuideDesc')}</p>
            </div>
            <div class="flex flex-wrap items-center justify-center gap-x-4 gap-y-2 text-xs text-muted-foreground">
              <a href="/authentification/account-acquisition-request" class="hover:text-foreground hover:underline">
                {t('au.dapatkanAkun')}
              </a>
              <a href="/authentification/forgot-password" class="hover:text-foreground hover:underline">
                {t('au.lupaKataSandi')}
              </a>
              <a href="/authentification/candidate-addmission-procedure" class="hover:text-foreground hover:underline">
                {t('au.prosedurPendaftaran')}
              </a>
            </div>
          </div>
        }
      >
        <p class="mt-4">{auth().user?.name}</p>
        <a
          class="mt-4 inline-block rounded-xs bg-slate-900 px-4 py-2 text-white"
          href={getDashboardPathForRole(auth().activeRole, {
            role: auth().activeRoleItem,
            roles: auth().roles,
            user: auth().user,
            defaultInstitutionId: auth().defaultInstitutionId,
          })}
        >
          Dashboard
        </a>
        <form action={signOutAction} method="post" class="mt-4">
          <button type="submit" class="underline">
            Keluar
          </button>
        </form>
      </Show>
    </main>
  );
}
