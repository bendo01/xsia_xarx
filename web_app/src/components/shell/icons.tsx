import { BookOpen, ClipboardList, GraduationCap, House, Library, Lock, LockOpen, Presentation, Printer, QrCode, Tags, User, Users } from '@lucide/solid';
import { Match, Switch } from 'solid-js';

import type { IconName } from '../../lib/menu';

export function Icon(props: { name: IconName; class?: string }) {
  const cls = () => props.class ?? 'size-4 shrink-0';
  return (
    <Switch>
      <Match when={props.name === 'user'}><User class={cls()} /></Match>
      <Match when={props.name === 'users'}><Users class={cls()} /></Match>
      <Match when={props.name === 'book'}><BookOpen class={cls()} /></Match>
      <Match when={props.name === 'graduation'}><GraduationCap class={cls()} /></Match>
      <Match when={props.name === 'lock'}><Lock class={cls()} /></Match>
      <Match when={props.name === 'unlock'}><LockOpen class={cls()} /></Match>
      <Match when={props.name === 'printer'}><Printer class={cls()} /></Match>
      <Match when={props.name === 'home'}><House class={cls()} /></Match>
      <Match when={props.name === 'chalkboard'}><Presentation class={cls()} /></Match>
      <Match when={props.name === 'library'}><Library class={cls()} /></Match>
      <Match when={props.name === 'clipboard'}><ClipboardList class={cls()} /></Match>
      <Match when={props.name === 'tags'}><Tags class={cls()} /></Match>
      <Match when={props.name === 'qrcode'}><QrCode class={cls()} /></Match>
    </Switch>
  );
}
