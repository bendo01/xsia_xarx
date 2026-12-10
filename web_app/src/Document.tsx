import { HydrationScript } from '@solidjs/web';
import { Show, type ParentProps } from 'solid-js';

import { currentLocale } from './i18n';
import { getInstitutionAppleTouchIcon, getInstitutionFavicon, getInstitutionLogo } from './lib/institution';
import { THEME_INIT_SCRIPT } from './lib/theme';

// The document shell (the index.html replacement), picked up by the
// src/Document.* convention; it must render the full <html> and ships no
// client JS. <HydrationScript /> is stripped from the prerendered shell in
// client mode and activates under `ssr: true`.
export default function Document(props: ParentProps) {
  const faviconHref = getInstitutionFavicon();
  const logoPngHref = getInstitutionLogo();
  const appleTouchIconHref = getInstitutionAppleTouchIcon();

  return (
    <html lang={currentLocale()}>
      <head>
        <meta charset="utf-8" />
        <meta name="viewport" content="width=device-width, initial-scale=1" />
        <link rel="icon" type="image/x-icon" href={faviconHref} />
        <Show when={logoPngHref}>{(href) => <link rel="icon" type="image/png" href={href()} />}</Show>
        <Show when={appleTouchIconHref}>{(href) => <link rel="apple-touch-icon" href={href()} />}</Show>
        {/* Static constant (no user input); escaped text children would corrupt the script. */}
        {/* oxlint-disable-next-line solid/no-innerhtml */}
        <script innerHTML={THEME_INIT_SCRIPT} />
        <HydrationScript />
      </head>
      <body>{props.children}</body>
    </html>
  );
}
