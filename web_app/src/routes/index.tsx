import { Title } from '@solidjs/meta';
import type { RouteDefinition } from '@solidjs/router';
import { createMemo } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import LandingPage from '../components/home/LandingPage';
import { t } from '../i18n';
import { getAuthState, signOutAction } from '../lib/auth';
import { getDashboardPathForRole } from '../lib/roles';

export const route = {
  preload: () => {
    void getAuthState();
  },
} satisfies RouteDefinition;

export default function Home() {
  const auth = createMemo(() => getAuthState());

  const dashboardHref = createMemo(() => {
    const state = auth();
    if (!state.authenticated) return '/';
    return getDashboardPathForRole(state.activeRole, {
      role: state.activeRoleItem,
      roles: state.roles,
      user: state.user,
      defaultInstitutionId: state.defaultInstitutionId,
    });
  });

  return (
    <>
      <Title>{`${t('au.homeDocTitle')} | ${env.VITE_APP_NAME}`}</Title>
      <LandingPage
        appName={env.VITE_APP_NAME}
        authenticated={auth().authenticated}
        userName={auth().user?.name}
        userEmail={auth().user?.email}
        activeRole={auth().activeRole}
        dashboardHref={dashboardHref()}
        signOutAction={signOutAction}
      />
    </>
  );
}
