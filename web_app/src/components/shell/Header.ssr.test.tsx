import { renderToString } from '@solidjs/web';
import { describe, expect, it, vi } from 'vitest';

import Header, { hasDuplicateRoleLabel } from './Header';

describe('Header role switcher dropdown', () => {
  const user = { id: 'u1', name: 'Budi Santoso', email: 'budi@kampus.ac.id' };

  it('displays institution names to distinguish identical roles across different institutions', () => {
    const roles = [
      { id: 'r1', name: 'Rektor', institution_id: 'i1', institution_name: 'Institut Teknologi Nusantara' },
      { id: 'r2', name: 'Rektor', institution_id: 'i2', institution_name: 'Politeknik Kesehatan Harapan' },
    ];
    expect(hasDuplicateRoleLabel(roles, roles[0])).toBe(true);

    const html = renderToString(() => (
      <Header user={user} roles={roles} activeRoleId="r1" onOpenSearch={vi.fn()} />
    ));

    expect(html).toContain('Institut Teknologi Nusantara');
    expect(html).toContain('Politeknik Kesehatan Harapan');
    expect(html).toContain('· Institut Teknologi Nusantara');
  });

  it('keeps the trigger label concise when role labels are unique while still showing institution in the dropdown', () => {
    const roles = [
      { id: 'r1', name: 'Rektor', institution_id: 'i1', institution_name: 'Institut Teknologi Nusantara' },
      { id: 'r2', name: 'Dosen', institution_id: 'i2', institution_name: 'Politeknik Kesehatan Harapan' },
    ];
    expect(hasDuplicateRoleLabel(roles, roles[0])).toBe(false);

    const html = renderToString(() => (
      <Header user={user} roles={roles} activeRoleId="r1" onOpenSearch={vi.fn()} />
    ));

    expect(html).toContain('Institut Teknologi Nusantara');
    expect(html).toContain('Politeknik Kesehatan Harapan');
    expect(html).not.toContain('· Institut Teknologi Nusantara');
  });
});
