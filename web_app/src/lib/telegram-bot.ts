/**
 * Constants and command metadata for the Telegram account-services bot.
 * Kept in sync with `server/src/services/messenger/telegram.rs` and
 * `server/src/services/messenger/telegram/acquisition.rs`.
 */

export const TELEGRAM_BOT_USERNAME = 'bendo01_tritunas_bot';
export const TELEGRAM_BOT_HANDLE = `@${TELEGRAM_BOT_USERNAME}`;
export const TELEGRAM_BOT_URL = `https://t.me/${TELEGRAM_BOT_USERNAME}`;
export const TELEGRAM_TUTORIAL_PATH = '/authentification/telegram-bot-tutorial';

export const TELEGRAM_SESSION_TTL_MINUTES = 15;
export const TELEGRAM_RESET_TOKEN_TTL_HOURS = 1;
export const TELEGRAM_RESET_COOLDOWN_SECONDS = 60;
export const TELEGRAM_MIN_PASSWORD_LENGTH = 6;
export const TELEGRAM_MAX_PASSWORD_LENGTH = 128;

export const TELEGRAM_SHARE_CONTACT_BUTTON = '📱 Bagikan Nomor Telepon';
export const TELEGRAM_CANCEL_BUTTON = '❌ Batal';

export interface TelegramCommandSpec {
  command: string;
  aliases: string[];
  example: string;
  descKey: string;
}

export const TELEGRAM_COMMANDS: TelegramCommandSpec[] = [
  {
    command: '/start',
    aliases: [],
    example: '/start',
    descKey: 'au.tgCmdStartDesc',
  },
  {
    command: '/akuisisi',
    aliases: ['/daftar', '/claim', '/acquire'],
    example: '/akuisisi',
    descKey: 'au.tgCmdAkuisisiDesc',
  },
  {
    command: '/reset',
    aliases: ['/recovery', '/recover', '/forgot'],
    example: '/reset nama@kampus.ac.id',
    descKey: 'au.tgCmdResetDesc',
  },
  {
    command: '/cancel',
    aliases: [TELEGRAM_CANCEL_BUTTON],
    example: '/cancel',
    descKey: 'au.tgCmdCancelDesc',
  },
  {
    command: '/help',
    aliases: [],
    example: '/help',
    descKey: 'au.tgCmdHelpDesc',
  },
];
