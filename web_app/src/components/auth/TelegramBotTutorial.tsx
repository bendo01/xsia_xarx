import {
  ArrowLeft,
  ArrowRight,
  Check,
  CheckCircle2,
  Clock,
  Copy,
  ExternalLink,
  HelpCircle,
  KeyRound,
  Lock,
  MessageCircle,
  Send,
  ShieldAlert,
  ShieldCheck,
  Smartphone,
  Terminal,
  UserPlus,
  Zap,
} from '@lucide/solid';
import type { JSX } from '@solidjs/web';
import { For, Show, createEffect, createSignal } from 'solid-js';
import { toast } from 'solid-sonner';

import { t } from '../../i18n';
import { getInstitutionLogo } from '../../lib/institution';
import {
  TELEGRAM_BOT_HANDLE,
  TELEGRAM_BOT_URL,
  TELEGRAM_CANCEL_BUTTON,
  TELEGRAM_SHARE_CONTACT_BUTTON,
} from '../../lib/telegram-bot';
import QrDisplay from '../lecturer/QrDisplay';
import LocaleToggle from '../navigation/LocaleToggle';
import ThemeToggle from '../navigation/ThemeToggle';

export type TutorialTab = 'all' | 'acquisition' | 'recovery' | 'commands' | 'faq';

export function parseTutorialTab(raw: string | string[] | undefined): TutorialTab {
  const value = Array.isArray(raw) ? raw[0] : raw;
  if (
    value === 'acquisition' ||
    value === 'recovery' ||
    value === 'commands' ||
    value === 'faq'
  ) {
    return value;
  }
  return 'all';
}

interface StepItem {
  tag: string;
  title: string;
  description: string;
  command?: string;
  highlight?: string;
}

interface ChatMessage {
  sender: 'user' | 'bot';
  text: string;
  showKeyboard?: boolean;
}

interface CommandRow {
  command: string;
  aliases: string[];
  example: string;
  description: string;
}

interface FaqItem {
  question: string;
  answer: string;
}

const getAcqPrereqs = (): string[] => [
  t('au.tgAcqPrereq1'),
  t('au.tgAcqPrereq2'),
  t('au.tgAcqPrereq3'),
  t('au.tgAcqPrereq4'),
  t('au.tgAcqPrereq5'),
];

const getAcqSteps = (): StepItem[] => [
  {
    tag: t('au.tgAcqStep0Tag'),
    title: t('au.tgAcqStep0Title'),
    description: t('au.tgAcqStep0Desc'),
    command: '/akuisisi',
  },
  {
    tag: t('au.tgAcqStep1Tag'),
    title: t('au.tgAcqStep1Title'),
    description: t('au.tgAcqStep1Desc'),
  },
  {
    tag: t('au.tgAcqStep2Tag'),
    title: t('au.tgAcqStep2Title'),
    description: t('au.tgAcqStep2Desc'),
  },
  {
    tag: t('au.tgAcqStep3Tag'),
    title: t('au.tgAcqStep3Title'),
    description: t('au.tgAcqStep3Desc'),
    highlight: TELEGRAM_SHARE_CONTACT_BUTTON,
  },
  {
    tag: t('au.tgAcqStep4Tag'),
    title: t('au.tgAcqStep4Title'),
    description: t('au.tgAcqStep4Desc'),
  },
  {
    tag: t('au.tgAcqStep5Tag'),
    title: t('au.tgAcqStep5Title'),
    description: t('au.tgAcqStep5Desc'),
  },
];

const getAcqChatPreview = (): ChatMessage[] => [
  { sender: 'user', text: t('au.tgChatUser1') },
  { sender: 'bot', text: t('au.tgChatBot1') },
  { sender: 'user', text: t('au.tgChatUser2') },
  { sender: 'bot', text: t('au.tgChatBot2') },
  { sender: 'user', text: t('au.tgChatUser3') },
  { sender: 'bot', text: t('au.tgChatBot3'), showKeyboard: true },
  { sender: 'user', text: t('au.tgChatUser4') },
  { sender: 'bot', text: t('au.tgChatBot4') },
  { sender: 'user', text: t('au.tgChatUser5') },
  { sender: 'bot', text: t('au.tgChatBot5') },
  { sender: 'user', text: t('au.tgChatUser6') },
  { sender: 'bot', text: t('au.tgChatBot6') },
];

const getResetFirstSteps = (): { title: string; description: string; command?: string; highlight?: string }[] => [
  {
    title: t('au.tgResetStep1Title'),
    description: t('au.tgResetStep1Desc'),
    command: '/reset',
  },
  {
    title: t('au.tgResetStep2Title'),
    description: t('au.tgResetStep2Desc'),
  },
  {
    title: t('au.tgResetStep3Title'),
    description: t('au.tgResetStep3Desc'),
    highlight: TELEGRAM_SHARE_CONTACT_BUTTON,
  },
  {
    title: t('au.tgResetStep4Title'),
    description: t('au.tgResetStep4Desc'),
  },
];

const getResetChatPreview = (): ChatMessage[] => [
  { sender: 'user', text: t('au.tgResetChatUser1') },
  { sender: 'bot', text: t('au.tgResetChatBot1'), showKeyboard: true },
  { sender: 'user', text: t('au.tgResetChatUser2') },
  { sender: 'bot', text: t('au.tgResetChatBot2') },
];

const getCommands = (): CommandRow[] => [
  {
    command: '/start',
    aliases: [],
    example: '/start',
    description: t('au.tgCmdStartDesc'),
  },
  {
    command: '/akuisisi',
    aliases: ['/daftar', '/claim', '/acquire'],
    example: '/akuisisi',
    description: t('au.tgCmdAkuisisiDesc'),
  },
  {
    command: '/reset',
    aliases: ['/recovery', '/recover', '/forgot'],
    example: '/reset nama@kampus.ac.id',
    description: t('au.tgCmdResetDesc'),
  },
  {
    command: '/cancel',
    aliases: [TELEGRAM_CANCEL_BUTTON],
    example: '/cancel',
    description: t('au.tgCmdCancelDesc'),
  },
  {
    command: '/help',
    aliases: [],
    example: '/help',
    description: t('au.tgCmdHelpDesc'),
  },
];

const getFaqs = (): FaqItem[] => [
  { question: t('au.tgFaq1Q'), answer: t('au.tgFaq1A') },
  { question: t('au.tgFaq2Q'), answer: t('au.tgFaq2A') },
  { question: t('au.tgFaq3Q'), answer: t('au.tgFaq3A') },
  { question: t('au.tgFaq4Q'), answer: t('au.tgFaq4A') },
  { question: t('au.tgFaq5Q'), answer: t('au.tgFaq5A') },
  { question: t('au.tgFaq6Q'), answer: t('au.tgFaq6A') },
  { question: t('au.tgFaq7Q'), answer: t('au.tgFaq7A') },
  { question: t('au.tgFaq8Q'), answer: t('au.tgFaq8A') },
];

function SectionHeading(props: { number: string; title: string; subtitle: string; accent?: 'emerald' | 'sky' }) {
  return (
    <div class="mb-6">
      <div
        class={[
          'inline-flex items-center gap-2 px-2.5 py-0.5 rounded-xs text-xs font-mono font-bold uppercase mb-2 border',
          props.accent === 'sky'
            ? 'bg-sky-500/10 text-sky-700 dark:text-sky-300 border-sky-500/25'
            : 'bg-emerald-500/10 text-emerald-700 dark:text-emerald-400 border-emerald-500/20',
        ]}
      >
        {t('au.bagian')} {props.number}
      </div>
      <h2 class="text-xl sm:text-2xl font-bold text-foreground tracking-wide mb-1">{props.title}</h2>
      <p class="text-sm text-muted-foreground leading-relaxed max-w-3xl">{props.subtitle}</p>
    </div>
  );
}

function Card(props: { children: JSX.Element; class?: string }) {
  return (
    <div
      class={['bg-white/85 dark:bg-slate-900/60 backdrop-blur-xl border border-neutral-200 dark:border-slate-800 rounded-xs p-6 sm:p-8 shadow-xl', props.class]}
    >
      {props.children}
    </div>
  );
}

function CopyChip(props: { value: string; label?: string; copied: boolean; onCopy: (value: string) => void }) {
  return (
    <button
      type="button"
      onClick={() => props.onCopy(props.value)}
      class="inline-flex items-center gap-1.5 rounded-xs border border-neutral-300 dark:border-slate-700 bg-neutral-100 dark:bg-slate-800/80 hover:bg-neutral-200 dark:hover:bg-slate-700 px-2.5 py-1 text-xs font-mono font-semibold text-foreground transition-colors cursor-pointer"
      aria-label={`${props.label ?? t('au.tgCopyCommand')} ${props.value}`}
    >
      <span>{props.value}</span>
      <Show when={props.copied} fallback={<Copy class="size-3 text-muted-foreground" />}>
        <Check class="size-3 text-emerald-600 dark:text-emerald-400" />
      </Show>
    </button>
  );
}

function TelegramChatPreview(props: { title: string; subtitle: string; messages: ChatMessage[] }) {
  return (
    <div class="rounded-xs border border-neutral-200 dark:border-slate-800 bg-neutral-100/80 dark:bg-slate-950/70 overflow-hidden shadow-lg">
      <div class="flex items-center justify-between gap-3 px-4 py-3 bg-sky-600 dark:bg-sky-900/80 text-white">
        <div class="flex items-center gap-2.5 min-w-0">
          <div class="size-8 shrink-0 rounded-full bg-white/15 flex items-center justify-center">
            <Send class="size-4" />
          </div>
          <div class="min-w-0">
            <p class="text-sm font-bold truncate">{props.title}</p>
            <p class="text-[11px] text-sky-100/90 truncate">{props.subtitle}</p>
          </div>
        </div>
        <a
          href={TELEGRAM_BOT_URL}
          target="_blank"
          rel="noopener noreferrer"
          class="shrink-0 inline-flex items-center gap-1 rounded-xs bg-white/15 hover:bg-white/25 px-2.5 py-1 text-[11px] font-semibold transition-colors"
        >
          <span>{TELEGRAM_BOT_HANDLE}</span>
          <ExternalLink class="size-3" />
        </a>
      </div>

      <div class="p-4 space-y-2.5 max-h-[420px] overflow-y-auto">
        <For each={props.messages}>
          {(msg) => (
            <div class={['flex flex-col', msg.sender === 'user' ? 'items-end' : 'items-start']}>
              <div
                class={[
                  'max-w-[88%] rounded-xs px-3 py-2 text-xs leading-relaxed shadow-xs',
                  msg.sender === 'user'
                    ? 'bg-emerald-600 text-white'
                    : 'bg-white dark:bg-slate-800/90 text-foreground border border-neutral-200 dark:border-slate-700',
                ]}
              >
                {msg.text}
              </div>
              <Show when={msg.showKeyboard}>
                <div class="mt-1.5 w-full max-w-[260px] space-y-1.5 rounded-xs border border-sky-500/30 bg-sky-50/90 dark:bg-sky-950/50 p-2">
                  <div class="rounded-xs bg-sky-600 text-white text-center text-[11px] font-semibold py-1.5 px-2">
                    {TELEGRAM_SHARE_CONTACT_BUTTON}
                  </div>
                  <div class="rounded-xs bg-neutral-200 dark:bg-slate-800 text-foreground text-center text-[11px] font-medium py-1 px-2">
                    {TELEGRAM_CANCEL_BUTTON}
                  </div>
                </div>
              </Show>
            </div>
          )}
        </For>
      </div>
    </div>
  );
}

/**
 * Guest-accessible tutorial explaining how to perform student account acquisition
 * (`/akuisisi`) and password recovery (`/reset`) via the official Telegram bot.
 */
export default function TelegramBotTutorial(props: { initialTab?: TutorialTab }) {
  const [activeTab, setActiveTab] = createSignal<TutorialTab>('all');
  const [copiedValue, setCopiedValue] = createSignal<string | null>(null);
  const [logoFailed, setLogoFailed] = createSignal(false);

  createEffect(
    () => props.initialTab,
    (tab) => {
      if (tab) setActiveTab(tab);
    },
  );

  const logo = () => getInstitutionLogo();
  const showSection = (section: Exclude<TutorialTab, 'all'>) =>
    activeTab() === 'all' || activeTab() === section;

  const copyText = async (value: string) => {
    try {
      await navigator.clipboard?.writeText(value);
      setCopiedValue(value);
      toast.success(t('au.tgCopiedToast', { value }));
      setTimeout(() => {
        if (copiedValue() === value) setCopiedValue(null);
      }, 2000);
    } catch {
      toast.info(value);
    }
  };

  const tabs = (): { id: TutorialTab; label: string }[] => [
    { id: 'all', label: t('au.tgFilterAll') },
    { id: 'acquisition', label: t('au.tgFilterAcq') },
    { id: 'recovery', label: t('au.tgFilterReset') },
    { id: 'commands', label: t('au.tgFilterCommands') },
    { id: 'faq', label: t('au.tgFilterFaq') },
  ];

  const selectAndScroll = (tab: Exclude<TutorialTab, 'all'>, elementId: string) => {
    setActiveTab(tab);
    if (typeof document !== 'undefined') {
      requestAnimationFrame(() => {
        document.getElementById(elementId)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
      });
    }
  };

  return (
    <div class="min-h-screen flex flex-col bg-neutral-50 dark:bg-[#0A0F1D] text-foreground selection:bg-emerald-500/30 selection:text-emerald-200">
      <header class="sticky top-0 z-30 border-b border-neutral-200/80 dark:border-slate-800/80 bg-white/80 dark:bg-[#0A0F1D]/80 backdrop-blur-xl">
        <div class="max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 py-3 flex items-center justify-between gap-3">
          <div class="flex items-center gap-3 text-xs font-semibold">
            <a
              href="/"
              class="inline-flex items-center gap-1.5 text-muted-foreground hover:text-foreground transition-colors"
            >
              <ArrowLeft class="size-3.5" />
              <span>{t('au.tgNavHome')}</span>
            </a>
            <span class="text-neutral-300 dark:text-slate-700" aria-hidden="true">/</span>
            <a
              href="/authentification/login_with_session"
              class="text-emerald-700 dark:text-emerald-400 hover:underline"
            >
              {t('au.tgNavLogin')}
            </a>
          </div>
          <div class="flex items-center gap-2">
            <ThemeToggle />
            <LocaleToggle />
          </div>
        </div>
      </header>

      <main class="flex-1 relative overflow-hidden">
        {/* Ambient glowing background shapes */}
        <div
          class="absolute inset-0 pointer-events-none z-0 overflow-hidden opacity-50 dark:opacity-100"
          aria-hidden="true"
        >
          <div class="absolute top-[-20%] left-[-10%] w-[65%] h-[65%] bg-[#0f3460]/40 rounded-xs blur-[140px] opacity-70" />
          <div class="absolute top-[35%] right-[-15%] w-[60%] h-[60%] bg-[#0d9488]/20 rounded-xs blur-[150px] opacity-60" />
          <div class="absolute bottom-[-20%] left-[20%] w-[55%] h-[55%] bg-[#3b82f6]/20 rounded-xs blur-[140px] opacity-50" />
        </div>

        <article class="relative z-10 max-w-5xl mx-auto px-4 sm:px-6 lg:px-8 py-10 sm:py-14 space-y-10">
          {/* Hero */}
          <header class="flex flex-col items-center text-center">
            <Show
              when={logo() && !logoFailed()}
              fallback={<ShieldCheck class="size-12 text-emerald-600 dark:text-emerald-400 mb-5" />}
            >
              <img
                src={logo()!}
                alt={t('au.logoInstitusi')}
                onError={() => setLogoFailed(true)}
                class="h-20 sm:h-24 w-auto object-contain mb-5 drop-shadow-[0_0_25px_rgba(16,185,129,0.35)]"
              />
            </Show>

            <div class="inline-flex items-center gap-2 px-3.5 py-1.5 rounded-xs bg-sky-500/10 border border-sky-500/30 text-sky-700 dark:text-sky-300 text-xs font-semibold tracking-wide uppercase mb-5">
              <span class="size-2 rounded-xs bg-sky-400 animate-pulse" />
              <span>{t('au.tgHeroBadge')}</span>
            </div>

            <h1 class="text-3xl sm:text-5xl font-extrabold tracking-tight text-foreground max-w-3xl leading-tight mb-4">
              {t('au.tgHeroTitle')}
            </h1>

            <p class="text-base sm:text-lg text-muted-foreground max-w-2xl leading-relaxed mb-8">
              {t('au.tgHeroSubtitle')}
            </p>

            <div class="flex flex-wrap items-center justify-center gap-3">
              <a
                href={TELEGRAM_BOT_URL}
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center gap-2.5 px-6 py-3.5 rounded-xs bg-sky-600 hover:bg-sky-500 text-white font-semibold text-sm transition-all shadow-[0_0_25px_rgba(14,165,233,0.35)] hover:-translate-y-0.5"
              >
                <Send class="size-4" />
                <span>{t('au.tgOpenBotCta')}</span>
                <ExternalLink class="size-3.5 opacity-85" />
              </a>

              <a
                href="/authentification/password-reset"
                class="inline-flex items-center gap-2 px-5 py-3.5 rounded-xs bg-emerald-600 hover:bg-emerald-500 text-white text-sm font-semibold transition-all"
              >
                <KeyRound class="size-4" />
                <span>{t('au.tgResetPageCta')}</span>
              </a>

              <a
                href="/authentification/login_with_session"
                class="inline-flex items-center gap-2 px-5 py-3.5 rounded-xs bg-neutral-100 dark:bg-slate-800/80 hover:bg-neutral-200 dark:hover:bg-slate-700/80 border border-neutral-300 dark:border-slate-700 text-neutral-700 dark:text-neutral-200 text-sm font-semibold transition-all"
              >
                <span>{t('au.tgLoginCta')}</span>
              </a>
            </div>
          </header>

          {/* Official Bot Quick-Access Card + QR Code + Key Security Facts */}
          <Card>
            <div class="grid grid-cols-1 md:grid-cols-[1fr_auto] gap-6 items-center">
              <div class="space-y-4">
                <div>
                  <p class="text-xs font-mono uppercase tracking-wider text-sky-700 dark:text-sky-400 font-bold mb-1">
                    {t('au.tgBotCardLabel')}
                  </p>
                  <div class="flex flex-wrap items-center gap-2.5">
                    <a
                      href={TELEGRAM_BOT_URL}
                      target="_blank"
                      rel="noopener noreferrer"
                      class="text-lg sm:text-xl font-bold font-mono text-foreground hover:text-sky-600 dark:hover:text-sky-400 transition-colors break-all"
                    >
                      {TELEGRAM_BOT_URL}
                    </a>
                    <button
                      type="button"
                      onClick={() => void copyText(TELEGRAM_BOT_URL)}
                      class="inline-flex items-center gap-1.5 rounded-xs border border-neutral-300 dark:border-slate-700 bg-neutral-100 dark:bg-slate-800 hover:bg-neutral-200 dark:hover:bg-slate-700 px-2.5 py-1 text-xs font-semibold text-foreground transition-colors cursor-pointer"
                    >
                      <Show when={copiedValue() === TELEGRAM_BOT_URL} fallback={<Copy class="size-3.5" />}>
                        <Check class="size-3.5 text-emerald-600 dark:text-emerald-400" />
                      </Show>
                      <span>{copiedValue() === TELEGRAM_BOT_URL ? t('au.tgCopied') : t('au.tgCopyLink')}</span>
                    </button>
                  </div>
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
                  <div class="p-3.5 rounded-xs bg-neutral-100/80 dark:bg-slate-950/50 border border-neutral-200 dark:border-slate-800/80 flex items-start gap-2.5">
                    <MessageCircle class="size-4 shrink-0 text-sky-600 dark:text-sky-400 mt-0.5" />
                    <div>
                      <p class="text-xs font-bold text-foreground">{t('au.tgFactDmTitle')}</p>
                      <p class="text-xs text-muted-foreground leading-relaxed mt-0.5">{t('au.tgFactDmDesc')}</p>
                    </div>
                  </div>
                  <div class="p-3.5 rounded-xs bg-neutral-100/80 dark:bg-slate-950/50 border border-neutral-200 dark:border-slate-800/80 flex items-start gap-2.5">
                    <Clock class="size-4 shrink-0 text-amber-600 dark:text-amber-400 mt-0.5" />
                    <div>
                      <p class="text-xs font-bold text-foreground">{t('au.tgFactSessionTitle')}</p>
                      <p class="text-xs text-muted-foreground leading-relaxed mt-0.5">{t('au.tgFactSessionDesc')}</p>
                    </div>
                  </div>
                  <div class="p-3.5 rounded-xs bg-neutral-100/80 dark:bg-slate-950/50 border border-neutral-200 dark:border-slate-800/80 flex items-start gap-2.5">
                    <KeyRound class="size-4 shrink-0 text-emerald-600 dark:text-emerald-400 mt-0.5" />
                    <div>
                      <p class="text-xs font-bold text-foreground">{t('au.tgFactTokenTitle')}</p>
                      <p class="text-xs text-muted-foreground leading-relaxed mt-0.5">{t('au.tgFactTokenDesc')}</p>
                    </div>
                  </div>
                  <div class="p-3.5 rounded-xs bg-neutral-100/80 dark:bg-slate-950/50 border border-neutral-200 dark:border-slate-800/80 flex items-start gap-2.5">
                    <ShieldCheck class="size-4 shrink-0 text-indigo-600 dark:text-indigo-400 mt-0.5" />
                    <div>
                      <p class="text-xs font-bold text-foreground">{t('au.tgFactCooldownTitle')}</p>
                      <p class="text-xs text-muted-foreground leading-relaxed mt-0.5">{t('au.tgFactCooldownDesc')}</p>
                    </div>
                  </div>
                </div>
              </div>

              <div class="flex flex-col items-center justify-center rounded-xs border border-neutral-200 dark:border-slate-800 bg-neutral-100/70 dark:bg-slate-950/50 p-4 text-center md:w-52">
                <div class="rounded-xs bg-white p-2 shadow-sm border border-neutral-200">
                  <QrDisplay value={TELEGRAM_BOT_URL} size={144} label={t('au.tgQrAlt')} />
                </div>
                <p class="mt-2.5 text-[11px] text-muted-foreground leading-snug">
                  {t('au.tgBotCardScanHint')}
                </p>
              </div>
            </div>
          </Card>

          {/* Service Overview Comparison */}
          <section class="space-y-4">
            <h2 class="text-lg font-bold text-foreground">{t('au.tgOverviewTitle')}</h2>
            <div class="grid grid-cols-1 md:grid-cols-2 gap-4">
              <div class="bg-white/85 dark:bg-slate-900/60 border border-emerald-500/25 rounded-xs p-5 flex flex-col justify-between gap-4 shadow-md">
                <div class="space-y-2.5">
                  <div class="flex items-center justify-between gap-2">
                    <span class="inline-flex items-center gap-1.5 text-[11px] font-bold px-2 py-0.5 rounded-xs bg-emerald-500/10 text-emerald-700 dark:text-emerald-300 border border-emerald-500/30">
                      <UserPlus class="size-3.5" />
                      <span>{t('au.tgOverviewAcqBadge')}</span>
                    </span>
                    <CopyChip
                      value="/akuisisi"
                      copied={copiedValue() === '/akuisisi'}
                      onCopy={(v) => void copyText(v)}
                    />
                  </div>
                  <h3 class="text-base font-bold text-foreground">{t('au.tgOverviewAcqTitle')}</h3>
                  <p class="text-sm text-muted-foreground leading-relaxed">{t('au.tgOverviewAcqDesc')}</p>
                </div>
                <button
                  type="button"
                  onClick={() => selectAndScroll('acquisition', 'account-acquisition')}
                  class="inline-flex items-center gap-1.5 text-xs font-semibold text-emerald-700 dark:text-emerald-400 hover:underline self-start cursor-pointer"
                >
                  <span>{t('au.tgOverviewAcqAction')}</span>
                  <ArrowRight class="size-3.5" />
                </button>
              </div>

              <div class="bg-white/85 dark:bg-slate-900/60 border border-sky-500/25 rounded-xs p-5 flex flex-col justify-between gap-4 shadow-md">
                <div class="space-y-2.5">
                  <div class="flex items-center justify-between gap-2">
                    <span class="inline-flex items-center gap-1.5 text-[11px] font-bold px-2 py-0.5 rounded-xs bg-sky-500/10 text-sky-700 dark:text-sky-300 border border-sky-500/30">
                      <KeyRound class="size-3.5" />
                      <span>{t('au.tgOverviewResetBadge')}</span>
                    </span>
                    <CopyChip
                      value="/reset"
                      copied={copiedValue() === '/reset'}
                      onCopy={(v) => void copyText(v)}
                    />
                  </div>
                  <h3 class="text-base font-bold text-foreground">{t('au.tgOverviewResetTitle')}</h3>
                  <p class="text-sm text-muted-foreground leading-relaxed">{t('au.tgOverviewResetDesc')}</p>
                </div>
                <button
                  type="button"
                  onClick={() => selectAndScroll('recovery', 'password-recovery')}
                  class="inline-flex items-center gap-1.5 text-xs font-semibold text-sky-700 dark:text-sky-400 hover:underline self-start cursor-pointer"
                >
                  <span>{t('au.tgOverviewResetAction')}</span>
                  <ArrowRight class="size-3.5" />
                </button>
              </div>
            </div>
          </section>

          {/* Filter Pills */}
          <nav
            aria-label={t('au.tgFilterLabel')}
            class="flex flex-wrap items-center gap-2 pt-2 border-t border-neutral-200 dark:border-slate-800/80"
          >
            <span class="text-xs font-semibold text-muted-foreground mr-1">{t('au.tgFilterLabel')}</span>
            <For each={tabs()}>
              {(tab) => (
                <button
                  type="button"
                  aria-pressed={activeTab() === tab.id ? 'true' : 'false'}
                  onClick={() => setActiveTab(tab.id)}
                  class={[
                    'px-3 py-1.5 rounded-xs text-xs font-semibold border transition-colors cursor-pointer',
                    activeTab() === tab.id
                      ? 'bg-emerald-600 text-white border-emerald-600 shadow-xs'
                      : 'bg-white/80 dark:bg-slate-900/60 text-muted-foreground border-neutral-200 dark:border-slate-800 hover:text-foreground hover:border-neutral-400 dark:hover:border-slate-600',
                  ]}
                >
                  {tab.label}
                </button>
              )}
            </For>
          </nav>

          {/* PART 1: ACCOUNT ACQUISITION (/akuisisi) */}
          <Show when={showSection('acquisition')}>
            <section id="account-acquisition" class="scroll-mt-20 space-y-6">
              <SectionHeading
                number="1"
                title={t('au.tgAcqSectionTitle')}
                subtitle={t('au.tgAcqSectionSubtitle')}
              />

              {/* Prerequisites */}
              <Card>
                <h3 class="text-base font-bold text-foreground mb-3 flex items-center gap-2">
                  <CheckCircle2 class="size-4 text-emerald-600 dark:text-emerald-400" />
                  <span>{t('au.tgAcqPrereqTitle')}</span>
                </h3>
                <ul class="grid grid-cols-1 sm:grid-cols-2 gap-2.5 text-sm text-muted-foreground">
                  <For each={getAcqPrereqs()}>
                    {(item) => (
                      <li class="flex items-start gap-2">
                        <Check class="size-4 mt-0.5 shrink-0 text-emerald-600 dark:text-emerald-400" />
                        <span>{item}</span>
                      </li>
                    )}
                  </For>
                </ul>
              </Card>

              {/* Steps + Chat Preview */}
              <div class="grid grid-cols-1 lg:grid-cols-[1.25fr_0.95fr] gap-6 items-start">
                <ol class="space-y-3">
                  <For each={getAcqSteps()}>
                    {(step, idx) => (
                      <li class="bg-white/85 dark:bg-slate-900/60 border border-neutral-200 dark:border-slate-800 rounded-xs p-5 space-y-2.5 shadow-sm">
                        <div class="flex flex-wrap items-center justify-between gap-2">
                          <div class="flex items-center gap-2.5">
                            <span class="size-6 shrink-0 rounded-xs bg-emerald-600 text-white text-xs font-bold font-mono flex items-center justify-center">
                              {idx() + 1}
                            </span>
                            <span class="text-[11px] font-mono font-bold uppercase tracking-wide text-emerald-700 dark:text-emerald-400">
                              {step.tag}
                            </span>
                          </div>
                          <Show when={step.command}>
                            {(cmd) => (
                              <CopyChip
                                value={cmd()}
                                copied={copiedValue() === cmd()}
                                onCopy={(v) => void copyText(v)}
                              />
                            )}
                          </Show>
                        </div>
                        <h3 class="text-base font-bold text-foreground">{step.title}</h3>
                        <p class="text-sm text-muted-foreground leading-relaxed">{step.description}</p>
                        <Show when={step.highlight}>
                          {(label) => (
                            <div class="inline-flex items-center gap-2 rounded-xs bg-sky-600/10 border border-sky-500/30 px-3 py-1.5 text-xs font-semibold text-sky-800 dark:text-sky-200">
                              <Smartphone class="size-3.5 shrink-0" />
                              <span>{label()}</span>
                            </div>
                          )}
                        </Show>
                      </li>
                    )}
                  </For>
                </ol>

                <div class="space-y-4 lg:sticky lg:top-20">
                  <TelegramChatPreview
                    title={t('au.tgAcqChatTitle')}
                    subtitle={t('au.tgAcqChatSub')}
                    messages={getAcqChatPreview()}
                  />

                  <div class="rounded-xs border border-amber-500/30 bg-amber-50/80 dark:bg-amber-950/30 p-4 space-y-2.5">
                    <div class="flex items-start gap-2">
                      <ShieldAlert class="size-4 shrink-0 text-amber-700 dark:text-amber-400 mt-0.5" />
                      <h4 class="text-sm font-bold text-foreground">{t('au.tgAcqExistingTitle')}</h4>
                    </div>
                    <ul class="space-y-2 text-xs text-muted-foreground leading-relaxed">
                      <li class="flex items-start gap-2">
                        <span class="size-1.5 mt-1.5 shrink-0 rounded-xs bg-emerald-500" />
                        <span>{t('au.tgAcqExistingMatch')}</span>
                      </li>
                      <li class="flex items-start gap-2">
                        <span class="size-1.5 mt-1.5 shrink-0 rounded-xs bg-amber-500" />
                        <span>{t('au.tgAcqExistingMismatch')}</span>
                      </li>
                    </ul>
                  </div>

                  <div class="flex flex-wrap items-center justify-between gap-2 text-xs">
                    <a
                      href="/authentification/account-acquisition-request"
                      class="inline-flex items-center gap-1.5 font-semibold text-emerald-700 dark:text-emerald-400 hover:underline"
                    >
                      <span>{t('au.tgAcqWebAlt')}</span>
                      <ArrowRight class="size-3.5" />
                    </a>
                  </div>
                </div>
              </div>
            </section>
          </Show>

          {/* PART 2: PASSWORD RECOVERY (/reset) */}
          <Show when={showSection('recovery')}>
            <section id="password-recovery" class="scroll-mt-20 space-y-6">
              <SectionHeading
                number="2"
                accent="sky"
                title={t('au.tgResetSectionTitle')}
                subtitle={t('au.tgResetSectionSubtitle')}
              />

              {/* Fast Path vs First-Time Verification */}
              <div class="grid grid-cols-1 lg:grid-cols-[1.25fr_0.95fr] gap-6 items-start">
                <div class="space-y-5">
                  {/* Fast Path Card */}
                  <div class="bg-linear-to-br from-emerald-50/90 dark:from-emerald-950/35 to-white/90 dark:to-slate-900/70 border border-emerald-500/30 rounded-xs p-5 sm:p-6 space-y-3 shadow-sm">
                    <div class="flex flex-wrap items-center justify-between gap-2">
                      <span class="inline-flex items-center gap-1.5 text-[11px] font-bold px-2.5 py-0.5 rounded-xs bg-emerald-600 text-white">
                        <Zap class="size-3" />
                        <span>{t('au.tgResetFastBadge')}</span>
                      </span>
                      <CopyChip
                        value="/reset"
                        copied={copiedValue() === '/reset'}
                        onCopy={(v) => void copyText(v)}
                      />
                    </div>
                    <h3 class="text-base font-bold text-foreground">{t('au.tgResetFastTitle')}</h3>
                    <p class="text-sm text-muted-foreground leading-relaxed">{t('au.tgResetFastDesc')}</p>
                    <ol class="space-y-1.5 text-sm text-foreground/90">
                      <For each={[t('au.tgResetFastPoint1'), t('au.tgResetFastPoint2'), t('au.tgResetFastPoint3')]}>
                        {(pt, i) => (
                          <li class="flex items-start gap-2.5">
                            <span class="size-5 mt-0.5 shrink-0 rounded-xs bg-emerald-600/15 text-emerald-700 dark:text-emerald-300 text-xs font-mono font-bold flex items-center justify-center">
                              {i() + 1}
                            </span>
                            <span class="leading-relaxed">{pt}</span>
                          </li>
                        )}
                      </For>
                    </ol>
                  </div>

                  {/* First-Time Verification Steps */}
                  <Card class="p-5! sm:p-6! space-y-4">
                    <div class="space-y-1">
                      <span class="inline-flex items-center gap-1.5 text-[11px] font-bold px-2.5 py-0.5 rounded-xs bg-sky-500/10 text-sky-700 dark:text-sky-300 border border-sky-500/30">
                        <Smartphone class="size-3" />
                        <span>{t('au.tgResetFirstBadge')}</span>
                      </span>
                      <h3 class="text-base font-bold text-foreground pt-1">{t('au.tgResetFirstTitle')}</h3>
                      <p class="text-sm text-muted-foreground leading-relaxed">{t('au.tgResetFirstDesc')}</p>
                    </div>

                    <div class="space-y-3">
                      <For each={getResetFirstSteps()}>
                        {(step) => (
                          <div class="rounded-xs border border-neutral-200 dark:border-slate-800 bg-neutral-50/80 dark:bg-slate-950/40 p-4 space-y-2">
                            <div class="flex flex-wrap items-center justify-between gap-2">
                              <h4 class="text-sm font-bold text-foreground">{step.title}</h4>
                              <Show when={step.command}>
                                {(cmd) => (
                                  <CopyChip
                                    value={cmd()}
                                    copied={copiedValue() === cmd()}
                                    onCopy={(v) => void copyText(v)}
                                  />
                                )}
                              </Show>
                            </div>
                            <p class="text-xs sm:text-sm text-muted-foreground leading-relaxed">
                              {step.description}
                            </p>
                            <Show when={step.highlight}>
                              {(label) => (
                                <div class="inline-flex items-center gap-2 rounded-xs bg-sky-600/10 border border-sky-500/30 px-3 py-1.5 text-xs font-semibold text-sky-800 dark:text-sky-200">
                                  <Smartphone class="size-3.5 shrink-0" />
                                  <span>{label()}</span>
                                </div>
                              )}
                            </Show>
                          </div>
                        )}
                      </For>
                    </div>
                  </Card>

                  {/* Final Step on Web Portal */}
                  <Card class="p-5! sm:p-6! space-y-4 border-emerald-500/25!">
                    <div class="flex items-start gap-2.5">
                      <Lock class="size-5 shrink-0 text-emerald-600 dark:text-emerald-400 mt-0.5" />
                      <div>
                        <h3 class="text-base font-bold text-foreground">{t('au.tgResetWebTitle')}</h3>
                        <p class="text-sm text-muted-foreground mt-0.5">{t('au.tgResetWebDesc')}</p>
                      </div>
                    </div>

                    <ol class="space-y-2.5 text-sm text-muted-foreground">
                      <For each={[t('au.tgResetWebStep1'), t('au.tgResetWebStep2'), t('au.tgResetWebStep3')]}>
                        {(item, i) => (
                          <li class="flex items-start gap-2.5">
                            <span class="size-5 mt-0.5 shrink-0 rounded-xs bg-emerald-600 text-white text-xs font-mono font-bold flex items-center justify-center">
                              {i() + 1}
                            </span>
                            <span class="leading-relaxed">{item}</span>
                          </li>
                        )}
                      </For>
                    </ol>

                    <div class="flex flex-wrap items-center gap-4 pt-2">
                      <a
                        href="/authentification/password-reset"
                        class="inline-flex items-center gap-2 px-4 py-2.5 rounded-xs bg-emerald-600 hover:bg-emerald-500 text-white text-xs font-semibold transition-colors"
                      >
                        <KeyRound class="size-3.5" />
                        <span>{t('au.tgResetWebBtn')}</span>
                      </a>
                      <a
                        href="/authentification/forgot-password"
                        class="inline-flex items-center gap-1.5 text-xs font-semibold text-sky-700 dark:text-sky-400 hover:underline"
                      >
                        <span>{t('au.tgResetWebAlt')}</span>
                        <ArrowRight class="size-3.5" />
                      </a>
                    </div>
                  </Card>
                </div>

                {/* Right Column: Chat Preview + Security Rules */}
                <div class="space-y-4 lg:sticky lg:top-20">
                  <TelegramChatPreview
                    title={t('au.tgResetChatTitle')}
                    subtitle={t('au.tgResetChatSub')}
                    messages={getResetChatPreview()}
                  />

                  <div class="rounded-xs border border-neutral-200 dark:border-slate-800 bg-white/85 dark:bg-slate-900/60 p-5 space-y-3 shadow-sm">
                    <h4 class="text-sm font-bold text-foreground flex items-center gap-2">
                      <ShieldCheck class="size-4 text-sky-600 dark:text-sky-400" />
                      <span>{t('au.tgResetSecurityTitle')}</span>
                    </h4>
                    <ul class="space-y-2 text-xs text-muted-foreground leading-relaxed">
                      <For each={[t('au.tgResetSec1'), t('au.tgResetSec2'), t('au.tgResetSec3'), t('au.tgResetSec4')]}>
                        {(rule) => (
                          <li class="flex items-start gap-2">
                            <span class="size-1.5 mt-1.5 shrink-0 rounded-xs bg-sky-500" />
                            <span>{rule}</span>
                          </li>
                        )}
                      </For>
                    </ul>
                  </div>
                </div>
              </div>
            </section>
          </Show>

          {/* PART 3: COMMAND REFERENCE */}
          <Show when={showSection('commands')}>
            <section id="commands" class="scroll-mt-20">
              <SectionHeading
                number="3"
                title={t('au.tgCmdSectionTitle')}
                subtitle={t('au.tgCmdSectionSubtitle')}
              />
              <Card>
                <div class="overflow-x-auto">
                  <table class="w-full text-left text-sm">
                    <thead>
                      <tr class="text-xs font-mono uppercase tracking-wider text-muted-foreground border-b border-neutral-200 dark:border-slate-800">
                        <th class="py-2.5 pr-4 font-semibold">{t('au.tgCmdColCommand')}</th>
                        <th class="py-2.5 pr-4 font-semibold">{t('au.tgCmdColAliases')}</th>
                        <th class="py-2.5 pr-4 font-semibold">{t('au.tgCmdColExample')}</th>
                        <th class="py-2.5 font-semibold">{t('au.tgCmdColDesc')}</th>
                      </tr>
                    </thead>
                    <tbody>
                      <For each={getCommands()}>
                        {(row) => (
                          <tr class="border-b border-neutral-200 dark:border-slate-800/60 align-top">
                            <td class="py-3.5 pr-4 whitespace-nowrap">
                              <CopyChip
                                value={row.command}
                                copied={copiedValue() === row.command}
                                onCopy={(v) => void copyText(v)}
                              />
                            </td>
                            <td class="py-3.5 pr-4 text-xs font-mono text-muted-foreground whitespace-nowrap">
                              <Show when={row.aliases.length > 0} fallback={<span>{t('au.tgCmdNone')}</span>}>
                                <div class="flex flex-wrap gap-1.5">
                                  <For each={row.aliases}>
                                    {(alias) => (
                                      <span class="px-1.5 py-0.5 rounded-xs bg-neutral-100 dark:bg-slate-800 border border-neutral-200 dark:border-slate-700 text-foreground/90">
                                        {alias}
                                      </span>
                                    )}
                                  </For>
                                </div>
                              </Show>
                            </td>
                            <td class="py-3.5 pr-4 whitespace-nowrap">
                              <code class="text-xs font-mono text-emerald-700 dark:text-emerald-300 bg-emerald-500/10 px-2 py-1 rounded-xs">
                                {row.example}
                              </code>
                            </td>
                            <td class="py-3.5 text-muted-foreground leading-relaxed">{row.description}</td>
                          </tr>
                        )}
                      </For>
                    </tbody>
                  </table>
                </div>
              </Card>
            </section>
          </Show>

          {/* PART 4: FAQ */}
          <Show when={showSection('faq')}>
            <section id="faq" class="scroll-mt-20">
              <SectionHeading
                number="4"
                accent="sky"
                title={t('au.tgFaqSectionTitle')}
                subtitle={t('au.tgFaqSectionSubtitle')}
              />
              <div class="space-y-3">
                <For each={getFaqs()}>
                  {(faq) => (
                    <details class="group bg-white/85 dark:bg-slate-900/60 border border-neutral-200 dark:border-slate-800 rounded-xs p-5 shadow-xs">
                      <summary class="list-none [&::-webkit-details-marker]:hidden cursor-pointer flex items-center justify-between gap-4 text-sm font-semibold text-foreground">
                        <span class="flex items-start gap-2.5">
                          <HelpCircle class="size-4 shrink-0 text-sky-600 dark:text-sky-400 mt-0.5" />
                          <span>{faq.question}</span>
                        </span>
                        <svg
                          class="size-4 shrink-0 text-muted-foreground transition-transform group-open:rotate-180"
                          viewBox="0 0 24 24"
                          fill="none"
                          stroke="currentColor"
                          stroke-width="2"
                          stroke-linecap="round"
                          stroke-linejoin="round"
                          aria-hidden="true"
                        >
                          <path d="m6 9 6 6 6-6" />
                        </svg>
                      </summary>
                      <p class="mt-3 pl-6.5 text-sm text-muted-foreground leading-relaxed">{faq.answer}</p>
                    </details>
                  )}
                </For>
              </div>
            </section>
          </Show>

          {/* Closing CTA */}
          <section class="bg-linear-to-r from-sky-50 dark:from-sky-950/40 via-white/70 dark:via-slate-900/60 to-emerald-50 dark:to-emerald-950/40 border border-sky-500/25 rounded-xs p-6 sm:p-8 flex flex-col md:flex-row md:items-center justify-between gap-6">
            <div>
              <div class="inline-flex items-center gap-1.5 text-xs font-mono font-bold text-sky-700 dark:text-sky-300 mb-1">
                <Terminal class="size-3.5" />
                <span>{TELEGRAM_BOT_HANDLE}</span>
              </div>
              <h2 class="text-xl font-bold text-foreground mb-1">{t('au.tgClosingTitle')}</h2>
              <p class="text-sm text-muted-foreground">{t('au.tgClosingDesc')}</p>
            </div>
            <div class="flex flex-wrap items-center gap-3 shrink-0">
              <a
                href={TELEGRAM_BOT_URL}
                target="_blank"
                rel="noopener noreferrer"
                class="inline-flex items-center justify-center gap-2 px-5 py-3 rounded-xs bg-sky-600 hover:bg-sky-500 text-white text-sm font-semibold transition-colors"
              >
                <Send class="size-4" />
                <span>{t('au.tgOpenBotCta')}</span>
                <ExternalLink class="size-3.5" />
              </a>
              <a
                href="/authentification/login_with_session"
                class="inline-flex items-center justify-center gap-2 px-4 py-3 rounded-xs bg-white/90 dark:bg-slate-800 hover:bg-neutral-100 dark:hover:bg-slate-700 border border-neutral-300 dark:border-slate-700 text-foreground text-sm font-semibold transition-colors"
              >
                <span>{t('au.tgLoginCta')}</span>
              </a>
            </div>
          </section>

          <footer class="text-center pt-6 border-t border-neutral-200 dark:border-slate-800/80 text-xs text-neutral-500">
            {t('au.tgFooterHelp')}
          </footer>
        </article>
      </main>
    </div>
  );
}
