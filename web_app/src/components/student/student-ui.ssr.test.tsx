import { renderToStream, renderToString } from '@solidjs/web';
import { Loading, createMemo } from 'solid-js';
import { describe, expect, it } from 'vitest';

import LockStatus from './LockStatus';
import PrintLink from './PrintLink';
import QrScanner from './QrScanner';
import StatusBadge from './StatusBadge';

// The padlock paths differ: a closed lock's shackle ends at "v4", the open one's at "9.9-1".
const CLOSED = 'M7 11V7a5 5 0 0 1 10 0v4';
const OPEN = 'M7 11V7a5 5 0 0 1 9.9-1';

function AsyncLock() {
  const state = createMemo(() => Promise.resolve({ is_lock: true }));
  return (
    <Loading fallback={<span>loading</span>}>
      <LockStatus locked={!!state().is_lock} />
    </Loading>
  );
}

describe('LockStatus', () => {
  it('shows a closed padlock and the word for a locked item', () => {
    const html = renderToString(() => <LockStatus locked />);
    expect(html).toContain(CLOSED);
    expect(html).not.toContain(OPEN);
    expect(html).toContain('Terkunci');
    expect(html).toContain('aria-hidden="true"'); // decorative: the word carries the meaning
  });
  it('shows an open padlock for an unlocked item', () => {
    const html = renderToString(() => <LockStatus locked={false} />);
    expect(html).toContain(OPEN);
    expect(html).not.toContain(CLOSED);
    expect(html).toContain('Tidak Terkunci');
  });
  it('suspends cleanly when locked is read from a pending async memo', async () => {
    const html = await renderToStream(() => <AsyncLock />);
    expect(html).toContain(CLOSED);
    expect(html).toContain('Terkunci');
  });
});

describe('PrintLink', () => {
  it('is a new-tab link with a printer icon and its label', () => {
    const html = renderToString(() => <PrintLink href="/api/student/print/krs/x?name=KRS" label="KRS" title="Cetak KRS" />);
    expect(html).toContain('href="/api/student/print/krs/x?name=KRS"');
    expect(html).toContain('target="_blank"');
    expect(html).toContain('rel="noopener"');
    expect(html).toContain('title="Cetak KRS"');
    expect(html).toContain('<svg');
    expect(html).toContain('M6 9V3'); // the printer's paper tray
    expect(html).toContain('KRS</a>');
  });
  it('has a bordered button style for page headers', () => {
    const html = renderToString(() => <PrintLink variant="button" href="/x" label="Cetak KHS" />);
    expect(html).toContain('border-layer-line');
    expect(html).toContain('Cetak KHS');
  });
});

describe('StatusBadge', () => {
  it('colours the status by its meaning', () => {
    expect(renderToString(() => <StatusBadge name="Aktif" />)).toContain('emerald');
    expect(renderToString(() => <StatusBadge name="Lulus" />)).toContain('sky');
    expect(renderToString(() => <StatusBadge name="Cuti" />)).toContain('amber');
    expect(renderToString(() => <StatusBadge name="Putus Studi" />)).toContain('red');
  });
  it('shows a dash in grey when there is no status', () => {
    expect(renderToString(() => <StatusBadge name={null} />)).toContain('>-<');
    expect(renderToString(() => <StatusBadge name={null} />)).toContain('slate');
  });
});

describe('QrScanner', () => {
  it('renders camera placeholder markup cleanly during SSR', () => {
    const html = renderToString(() => <QrScanner onDetect={() => {}} />);
    expect(html).toContain('<video');
    expect(html).toContain('<canvas');
  });
});
