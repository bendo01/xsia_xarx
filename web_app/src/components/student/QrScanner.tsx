import { createSignal, onSettled, Show } from 'solid-js';

import { t } from '../../i18n';

/**
 * Scans QR codes from the device camera with jsQR (browser only; library loaded on demand).
 * Calls `onDetect` with the decoded text, at most once per `cooldownMs` for the same value.
 */
export default function QrScanner(props: {
  onDetect: (text: string) => void;
  cooldownMs?: number;
}) {
  let video: HTMLVideoElement | undefined;
  let canvas: HTMLCanvasElement | undefined;
  const [error, setError] = createSignal('');

  onSettled(() => {
    let stream: MediaStream | undefined;
    let raf = 0;
    let stopped = false;
    let lastText = '';
    let lastAt = 0;

    const tick = (jsQR: typeof import('jsqr').default) => {
      if (stopped || !video || !canvas) return;
      if (video.readyState === video.HAVE_ENOUGH_DATA && video.videoWidth > 0) {
        canvas.width = video.videoWidth;
        canvas.height = video.videoHeight;
        const ctx = canvas.getContext('2d', { willReadFrequently: true });
        if (ctx) {
          ctx.drawImage(video, 0, 0, canvas.width, canvas.height);
          const img = ctx.getImageData(0, 0, canvas.width, canvas.height);
          const code = jsQR(img.data, img.width, img.height, { inversionAttempts: 'dontInvert' });
          const now = Date.now();
          if (code?.data && (code.data !== lastText || now - lastAt > (props.cooldownMs ?? 4000))) {
            lastText = code.data;
            lastAt = now;
            props.onDetect(code.data);
          }
        }
      }
      raf = requestAnimationFrame(() => tick(jsQR));
    };

    const start = async () => {
      if (typeof navigator === 'undefined' || !navigator.mediaDevices?.getUserMedia) {
        setError(t('st.attCameraUnavailable'));
        return;
      }
      try {
        const jsQR = (await import('jsqr')).default;
        stream = await navigator.mediaDevices.getUserMedia({
          video: { facingMode: { ideal: 'environment' } },
          audio: false,
        });
        if (stopped || !video) {
          stream.getTracks().forEach((tr) => tr.stop());
          return;
        }
        video.srcObject = stream;
        await video.play();
        raf = requestAnimationFrame(() => tick(jsQR));
      } catch (e: unknown) {
        const err = e as { name?: string; message?: string } | null;
        setError(
          err?.name === 'NotAllowedError'
            ? t('st.attCameraDenied')
            : err?.message || t('st.attCameraFailed'),
        );
      }
    };

    void start();

    return () => {
      stopped = true;
      cancelAnimationFrame(raf);
      stream?.getTracks().forEach((tr) => tr.stop());
    };
  });

  return (
    <div class="relative mx-auto aspect-square w-full max-w-sm overflow-hidden rounded-xs bg-black">
      <video ref={video} class="size-full object-cover" playsinline muted />
      <canvas ref={canvas} class="hidden" />
      <Show when={error()}>
        {(msg) => (
          <div role="alert" class="absolute inset-0 flex items-center justify-center bg-black/80 p-4 text-center text-sm text-white">
            {msg()}
          </div>
        )}
      </Show>
    </div>
  );
}
