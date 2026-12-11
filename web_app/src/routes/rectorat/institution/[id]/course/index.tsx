import type { RouteDefinition } from '@solidjs/router';
import { useParams } from '@solidjs/router';

import RecordDirectory, { loadRecords } from '../../../../../components/rectorat/RecordDirectory';
import { t } from '../../../../../i18n';

export const route = {
  preload: ({ params, location }) => {
    void loadRecords(params.id as string, 'course', location.query as Record<string, string | undefined>);
  },
} satisfies RouteDefinition;

export default function Page() {
  const params = useParams();
  return (
    <RecordDirectory
      resource="course"
      titleKey="menu.rectorat.courseList"
      rowActions={(r) => (
        <a
          href={`/rectorat/institution/${encodeURIComponent(params.id as string)}/course/${encodeURIComponent(String(r.id))}`}
          class="text-sm font-medium text-primary hover:underline"
        >
          {t('cd.detail')}
        </a>
      )}
    />
  );
}
