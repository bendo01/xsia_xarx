import { Title } from '@solidjs/meta';
import { useSearchParams } from '@solidjs/router';
import { env } from 'virtual:solid-env/client';

import TelegramBotTutorial, { parseTutorialTab } from '../../components/auth/TelegramBotTutorial';
import { t } from '../../i18n';

/** Public guest tutorial for student account acquisition & password recovery via Telegram bot. */
export default function TelegramBotTutorialRoute() {
  const [search] = useSearchParams();

  return (
    <>
      <Title>{`${t('au.tgPageTitle')} - ${env.VITE_APP_NAME}`}</Title>
      <TelegramBotTutorial initialTab={parseTutorialTab(search.tab)} />
    </>
  );
}
