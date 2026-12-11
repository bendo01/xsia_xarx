import { ChevronDown, LogOut, X } from '@lucide/solid';
import { useLocation } from '@solidjs/router';
import { For, Show, createEffect, createMemo, createSignal } from 'solid-js';
import { env } from 'virtual:solid-env/client';

import { t } from '../../i18n';
import { signOutAction } from '../../lib/auth';
import { getInstitutionLogo } from '../../lib/institution';
import {
  activeGroupKeys,
  buildNavTree,
  isMenuItemActive,
  type MenuItem,
  type NavGroupNode,
  type NavNode,
} from '../../lib/menu';
import { Icon } from './icons';
import { closeOpenOverlays } from './preline';

export const DRAWER_ID = 'app-nav-drawer';

const groupDomId = (key: string) => `nav-group-${key.replace(/[^a-zA-Z0-9_-]/g, '-')}`;

/**
 * The navigation, as an off-canvas drawer from the right edge on every screen
 * size (Preline `hs-overlay`: opened by any [data-hs-overlay="#app-nav-drawer"]
 * button, closed by the backdrop, Escape or its own close button).
 * Grouped items (such as the administrator registry) render as collapsible tree groups,
 * with the active route's ancestor groups automatically expanded.
 */
export default function NavDrawer(props: { items: MenuItem[]; roleLabel: string }) {
  const location = useLocation();
  const logo = getInstitutionLogo();

  const tree = createMemo(() => buildNavTree(props.items));
  const activeGroups = createMemo(() => activeGroupKeys(tree(), location.pathname));
  const [toggled, setToggled] = createSignal<Record<string, boolean>>({});

  // When the route changes, ensure the newly active route's ancestor groups open even if previously collapsed.
  createEffect(
    () => location.pathname,
    () => {
      const active = activeGroups();
      if (active.size === 0) return;
      setToggled((prev) => {
        let changed = false;
        const next = { ...prev };
        for (const k of active) {
          if (next[k] === false) {
            delete next[k];
            changed = true;
          }
        }
        return changed ? next : prev;
      });
    },
  );

  const isOpen = (key: string) => {
    const manual = toggled()[key];
    return manual !== undefined ? manual : activeGroups().has(key);
  };
  const toggleGroup = (key: string) =>
    setToggled((prev) => ({ ...prev, [key]: !isOpen(key) }));

  function renderItem(item: MenuItem) {
    const active = () => isMenuItemActive(item, location.pathname);
    return (
      <li>
        <a
          href={item.href}
          // A click on the page you are already on does not navigate, so close explicitly.
          onClick={closeOpenOverlays}
          aria-current={active() ? 'page' : undefined}
          class={[
            'flex items-center gap-x-3 rounded-xs px-2.5 py-2 text-sm text-sidebar-nav-foreground transition-colors duration-150 hover:bg-sidebar-nav-hover focus:bg-sidebar-nav-focus focus:outline-hidden',
            { 'bg-sidebar-nav-active font-medium': active() },
          ]}
        >
          <Icon name={item.icon} />
          <span class="truncate">{t(item.labelKey)}</span>
        </a>
      </li>
    );
  }

  function renderGroup(group: NavGroupNode) {
    const open = () => isOpen(group.key);
    const hasActive = () => activeGroups().has(group.key);
    const panelId = groupDomId(group.key);

    return (
      <li class={group.depth === 0 ? 'pt-0.5' : ''}>
        <button
          type="button"
          onClick={() => toggleGroup(group.key)}
          aria-expanded={open() ? 'true' : 'false'}
          aria-controls={panelId}
          class={[
            'flex w-full cursor-pointer items-center justify-between gap-x-2 rounded-xs px-2.5 py-2 text-start transition-colors duration-150 hover:bg-sidebar-nav-hover focus:bg-sidebar-nav-focus focus:outline-hidden',
            group.depth === 0
              ? 'text-xs font-semibold uppercase tracking-wide'
              : 'text-sm font-medium',
            hasActive() ? 'text-sidebar-nav-foreground' : 'text-muted-foreground-1 hover:text-sidebar-nav-foreground',
          ]}
        >
          <span class="flex min-w-0 items-center gap-x-2">
            <span class="truncate">{t(group.labelKey)}</span>
            <Show when={hasActive()}>
              <span
                class={[
                  'size-1.5 shrink-0 rounded-full bg-primary transition-[opacity,transform] duration-200 ease-out',
                  open() ? 'scale-50 opacity-0' : 'scale-100 opacity-100',
                ]}
                aria-hidden="true"
              />
            </Show>
          </span>
          <span class="flex shrink-0 items-center gap-x-1.5">
            <span class="text-[11px] font-normal tabular-nums text-muted-foreground-1">{group.count}</span>
            <span
              class={[
                'inline-flex text-muted-foreground-1 transition-transform duration-200 ease-out',
                { 'rotate-180': open() },
              ]}
            >
              <ChevronDown class="size-3.5" />
            </span>
          </span>
        </button>

        <div
          id={panelId}
          aria-hidden={!open() ? 'true' : undefined}
          inert={!open() ? true : undefined}
          class={[
            'grid transition-[grid-template-rows,opacity] duration-200 ease-out',
            open() ? 'grid-rows-[1fr] opacity-100' : 'grid-rows-[0fr] opacity-0',
          ]}
        >
          <div class="overflow-hidden">
            <ul
              class={[
                'mt-0.5 ml-2.5 space-y-0.5 border-s border-sidebar-divider pl-2 transition-transform duration-200 ease-out',
                open() ? 'translate-y-0' : '-translate-y-1',
              ]}
            >
              <For each={group.children}>{(child) => renderNode(child)}</For>
            </ul>
          </div>
        </div>
      </li>
    );
  }

  function renderNode(node: NavNode) {
    return node.kind === 'group' ? renderGroup(node) : renderItem(node.item);
  }

  return (
    <div
      id={DRAWER_ID}
      class="hs-overlay hs-overlay-open:translate-x-0 hidden translate-x-full fixed top-0 inset-e-0 z-80 h-full w-full max-w-xs transform border-s border-sidebar-line bg-sidebar transition-all duration-300"
      role="dialog"
      tabindex="-1"
      aria-label={t('nav.workspaceMenu')}
    >
      <div class="relative flex h-full max-h-full flex-col">
        <header class="flex items-center justify-between gap-x-2 p-4">
          <a href="/" class="flex items-center gap-x-2 text-xl font-semibold text-foreground focus:outline-hidden" aria-label={env.VITE_APP_NAME}>
            <img src={logo ?? '/favicon.ico'} alt="" class="size-8 rounded-xs object-contain" />
            <span>{env.VITE_APP_NAME}</span>
          </a>
          <button
            type="button"
            class="flex size-8 items-center justify-center rounded-xs text-muted-foreground-1 transition-colors duration-150 hover:bg-sidebar-nav-hover focus:bg-sidebar-nav-focus focus:outline-hidden"
            data-hs-overlay={`#${DRAWER_ID}`}
            aria-controls={DRAWER_ID}
            aria-label={t('nav.closeSidebar')}
          >
            <X class="size-4" />
          </button>
        </header>

        <nav class="min-h-0 flex-1 overflow-y-auto px-2 pb-4" aria-label={t('nav.workspaceMenu')}>
          <p class="px-2.5 pb-2 pt-1 text-xs font-medium uppercase text-muted-foreground-1">{props.roleLabel}</p>
          <ul class="space-y-1">
            <For each={tree()}>{(node) => renderNode(node)}</For>
          </ul>
        </nav>

        <footer class="border-t border-sidebar-line p-2">
          <form action={signOutAction} method="post" onSubmit={() => closeOpenOverlays()}>
            <button
              type="submit"
              class="flex w-full cursor-pointer items-center gap-x-3.5 rounded-xs px-2.5 py-2 text-start text-sm text-sidebar-nav-foreground transition-colors duration-150 hover:bg-sidebar-nav-hover focus:bg-sidebar-nav-focus focus:outline-hidden"
            >
              <LogOut class="size-4 shrink-0" />
              <span class="truncate">{t('nav.signOut')}</span>
            </button>
          </form>
        </footer>
      </div>
    </div>
  );
}
