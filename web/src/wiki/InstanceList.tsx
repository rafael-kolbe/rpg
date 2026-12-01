import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiInstance } from '../protocol/generated/WikiInstance.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { SortableTable } from './SortableTable.tsx'
import { wikiHref } from './wiki-route.ts'

/** Every place: its name and how many points it has. */
export function InstanceList({ wiki, whole }: { wiki: Wiki; whole: boolean }) {
  const { t } = useTranslation()
  return (
    <>
      <h1>{t('ui-wiki-section-instances')}</h1>
      <SortableTable<WikiInstance>
        rows={wiki.instances}
        rowKey={(i) => i.id}
        rowTestId={(i) => `wiki-instance-${i.id}`}
        empty={t('ui-wiki-none')}
        columns={[
          {
            key: 'name',
            label: t('ui-wiki-col-name'),
            sortBy: (i) => t(`instance-${i.id}`),
            render: (i) => <a href={wikiHref(whole, 'instances', i.id)}>{t(`instance-${i.id}`)}</a>,
          },
          {
            key: 'nodes',
            label: t('ui-wiki-col-nodes'),
            sortBy: (i) => i.nodes.length,
            render: (i) => i.nodes.length,
          },
        ]}
      />
    </>
  )
}
