import {
  ArrowRight,
  BookOpen,
  CheckCircle2,
  ExternalLink,
  GraduationCap,
  KeyRound,
  LayoutDashboard,
  Lightbulb,
  Lock,
  LogIn,
  LogOut,
  Send,
  ShieldCheck,
  Sparkles,
  UserPlus,
  Users,
} from '@lucide/solid';
import type { JSX } from '@solidjs/web';
import { For, Show, createSignal } from 'solid-js';

import { t } from '../../i18n';
import { getInstitutionLogo } from '../../lib/institution';
import { LOGIN_PATH } from '../../lib/roles';
import { TELEGRAM_BOT_HANDLE, TELEGRAM_BOT_URL, TELEGRAM_TUTORIAL_PATH } from '../../lib/telegram-bot';
import ParticleCanvas from '../auth/ParticleCanvas';
import LocaleToggle from '../navigation/LocaleToggle';
import ThemeToggle from '../navigation/ThemeToggle';

export type GuideFilter = 'all' | 'login' | 'acquisition' | 'forgot' | 'reset';

export interface LandingPageProps {
  appName: string;
  authenticated: boolean;
  userName?: string | null;
  userEmail?: string | null;
  activeRole?: string | null;
  dashboardHref?: string;
  signOutAction?: JSX.FormHTMLAttributes<HTMLFormElement>['action'];
}

interface GuideCardSpec {
  id: Exclude<GuideFilter, 'all'>;
  accentBar: string;
  iconWrap: string;
  badgeClass: string;
  stepNumClass: string;
  buttonClass: string;
  titleKey: string;
  subtitleKey: string;
  badgeKey: string;
  buttonKey: string;
  href: string;
  telegramTab?: 'acquisition' | 'recovery';
  reqKeys: string[];
  steps: { titleKey: string; descKey: string }[];
  tipKey: string;
}

const GUIDE_SPECS: GuideCardSpec[] = [
  {
    id: 'login',
    accentBar: 'from-emerald-500 via-teal-500 to-sky-500',
    iconWrap: 'bg-emerald-500/10 text-emerald-700 ring-1 ring-emerald-500/20 dark:text-emerald-300',
    badgeClass: 'border-emerald-500/25 bg-emerald-500/10 text-emerald-700 dark:text-emerald-300',
    stepNumClass: 'bg-emerald-600 text-white dark:bg-emerald-500',
    buttonClass: 'bg-emerald-600 text-white hover:bg-emerald-700',
    titleKey: 'au.homeLoginTitle',
    subtitleKey: 'au.homeLoginSubtitle',
    badgeKey: 'au.homeLoginBadge',
    buttonKey: 'au.homeLoginButton',
    href: LOGIN_PATH,
    reqKeys: ['au.homeLoginReq1', 'au.homeLoginReq2', 'au.homeLoginReq3'],
    steps: [
      { titleKey: 'au.homeLoginStep1Title', descKey: 'au.homeLoginStep1Desc' },
      { titleKey: 'au.homeLoginStep2Title', descKey: 'au.homeLoginStep2Desc' },
      { titleKey: 'au.homeLoginStep3Title', descKey: 'au.homeLoginStep3Desc' },
      { titleKey: 'au.homeLoginStep4Title', descKey: 'au.homeLoginStep4Desc' },
    ],
    tipKey: 'au.homeLoginTip',
  },
  {
    id: 'acquisition',
    accentBar: 'from-teal-500 via-cyan-500 to-sky-500',
    iconWrap: 'bg-teal-500/10 text-teal-700 ring-1 ring-teal-500/20 dark:text-teal-300',
    badgeClass: 'border-teal-500/25 bg-teal-500/10 text-teal-700 dark:text-teal-300',
    stepNumClass: 'bg-teal-600 text-white dark:bg-teal-500',
    buttonClass: 'bg-teal-600 text-white hover:bg-teal-700',
    titleKey: 'au.homeAcqTitle',
    subtitleKey: 'au.homeAcqSubtitle',
    badgeKey: 'au.homeAcqBadge',
    buttonKey: 'au.homeAcqButton',
    href: '/authentification/account-acquisition-request',
    telegramTab: 'acquisition',
    reqKeys: ['au.homeAcqReq1', 'au.homeAcqReq2', 'au.homeAcqReq3', 'au.homeAcqReq4'],
    steps: [
      { titleKey: 'au.homeAcqStep1Title', descKey: 'au.homeAcqStep1Desc' },
      { titleKey: 'au.homeAcqStep2Title', descKey: 'au.homeAcqStep2Desc' },
      { titleKey: 'au.homeAcqStep3Title', descKey: 'au.homeAcqStep3Desc' },
      { titleKey: 'au.homeAcqStep4Title', descKey: 'au.homeAcqStep4Desc' },
    ],
    tipKey: 'au.homeAcqTip',
  },
  {
    id: 'forgot',
    accentBar: 'from-sky-500 via-blue-500 to-indigo-500',
    iconWrap: 'bg-sky-500/10 text-sky-700 ring-1 ring-sky-500/20 dark:text-sky-300',
    badgeClass: 'border-sky-500/25 bg-sky-500/10 text-sky-700 dark:text-sky-300',
    stepNumClass: 'bg-sky-600 text-white dark:bg-sky-500',
    buttonClass: 'bg-sky-600 text-white hover:bg-sky-700',
    titleKey: 'au.homeForgotTitle',
    subtitleKey: 'au.homeForgotSubtitle',
    badgeKey: 'au.homeForgotBadge',
    buttonKey: 'au.homeForgotButton',
    href: '/authentification/forgot-password',
    telegramTab: 'recovery',
    reqKeys: ['au.homeForgotReq1', 'au.homeForgotReq2'],
    steps: [
      { titleKey: 'au.homeForgotStep1Title', descKey: 'au.homeForgotStep1Desc' },
      { titleKey: 'au.homeForgotStep2Title', descKey: 'au.homeForgotStep2Desc' },
      { titleKey: 'au.homeForgotStep3Title', descKey: 'au.homeForgotStep3Desc' },
      { titleKey: 'au.homeForgotStep4Title', descKey: 'au.homeForgotStep4Desc' },
    ],
    tipKey: 'au.homeForgotTip',
  },
  {
    id: 'reset',
    accentBar: 'from-amber-500 via-orange-500 to-rose-500',
    iconWrap: 'bg-amber-500/10 text-amber-700 ring-1 ring-amber-500/20 dark:text-amber-300',
    badgeClass: 'border-amber-500/25 bg-amber-500/10 text-amber-700 dark:text-amber-300',
    stepNumClass: 'bg-amber-600 text-white dark:bg-amber-500',
    buttonClass: 'bg-amber-600 text-white hover:bg-amber-700',
    titleKey: 'au.homeResetTitle',
    subtitleKey: 'au.homeResetSubtitle',
    badgeKey: 'au.homeResetBadge',
    buttonKey: 'au.homeResetButton',
    href: '/authentification/password-reset',
    reqKeys: ['au.homeResetReq1', 'au.homeResetReq2', 'au.homeResetReq3'],
    steps: [
      { titleKey: 'au.homeResetStep1Title', descKey: 'au.homeResetStep1Desc' },
      { titleKey: 'au.homeResetStep2Title', descKey: 'au.homeResetStep2Desc' },
      { titleKey: 'au.homeResetStep3Title', descKey: 'au.homeResetStep3Desc' },
      { titleKey: 'au.homeResetStep4Title', descKey: 'au.homeResetStep4Desc' },
    ],
    tipKey: 'au.homeResetTip',
  },
];

function GuideIcon(props: { id: Exclude<GuideFilter, 'all'> }) {
  return (
    <Show
      when={props.id === 'login'}
      fallback={
        <Show
          when={props.id === 'acquisition'}
          fallback={
            <Show when={props.id === 'forgot'} fallback={<Lock class="size-5" />}>
              <KeyRound class="size-5" />
            </Show>
          }
        >
          <UserPlus class="size-5" />
        </Show>
      }
    >
      <LogIn class="size-5" />
    </Show>
  );
}

function getInitials(name?: string | null): string {
  if (!name) return 'U';
  const parts = name.trim().split(/\s+/).filter(Boolean);
  if (parts.length === 0) return 'U';
  if (parts.length === 1) return parts[0].slice(0, 2).toUpperCase();
  return `${parts[0][0]}${parts[parts.length - 1][0]}`.toUpperCase();
}

export default function LandingPage(props: LandingPageProps) {
  const logo = getInstitutionLogo();
  const [logoFailed, setLogoFailed] = createSignal(false);
  const [activeGuide, setActiveGuide] = createSignal<GuideFilter>('all');

  const filterTabs = (): { id: GuideFilter; label: string }[] => [
    { id: 'all', label: t('au.homeFilterAll') },
    { id: 'login', label: t('au.homeFilterLogin') },
    { id: 'acquisition', label: t('au.homeFilterAcq') },
    { id: 'forgot', label: t('au.homeFilterForgot') },
    { id: 'reset', label: t('au.homeFilterReset') },
  ];

  const visibleGuides = () => {
    const current = activeGuide();
    if (current === 'all') return GUIDE_SPECS;
    return GUIDE_SPECS.filter((guide) => guide.id === current);
  };

  return (
    <div class="relative min-h-screen overflow-x-clip bg-neutral-50 text-foreground dark:bg-[#0A0F1D]">
      {/* Ambient background glow + subtle dot grid */}
      <div class="pointer-events-none fixed inset-0 z-0 overflow-hidden">
        <div class="absolute -left-32 -top-32 h-[34rem] w-[34rem] rounded-full bg-emerald-500/20 opacity-45 blur-[130px] dark:opacity-55" />
        <div class="absolute -right-32 top-16 h-[32rem] w-[32rem] rounded-full bg-sky-500/20 opacity-40 blur-[130px] dark:opacity-50" />
        <div class="absolute bottom-[-12rem] left-1/3 h-[28rem] w-[28rem] rounded-full bg-teal-500/15 opacity-35 blur-[120px] dark:opacity-45" />
        <div class="absolute inset-0 bg-[radial-gradient(rgba(15,23,42,0.06)_1px,transparent_1px)] [background-size:24px_24px] dark:bg-[radial-gradient(rgba(148,163,184,0.08)_1px,transparent_1px)]" />
      </div>

      {/* Sticky frosted-glass navigation bar */}
      <header class="sticky top-0 z-30 border-b border-neutral-200/80 bg-white/80 backdrop-blur-xl dark:border-slate-800/80 dark:bg-slate-950/75">
        <div class="mx-auto flex max-w-6xl items-center justify-between gap-3 px-4 py-3 sm:px-6">
          <a href="/" class="group flex min-w-0 items-center gap-3">
            <Show
              when={logo && !logoFailed()}
              fallback={
                <span class="flex size-9 shrink-0 items-center justify-center rounded-xs bg-emerald-600/10 text-emerald-700 ring-1 ring-emerald-500/25 dark:text-emerald-400">
                  <GraduationCap class="size-5" />
                </span>
              }
            >
              <img
                src={logo!}
                alt={t('au.logoInstitusi')}
                onError={() => setLogoFailed(true)}
                class="size-9 shrink-0 object-contain drop-shadow-xs transition-transform duration-200 group-hover:scale-105"
              />
            </Show>
            <div class="min-w-0">
              <div class="truncate text-sm font-bold tracking-tight text-foreground sm:text-base">{props.appName}</div>
              <div class="hidden truncate font-mono text-[11px] text-muted-foreground sm:block">
                {t('au.homeFooterSystem')}
              </div>
            </div>
          </a>

          <nav aria-label="Primary" class="hidden items-center gap-1 md:flex">
            <a
              href="#guides"
              class="rounded-xs px-3 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-neutral-100 hover:text-foreground dark:hover:bg-slate-800/80"
            >
              {t('au.homeNavGuides')}
            </a>
            <a
              href={TELEGRAM_TUTORIAL_PATH}
              class="inline-flex items-center gap-1.5 rounded-xs px-3 py-1.5 text-xs font-medium text-sky-700 transition-colors hover:bg-sky-500/10 dark:text-sky-300"
            >
              <Send class="size-3.5" />
              <span>{t('au.tgBannerLink')}</span>
            </a>
            <a
              href="/authentification/candidate-addmission-procedure"
              class="rounded-xs px-3 py-1.5 text-xs font-medium text-muted-foreground transition-colors hover:bg-neutral-100 hover:text-foreground dark:hover:bg-slate-800/80"
            >
              {t('au.homeNavPmb')}
            </a>
          </nav>

          <div class="flex shrink-0 items-center gap-2">
            <ThemeToggle />
            <LocaleToggle />
            <Show
              when={props.authenticated}
              fallback={
                <a
                  href={LOGIN_PATH}
                  class="inline-flex items-center gap-1.5 rounded-xs bg-emerald-600 px-3.5 py-2 text-xs font-semibold text-white shadow-xs transition-colors hover:bg-emerald-700"
                >
                  <LogIn class="size-3.5" />
                  <span>{t('au.tgNavLogin')}</span>
                </a>
              }
            >
              <a
                href={props.dashboardHref || '/'}
                class="inline-flex items-center gap-1.5 rounded-xs bg-emerald-600 px-3.5 py-2 text-xs font-semibold text-white shadow-xs transition-colors hover:bg-emerald-700"
              >
                <LayoutDashboard class="size-3.5" />
                <span>{t('au.homeOpenDashboard')}</span>
              </a>
            </Show>
          </div>
        </div>
      </header>

      <main class="relative z-10">
        {/* Hero section with ParticleCanvas */}
        <section class="relative overflow-hidden border-b border-neutral-200/70 dark:border-slate-800/70">
          <div class="pointer-events-none absolute inset-0 z-0 opacity-65 dark:opacity-80">
            <ParticleCanvas />
          </div>

          <div class="relative z-10 mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-16 lg:py-20">
            <div class="grid items-center gap-10 lg:grid-cols-12 lg:gap-12">
              {/* Left hero copy */}
              <div class="space-y-6 lg:col-span-7">
                <div class="inline-flex items-center gap-2 rounded-xs border border-emerald-500/30 bg-emerald-500/10 px-3 py-1.5 text-xs font-semibold tracking-wide text-emerald-700 backdrop-blur-sm dark:text-emerald-300">
                  <span class="relative flex size-2">
                    <span class="absolute inline-flex h-full w-full animate-ping rounded-full bg-emerald-400 opacity-75" />
                    <span class="relative inline-flex size-2 rounded-full bg-emerald-500" />
                  </span>
                  <span>{t('au.homeHeroBadge')}</span>
                </div>

                <h1 class="text-3xl font-extrabold leading-[1.12] tracking-tight text-foreground sm:text-4xl lg:text-[2.85rem]">
                  {t('au.homeHeroTitle')}
                </h1>

                <p class="max-w-2xl text-base leading-relaxed text-muted-foreground sm:text-lg">
                  {t('au.homeHeroSubtitle')}
                </p>

                {/* Primary Hero CTAs */}
                <div class="flex flex-wrap items-center gap-3 pt-1">
                  <Show
                    when={props.authenticated}
                    fallback={
                      <>
                        <a
                          href={LOGIN_PATH}
                          class="inline-flex items-center gap-2 rounded-xs bg-emerald-600 px-5 py-3 text-sm font-semibold text-white shadow-sm shadow-emerald-600/20 transition-all duration-200 hover:-translate-y-0.5 hover:bg-emerald-700 hover:shadow-md hover:shadow-emerald-600/25"
                        >
                          <LogIn class="size-4" />
                          <span>{t('au.homeCtaLogin')}</span>
                          <ArrowRight class="size-4" />
                        </a>
                        <a
                          href={TELEGRAM_TUTORIAL_PATH}
                          class="inline-flex items-center gap-2 rounded-xs border border-sky-500/35 bg-sky-500/10 px-4 py-3 text-sm font-semibold text-sky-800 backdrop-blur-sm transition-all duration-200 hover:-translate-y-0.5 hover:bg-sky-500/20 dark:text-sky-200"
                        >
                          <Send class="size-4" />
                          <span>{t('au.tgBannerLink')}</span>
                        </a>
                        <a
                          href="/authentification/account-acquisition-request"
                          class="inline-flex items-center gap-2 rounded-xs border border-neutral-300 bg-white/85 px-4 py-3 text-sm font-semibold text-foreground backdrop-blur-sm transition-all duration-200 hover:-translate-y-0.5 hover:border-emerald-500/40 hover:bg-white dark:border-slate-700 dark:bg-slate-900/70 dark:hover:bg-slate-900"
                        >
                          <UserPlus class="size-4 text-emerald-600 dark:text-emerald-400" />
                          <span>{t('au.homeCtaAccount')}</span>
                        </a>
                      </>
                    }
                  >
                    <a
                      href={props.dashboardHref || '/'}
                      class="inline-flex items-center gap-2 rounded-xs bg-emerald-600 px-5 py-3 text-sm font-semibold text-white shadow-sm shadow-emerald-600/20 transition-all duration-200 hover:-translate-y-0.5 hover:bg-emerald-700"
                    >
                      <LayoutDashboard class="size-4" />
                      <span>{t('au.homeOpenDashboard')}</span>
                      <ArrowRight class="size-4" />
                    </a>
                    <a
                      href={TELEGRAM_TUTORIAL_PATH}
                      class="inline-flex items-center gap-2 rounded-xs border border-sky-500/35 bg-sky-500/10 px-4 py-3 text-sm font-semibold text-sky-800 backdrop-blur-sm transition-all duration-200 hover:-translate-y-0.5 hover:bg-sky-500/20 dark:text-sky-200"
                    >
                      <Send class="size-4" />
                      <span>{t('au.tgBannerLink')}</span>
                    </a>
                  </Show>
                </div>

                {/* 3-pillar trust strip */}
                <div class="grid gap-3 pt-4 sm:grid-cols-3">
                  <div class="rounded-xs border border-neutral-200/80 bg-white/75 p-3.5 backdrop-blur-md dark:border-slate-800/80 dark:bg-slate-900/55">
                    <div class="flex items-center gap-2 text-xs font-semibold text-foreground">
                      <ShieldCheck class="size-4 shrink-0 text-emerald-600 dark:text-emerald-400" />
                      <span>{t('au.homePillarSecurityTitle')}</span>
                    </div>
                    <p class="mt-1 text-xs leading-relaxed text-muted-foreground">{t('au.homePillarSecurityDesc')}</p>
                  </div>

                  <div class="rounded-xs border border-neutral-200/80 bg-white/75 p-3.5 backdrop-blur-md dark:border-slate-800/80 dark:bg-slate-900/55">
                    <div class="flex items-center gap-2 text-xs font-semibold text-foreground">
                      <Send class="size-4 shrink-0 text-sky-600 dark:text-sky-400" />
                      <span>{t('au.homePillarTelegramTitle')}</span>
                    </div>
                    <p class="mt-1 text-xs leading-relaxed text-muted-foreground">{t('au.homePillarTelegramDesc')}</p>
                  </div>

                  <div class="rounded-xs border border-neutral-200/80 bg-white/75 p-3.5 backdrop-blur-md dark:border-slate-800/80 dark:bg-slate-900/55">
                    <div class="flex items-center gap-2 text-xs font-semibold text-foreground">
                      <Users class="size-4 shrink-0 text-teal-600 dark:text-teal-400" />
                      <span>{t('au.homePillarRolesTitle')}</span>
                    </div>
                    <p class="mt-1 text-xs leading-relaxed text-muted-foreground">{t('au.homePillarRolesDesc')}</p>
                  </div>
                </div>
              </div>

              {/* Right hero contextual card: Active Session Card vs Quick Portal Access Hub */}
              <div class="lg:col-span-5">
                <Show
                  when={props.authenticated}
                  fallback={
                    <div class="overflow-hidden rounded-xs border border-neutral-200/90 bg-white/90 shadow-[0_12px_40px_-12px_rgba(15,23,42,0.16)] backdrop-blur-2xl dark:border-emerald-500/20 dark:bg-slate-900/75 dark:shadow-[0_16px_48px_-12px_rgba(0,0,0,0.65)]">
                      <div class="h-1 w-full bg-gradient-to-r from-emerald-500 via-teal-500 to-sky-500" />
                      <div class="p-5 sm:p-6">
                        <div class="flex items-start justify-between gap-3">
                          <div>
                            <h2 class="text-base font-bold text-foreground">{t('au.homeQuickHubTitle')}</h2>
                            <p class="mt-0.5 text-xs text-muted-foreground">{t('au.homeQuickHubSubtitle')}</p>
                          </div>
                          <span class="flex size-9 shrink-0 items-center justify-center rounded-xs bg-emerald-500/10 text-emerald-700 ring-1 ring-emerald-500/20 dark:text-emerald-300">
                            <Sparkles class="size-4" />
                          </span>
                        </div>

                        <div class="mt-5 space-y-2.5">
                          <a
                            href={LOGIN_PATH}
                            class="group flex items-start gap-3 rounded-xs border border-emerald-500/25 bg-emerald-500/[0.06] p-3.5 transition-all duration-150 hover:border-emerald-500/50 hover:bg-emerald-500/10"
                          >
                            <span class="mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-xs bg-emerald-600 text-white shadow-xs">
                              <LogIn class="size-4" />
                            </span>
                            <div class="min-w-0 flex-1">
                              <div class="flex items-center justify-between gap-2">
                                <span class="text-sm font-semibold text-foreground">{t('au.homeCtaLogin')}</span>
                                <ArrowRight class="size-4 shrink-0 text-emerald-600 transition-transform duration-150 group-hover:translate-x-0.5 dark:text-emerald-400" />
                              </div>
                              <p class="mt-0.5 text-xs leading-relaxed text-muted-foreground">
                                {t('au.homeQuickHubLoginDesc')}
                              </p>
                            </div>
                          </a>

                          <a
                            href={TELEGRAM_TUTORIAL_PATH}
                            class="group flex items-start gap-3 rounded-xs border border-sky-500/25 bg-sky-500/[0.06] p-3.5 transition-all duration-150 hover:border-sky-500/50 hover:bg-sky-500/10"
                          >
                            <span class="mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-xs bg-sky-600 text-white shadow-xs">
                              <Send class="size-4" />
                            </span>
                            <div class="min-w-0 flex-1">
                              <div class="flex items-center justify-between gap-2">
                                <span class="text-sm font-semibold text-foreground">{t('au.tgHomeGuideTitle')}</span>
                                <ArrowRight class="size-4 shrink-0 text-sky-600 transition-transform duration-150 group-hover:translate-x-0.5 dark:text-sky-400" />
                              </div>
                              <p class="mt-0.5 text-xs leading-relaxed text-muted-foreground">
                                {t('au.homeQuickHubTgDesc')}
                              </p>
                            </div>
                          </a>

                          <a
                            href="/authentification/account-acquisition-request"
                            class="group flex items-start gap-3 rounded-xs border border-neutral-200/90 bg-white/80 p-3.5 transition-all duration-150 hover:border-teal-500/40 hover:bg-teal-500/[0.05] dark:border-slate-800 dark:bg-slate-950/50"
                          >
                            <span class="mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-xs bg-teal-500/15 text-teal-700 dark:text-teal-300">
                              <UserPlus class="size-4" />
                            </span>
                            <div class="min-w-0 flex-1">
                              <div class="flex items-center justify-between gap-2">
                                <span class="text-sm font-semibold text-foreground">{t('au.homeCtaAccount')}</span>
                                <ArrowRight class="size-4 shrink-0 text-muted-foreground transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-teal-600 dark:group-hover:text-teal-400" />
                              </div>
                              <p class="mt-0.5 text-xs leading-relaxed text-muted-foreground">
                                {t('au.homeQuickHubAcqDesc')}
                              </p>
                            </div>
                          </a>

                          <a
                            href="/authentification/forgot-password"
                            class="group flex items-start gap-3 rounded-xs border border-neutral-200/90 bg-white/80 p-3.5 transition-all duration-150 hover:border-amber-500/40 hover:bg-amber-500/[0.05] dark:border-slate-800 dark:bg-slate-950/50"
                          >
                            <span class="mt-0.5 flex size-9 shrink-0 items-center justify-center rounded-xs bg-amber-500/15 text-amber-700 dark:text-amber-300">
                              <KeyRound class="size-4" />
                            </span>
                            <div class="min-w-0 flex-1">
                              <div class="flex items-center justify-between gap-2">
                                <span class="text-sm font-semibold text-foreground">{t('au.lupaKataSandi')}</span>
                                <ArrowRight class="size-4 shrink-0 text-muted-foreground transition-transform duration-150 group-hover:translate-x-0.5 group-hover:text-amber-600 dark:group-hover:text-amber-400" />
                              </div>
                              <p class="mt-0.5 text-xs leading-relaxed text-muted-foreground">
                                {t('au.homeQuickHubForgotDesc')}
                              </p>
                            </div>
                          </a>
                        </div>
                      </div>
                    </div>
                  }
                >
                  {/* Authenticated user workspace card */}
                  <div class="overflow-hidden rounded-xs border border-emerald-500/30 bg-white/95 shadow-[0_12px_40px_-12px_rgba(16,185,129,0.25)] backdrop-blur-2xl dark:bg-slate-900/80 dark:shadow-[0_16px_48px_-12px_rgba(0,0,0,0.7)]">
                    <div class="h-1.5 w-full bg-gradient-to-r from-emerald-500 via-teal-500 to-sky-500" />
                    <div class="p-6">
                      <div class="inline-flex items-center gap-2 rounded-xs border border-emerald-500/25 bg-emerald-500/10 px-2.5 py-1 text-[11px] font-semibold text-emerald-700 dark:text-emerald-300">
                        <span class="size-1.5 rounded-full bg-emerald-500" />
                        <span>{t('au.homeSignedInStatus')}</span>
                      </div>

                      <div class="mt-5 flex items-center gap-4">
                        <div class="flex size-14 shrink-0 items-center justify-center rounded-xs bg-gradient-to-br from-emerald-600 to-teal-600 text-lg font-bold text-white shadow-sm">
                          {getInitials(props.userName)}
                        </div>
                        <div class="min-w-0">
                          <p class="text-xs font-medium text-muted-foreground">{t('au.homeSignedInWelcome')}</p>
                          <h2 class="truncate text-lg font-bold text-foreground">{props.userName || props.appName}</h2>
                          <Show when={props.userEmail}>
                            <p class="truncate text-xs text-muted-foreground">{props.userEmail}</p>
                          </Show>
                        </div>
                      </div>

                      <Show when={props.activeRole}>
                        <div class="mt-4 flex items-center justify-between rounded-xs border border-neutral-200 bg-neutral-50/80 px-3.5 py-2.5 text-xs dark:border-slate-800 dark:bg-slate-950/60">
                          <span class="text-muted-foreground">{t('au.homeActiveRole')}</span>
                          <span class="font-mono font-semibold uppercase tracking-wide text-emerald-700 dark:text-emerald-300">
                            {props.activeRole}
                          </span>
                        </div>
                      </Show>

                      <div class="mt-6 space-y-2.5">
                        <a
                          href={props.dashboardHref || '/'}
                          class="flex w-full items-center justify-center gap-2 rounded-xs bg-emerald-600 px-4 py-3 text-sm font-semibold text-white shadow-sm transition-colors hover:bg-emerald-700"
                        >
                          <LayoutDashboard class="size-4" />
                          <span>{t('au.homeOpenDashboard')}</span>
                          <ArrowRight class="size-4" />
                        </a>

                        <form action={props.signOutAction} method="post">
                          <button
                            type="submit"
                            class="flex w-full cursor-pointer items-center justify-center gap-2 rounded-xs border border-neutral-300 bg-white px-4 py-2.5 text-sm font-semibold text-foreground transition-colors hover:border-red-500/40 hover:bg-red-50 hover:text-red-700 dark:border-slate-700 dark:bg-slate-950/50 dark:hover:border-red-500/40 dark:hover:bg-red-950/40 dark:hover:text-red-300"
                          >
                            <LogOut class="size-4" />
                            <span>{t('au.homeSignOut')}</span>
                          </button>
                        </form>
                      </div>
                    </div>
                  </div>
                </Show>
              </div>
            </div>
          </div>
        </section>

        {/* Telegram Bot Self-Service Spotlight */}
        <section class="mx-auto max-w-6xl px-4 pt-10 sm:px-6 sm:pt-12">
          <div class="relative overflow-hidden rounded-xs border border-sky-500/30 bg-gradient-to-br from-sky-500/10 via-white/95 to-emerald-500/10 p-6 shadow-sm backdrop-blur-xl sm:p-8 dark:from-sky-950/65 dark:via-slate-900/85 dark:to-emerald-950/45">
            <div class="grid items-center gap-6 lg:grid-cols-12">
              <div class="space-y-3 lg:col-span-8">
                <div class="inline-flex items-center gap-2 rounded-xs border border-sky-500/30 bg-sky-500/10 px-2.5 py-1 text-xs font-semibold text-sky-700 dark:text-sky-300">
                  <Send class="size-3.5" />
                  <span>{t('au.homeTgSpotlightBadge')}</span>
                  <span class="font-mono">{TELEGRAM_BOT_HANDLE}</span>
                </div>

                <h2 class="text-xl font-bold tracking-tight text-foreground sm:text-2xl">
                  {t('au.homeTgSpotlightTitle')}
                </h2>

                <p class="max-w-2xl text-sm leading-relaxed text-muted-foreground">
                  {t('au.homeTgSpotlightDesc')}
                </p>

                <div class="flex flex-wrap items-center gap-2 pt-1">
                  <a
                    href={`${TELEGRAM_TUTORIAL_PATH}?tab=acquisition`}
                    class="inline-flex items-center gap-1.5 rounded-xs border border-sky-500/25 bg-white/85 px-2.5 py-1 font-mono text-xs font-semibold text-sky-800 transition-colors hover:border-sky-500 hover:bg-sky-50 dark:bg-slate-950/70 dark:text-sky-300 dark:hover:bg-sky-950/60"
                  >
                    <span>/akuisisi</span>
                    <ArrowRight class="size-3" />
                  </a>
                  <a
                    href={`${TELEGRAM_TUTORIAL_PATH}?tab=recovery`}
                    class="inline-flex items-center gap-1.5 rounded-xs border border-emerald-500/25 bg-white/85 px-2.5 py-1 font-mono text-xs font-semibold text-emerald-800 transition-colors hover:border-emerald-500 hover:bg-emerald-50 dark:bg-slate-950/70 dark:text-emerald-300 dark:hover:bg-emerald-950/60"
                  >
                    <span>/reset</span>
                    <ArrowRight class="size-3" />
                  </a>
                </div>
              </div>

              <div class="flex flex-col gap-2.5 sm:flex-row lg:col-span-4 lg:flex-col">
                <a
                  href={TELEGRAM_BOT_URL}
                  target="_blank"
                  rel="noopener noreferrer"
                  class="inline-flex items-center justify-center gap-2 rounded-xs bg-sky-600 px-4 py-3 text-sm font-semibold text-white shadow-xs transition-colors hover:bg-sky-700"
                >
                  <Send class="size-4" />
                  <span>{t('au.tgOpenBotCta')}</span>
                  <ExternalLink class="size-3.5 opacity-80" />
                </a>
                <a
                  href={TELEGRAM_TUTORIAL_PATH}
                  class="inline-flex items-center justify-center gap-2 rounded-xs border border-sky-500/35 bg-white/90 px-4 py-2.5 text-sm font-semibold text-sky-800 transition-colors hover:bg-sky-50 dark:bg-slate-950/60 dark:text-sky-200 dark:hover:bg-slate-900"
                >
                  <BookOpen class="size-4" />
                  <span>{t('au.homeTgSpotlightRead')}</span>
                </a>
              </div>
            </div>
          </div>
        </section>

        {/* Interactive Step-by-Step Authentication Guides */}
        <section id="guides" class="mx-auto max-w-6xl px-4 py-12 sm:px-6 sm:py-16">
          <div class="flex flex-col gap-5 md:flex-row md:items-end md:justify-between">
            <div class="max-w-2xl space-y-2">
              <h2 class="text-2xl font-bold tracking-tight text-foreground sm:text-3xl">{t('au.homeGuidesHeading')}</h2>
              <p class="text-sm leading-relaxed text-muted-foreground sm:text-base">{t('au.homeGuidesSubheading')}</p>
            </div>
          </div>

          {/* Filter pills */}
          <div class="mt-6 flex flex-wrap items-center gap-2" role="group" aria-label={t('au.homeGuidesHeading')}>
            <For each={filterTabs()}>
              {(tab) => (
                <button
                  type="button"
                  aria-pressed={activeGuide() === tab.id ? 'true' : 'false'}
                  onClick={() => setActiveGuide(tab.id)}
                  class={[
                    'cursor-pointer rounded-xs border px-3.5 py-2 text-xs font-semibold transition-all duration-150',
                    activeGuide() === tab.id
                      ? 'border-emerald-600 bg-emerald-600 text-white shadow-xs dark:border-emerald-500 dark:bg-emerald-600'
                      : 'border-neutral-200 bg-white/85 text-muted-foreground hover:border-emerald-500/40 hover:text-foreground dark:border-slate-800 dark:bg-slate-900/70',
                  ]}
                >
                  {tab.label}
                </button>
              )}
            </For>
          </div>

          {/* Guide cards */}
          <div class="mt-6 space-y-6">
            <For each={visibleGuides()}>
              {(guide) => (
                <article
                  id={`guide-${guide.id}`}
                  class="overflow-hidden rounded-xs border border-neutral-200/90 bg-white/90 shadow-xs backdrop-blur-xl transition-all duration-200 hover:border-neutral-300 hover:shadow-md dark:border-slate-800 dark:bg-slate-900/65 dark:hover:border-slate-700"
                >
                  <div class={['h-1 w-full bg-gradient-to-r', guide.accentBar]} />
                  <div class="p-6 sm:p-7">
                    {/* Card Header */}
                    <div class="flex flex-col gap-4 border-b border-neutral-200/80 pb-5 lg:flex-row lg:items-start lg:justify-between dark:border-slate-800">
                      <div class="flex items-start gap-3.5">
                        <span
                          class={[
                            'mt-0.5 flex size-10 shrink-0 items-center justify-center rounded-xs',
                            guide.iconWrap,
                          ]}
                        >
                          <GuideIcon id={guide.id} />
                        </span>
                        <div class="space-y-1">
                          <div class="flex flex-wrap items-center gap-2">
                            <h3 class="text-lg font-bold tracking-tight text-foreground">{t(guide.titleKey)}</h3>
                            <span
                              class={[
                                'rounded-xs border px-2 py-0.5 text-[11px] font-semibold',
                                guide.badgeClass,
                              ]}
                            >
                              {t(guide.badgeKey)}
                            </span>
                          </div>
                          <p class="text-sm leading-relaxed text-muted-foreground">{t(guide.subtitleKey)}</p>
                        </div>
                      </div>

                      <div class="flex shrink-0 flex-wrap items-center gap-2">
                        <a
                          href={guide.href}
                          class={[
                            'inline-flex items-center gap-1.5 rounded-xs px-4 py-2.5 text-xs font-semibold shadow-xs transition-colors',
                            guide.buttonClass,
                          ]}
                        >
                          <span>{t(guide.buttonKey)}</span>
                          <ArrowRight class="size-3.5" />
                        </a>
                        <Show when={guide.telegramTab}>
                          {(tab) => (
                            <a
                              href={`${TELEGRAM_TUTORIAL_PATH}?tab=${tab()}`}
                              class="inline-flex items-center gap-1.5 rounded-xs border border-sky-500/30 bg-sky-500/10 px-3 py-2.5 text-xs font-semibold text-sky-800 transition-colors hover:bg-sky-500/20 dark:text-sky-200"
                            >
                              <Send class="size-3.5" />
                              <span>{t('au.tgBannerLink')}</span>
                            </a>
                          )}
                        </Show>
                      </div>
                    </div>

                    {/* Requirements strip */}
                    <div class="mt-4 flex flex-wrap items-center gap-2">
                      <span class="text-xs font-semibold text-foreground">{t('au.homeRequirements')}</span>
                      <For each={guide.reqKeys}>
                        {(reqKey) => (
                          <span class="inline-flex items-center gap-1.5 rounded-xs border border-neutral-200 bg-neutral-50 px-2.5 py-1 text-xs text-muted-foreground dark:border-slate-800 dark:bg-slate-950/60">
                            <CheckCircle2 class="size-3.5 shrink-0 text-emerald-600 dark:text-emerald-400" />
                            <span>{t(reqKey)}</span>
                          </span>
                        )}
                      </For>
                    </div>

                    {/* 4-Step Grid */}
                    <ol class="mt-5 grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
                      <For each={guide.steps}>
                        {(step, index) => (
                          <li class="flex flex-col rounded-xs border border-neutral-200/80 bg-neutral-50/70 p-4 dark:border-slate-800/80 dark:bg-slate-950/45">
                            <div class="flex items-center gap-2.5">
                              <span
                                class={[
                                  'flex size-6 shrink-0 items-center justify-center rounded-xs font-mono text-xs font-bold',
                                  guide.stepNumClass,
                                ]}
                              >
                                {index() + 1}
                              </span>
                              <h4 class="text-xs font-bold leading-snug text-foreground">{t(step.titleKey)}</h4>
                            </div>
                            <p class="mt-2.5 text-xs leading-relaxed text-muted-foreground">{t(step.descKey)}</p>
                          </li>
                        )}
                      </For>
                    </ol>

                    {/* Tip Strip */}
                    <div class="mt-4 flex items-start gap-2.5 rounded-xs border border-neutral-200/80 bg-neutral-100/70 px-3.5 py-2.5 text-xs leading-relaxed text-muted-foreground dark:border-slate-800 dark:bg-slate-950/60">
                      <Lightbulb class="mt-0.5 size-4 shrink-0 text-amber-600 dark:text-amber-400" />
                      <span>{t(guide.tipKey)}</span>
                    </div>
                  </div>
                </article>
              )}
            </For>
          </div>
        </section>

        {/* PMB (New Student Admissions) Banner */}
        <section class="mx-auto max-w-6xl px-4 pb-14 sm:px-6 sm:pb-18">
          <div class="relative overflow-hidden rounded-xs border border-emerald-500/30 bg-gradient-to-br from-emerald-600 via-teal-700 to-slate-900 p-7 text-white shadow-lg sm:p-10">
            <div class="pointer-events-none absolute -right-16 -top-16 size-64 rounded-full bg-white/10 blur-3xl" />
            <div class="pointer-events-none absolute -bottom-20 left-1/3 size-56 rounded-full bg-sky-400/20 blur-3xl" />

            <div class="relative z-10 grid items-center gap-6 lg:grid-cols-12">
              <div class="space-y-3 lg:col-span-7">
                <div class="inline-flex items-center gap-2 rounded-xs border border-white/25 bg-white/10 px-3 py-1 text-xs font-semibold backdrop-blur-sm">
                  <GraduationCap class="size-3.5" />
                  <span>{t('au.homeBannerBadge')}</span>
                </div>
                <h2 class="text-2xl font-bold tracking-tight sm:text-3xl">{t('au.homeBannerTitle')}</h2>
                <p class="max-w-xl text-sm leading-relaxed text-emerald-50/90 sm:text-base">{t('au.homeBannerDesc')}</p>
              </div>

              <div class="flex flex-col gap-3 sm:flex-row lg:col-span-5 lg:justify-end">
                <a
                  href="/authentification/candidate-addmission-procedure"
                  class="inline-flex items-center justify-center gap-2 rounded-xs border border-white/30 bg-white/10 px-4 py-3 text-sm font-semibold text-white backdrop-blur-sm transition-colors hover:bg-white/20"
                >
                  <BookOpen class="size-4" />
                  <span>{t('au.homeBannerRead')}</span>
                </a>
                <a
                  href="/authentification/candidate-addmission-form"
                  class="inline-flex items-center justify-center gap-2 rounded-xs bg-white px-5 py-3 text-sm font-semibold text-emerald-900 shadow-sm transition-colors hover:bg-emerald-50"
                >
                  <span>{t('au.homeBannerForm')}</span>
                  <ArrowRight class="size-4" />
                </a>
              </div>
            </div>
          </div>
        </section>
      </main>

      {/* Footer */}
      <footer class="relative z-10 border-t border-neutral-200/80 bg-white/75 backdrop-blur-md dark:border-slate-800/80 dark:bg-slate-950/75">
        <div class="mx-auto max-w-6xl px-4 py-10 sm:px-6">
          <div class="grid gap-8 md:grid-cols-12">
            <div class="space-y-3 md:col-span-7">
              <div class="flex items-center gap-2.5">
                <Show
                  when={logo && !logoFailed()}
                  fallback={<GraduationCap class="size-5 text-emerald-600 dark:text-emerald-400" />}
                >
                  <img
                    src={logo!}
                    alt={t('au.logoInstitusi')}
                    onError={() => setLogoFailed(true)}
                    class="size-6 object-contain"
                  />
                </Show>
                <span class="text-sm font-bold text-foreground">{props.appName}</span>
                <span class="text-xs text-muted-foreground">• {t('au.homeFooterSystem')}</span>
              </div>
              <p class="max-w-xl text-xs leading-relaxed text-muted-foreground">{t('au.homeFooterHelp')}</p>
            </div>

            <div class="space-y-2.5 md:col-span-5">
              <h3 class="text-xs font-semibold uppercase tracking-wider text-foreground">
                {t('au.homeFooterLinksTitle')}
              </h3>
              <div class="grid grid-cols-2 gap-x-4 gap-y-2 text-xs text-muted-foreground">
                <a href={LOGIN_PATH} class="transition-colors hover:text-foreground hover:underline">
                  {t('au.homeCtaLogin')}
                </a>
                <a href={TELEGRAM_TUTORIAL_PATH} class="transition-colors hover:text-sky-600 hover:underline dark:hover:text-sky-300">
                  {t('au.tgBannerLink')}
                </a>
                <a
                  href="/authentification/account-acquisition-request"
                  class="transition-colors hover:text-foreground hover:underline"
                >
                  {t('au.homeCtaAccount')}
                </a>
                <a
                  href="/authentification/forgot-password"
                  class="transition-colors hover:text-foreground hover:underline"
                >
                  {t('au.lupaKataSandi')}
                </a>
                <a
                  href="/authentification/password-reset"
                  class="transition-colors hover:text-foreground hover:underline"
                >
                  {t('au.resetKataSandi')}
                </a>
                <a
                  href="/authentification/candidate-addmission-procedure"
                  class="transition-colors hover:text-foreground hover:underline"
                >
                  {t('au.homeCtaAdmission')}
                </a>
              </div>
            </div>
          </div>
        </div>
      </footer>
    </div>
  );
}
