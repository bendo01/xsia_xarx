import { Title } from '@solidjs/meta';
import { createSignal, For, onSettled, Show } from 'solid-js';
import { toast } from 'solid-sonner';
import { env } from 'virtual:solid-env/client';

import PageHeader from '../../../../../../components/student/PageHeader';
import QrScanner from '../../../../../../components/student/QrScanner';
import { t } from '../../../../../../i18n';
import { scanQr } from '../../../../../../lib/attendance';
import type { MeetingType } from '../../../../../../lib/attendance-types';
import { crudErrorText } from '../../../../../../lib/crud-errors';
import { openStudentAttendanceFeed } from '../../../../../../lib/realtime-client';

interface AttendanceNotice {
  key: string;
  meetingId: string;
  sequence: number;
  meetingType: MeetingType;
  statusName: string;
  method: 'qr' | 'manual' | null;
  at: Date;
}

const card = 'rounded-xs border border-card-line bg-card shadow-2xs';

const meetingName = (sequence: number, meetingType: MeetingType) => {
  const kind =
    meetingType === 'midterm'
      ? ` (${t('st.attScanMidtermShort')})`
      : meetingType === 'final'
        ? ` (${t('st.attScanFinalShort')})`
        : '';
  return `${t('st.attScanMeeting')} ${sequence}${kind}`;
};

const inferMeetingType = (sequence: number): MeetingType =>
  sequence === 8 ? 'midterm' : sequence === 16 ? 'final' : 'regular';

/** Student QR-Code attendance check-in with live attendance notifications. */
export default function StudentAttendanceScan() {
  const [scanning, setScanning] = createSignal(false);
  const [busy, setBusy] = createSignal(false);
  const [live, setLive] = createSignal(false);
  const [notices, setNotices] = createSignal<AttendanceNotice[]>([]);

  const pushNotice = (n: Omit<AttendanceNotice, 'key' | 'at'>) => {
    const now = new Date();
    setNotices((list) => {
      // Avoid duplicate entry when both HTTP scan response and realtime SSE arrive together.
      const dup = list.find(
        (item) =>
          item.meetingId === n.meetingId &&
          item.method === n.method &&
          item.statusName === n.statusName &&
          Math.abs(now.getTime() - item.at.getTime()) < 5000,
      );
      if (dup) return list;
      const key = typeof crypto !== 'undefined' && 'randomUUID' in crypto ? crypto.randomUUID() : `${now.getTime()}-${list.length}`;
      return [{ ...n, key, at: now }, ...list].slice(0, 20);
    });
  };

  onSettled(() => {
    const feed = openStudentAttendanceFeed({
      onStatus: setLive,
      onEvent: (ev) => {
        if (ev.kind !== 'attendance') return;
        pushNotice({
          meetingId: ev.meetingId,
          sequence: ev.sequence,
          meetingType: ev.meetingType,
          statusName: ev.attendTypeName,
          method: ev.method,
        });
        // A QR scan already toasts from the HTTP response; avoid showing it twice.
        if (ev.method !== 'qr') {
          toast.info(
            t('st.attScanRecordedToast', {
              meeting: meetingName(ev.sequence, ev.meetingType),
              status: ev.attendTypeName,
            }),
          );
        }
      },
    });
    return () => feed.close();
  });

  const onDetect = async (text: string) => {
    if (busy()) return;
    setBusy(true);
    try {
      const res = await scanQr(text.trim());
      setScanning(false);
      pushNotice({
        meetingId: res.meeting_id,
        sequence: res.sequence,
        meetingType: inferMeetingType(res.sequence),
        statusName: res.attend_type.name,
        method: 'qr',
      });
      toast.success(
        t('st.attScanSuccess', {
          seq: res.sequence,
          status: res.attend_type.name,
        }),
      );
    } catch (e) {
      toast.error(crudErrorText(e, 'st.attScanFailed'));
    } finally {
      setBusy(false);
    }
  };

  return (
    <div class="mx-auto max-w-2xl space-y-6">
      <Title>{`${t('st.attScanTitle')} - ${env.VITE_APP_NAME}`}</Title>
      <PageHeader
        title={t('st.attScanTitle')}
        description={t('st.attScanDescription')}
        actions={
          <span class="inline-flex items-center gap-1.5 text-xs text-muted-foreground-1" aria-live="polite">
            <span class={['size-2 rounded-full', live() ? 'bg-success' : 'bg-muted-foreground-1']} />
            {live() ? t('st.realtimeLive') : t('st.realtimeOffline')}
          </span>
        }
      />

      <section class={`${card} space-y-4 p-5`}>
        <Show
          when={scanning()}
          fallback={
            <button
              type="button"
              onClick={() => setScanning(true)}
              class="w-full rounded-xs bg-primary px-4 py-3 text-sm font-semibold text-primary-foreground hover:opacity-90"
            >
              {t('st.attScanStart')}
            </button>
          }
        >
          <QrScanner onDetect={(code) => void onDetect(code)} />
          <p class="text-center text-xs text-muted-foreground-1">
            {busy() ? t('st.attScanProcessing') : t('st.attScanHint')}
          </p>
          <button
            type="button"
            onClick={() => setScanning(false)}
            class="w-full rounded-xs border border-layer-line bg-layer px-4 py-2 text-xs font-semibold hover:bg-layer-hover"
          >
            {t('st.attScanStop')}
          </button>
        </Show>
      </section>

      <section class={`${card} space-y-3 p-5`}>
        <h2 class="text-sm font-semibold text-foreground">{t('st.attScanNoticesTitle')}</h2>
        <ul class="space-y-2">
          <For
            each={notices()}
            fallback={<li class="text-xs text-muted-foreground-1">{t('st.attScanNoticesEmpty')}</li>}
          >
            {(n) => (
              <li class="flex items-center justify-between border-b border-card-line pb-2 text-sm last:border-b-0 last:pb-0">
                <span>{meetingName(n.sequence, n.meetingType)}</span>
                <span class="flex items-center gap-2">
                  <span class="font-semibold text-foreground">{n.statusName}</span>
                  <span class="text-xs text-muted-foreground-1">
                    {n.method === 'qr' ? t('st.attScanMethodQr') : t('st.attScanMethodLecturer')} · {n.at.toLocaleTimeString()}
                  </span>
                </span>
              </li>
            )}
          </For>
        </ul>
      </section>
    </div>
  );
}
