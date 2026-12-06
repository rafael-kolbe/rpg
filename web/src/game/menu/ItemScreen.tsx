import { type ReactNode, useState } from 'react'

import type { BagEntry } from '../../protocol/generated/BagEntry.ts'
import type { BoxId } from '../../protocol/generated/BoxId.ts'
import type { EquipmentId } from '../../protocol/generated/EquipmentId.ts'
import type { HeroView } from '../../protocol/generated/HeroView.ts'
import type { ItemId } from '../../protocol/generated/ItemId.ts'
import type { LootId } from '../../protocol/generated/LootId.ts'
import type { PieceView } from '../../protocol/generated/PieceView.ts'
import type { QuestItemId } from '../../protocol/generated/QuestItemId.ts'
import type { ToolId } from '../../protocol/generated/ToolId.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { MenuList } from '../../ui/MenuList.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'
import { HeroCard } from './HeroCard.tsx'
import { PieceInfo } from './PieceInfo.tsx'
import { useWiki } from './use-wiki.ts'

/** Items usable outside battle (the rest wait for a fight). */
const FIELD_ITEMS: readonly ItemId[] = [
  'light-health-potion',
  'health-potion',
  'strong-health-potion',
  'light-mana-potion',
  'mana-potion',
  'strong-mana-potion',
  'twin-tonic',
]

type Tab = 'items' | 'equipment' | 'loot' | 'key'
const TABS: readonly Tab[] = ['items', 'equipment', 'loot', 'key']

interface Props {
  party: HeroView[]
  inventory: Partial<Record<ItemId, number>>
  bag: BagEntry[]
  pieces: Partial<Record<EquipmentId, PieceView>>
  loot: Partial<Record<LootId, number>>
  tools: ToolId[]
  questItems: QuestItemId[]
  proofs: Partial<Record<QuestItemId, number>>
  boxes: Partial<Record<BoxId, number>>
  onUse: (item: ItemId, hero: number) => void
  onOpenBox: (id: BoxId) => void
  onBack: () => void
}

/**
 * What the party carries, in four tabs (←/→): items, unworn equipment, loot
 * (only worth selling), key items (sealed boxes, opened by choosing them;
 * tools, quest items and the board's proofs). The entry under the cursor
 * is described below the list. Choosing an item usable here moves the
 * cursor to the party: each hero chosen gets one, until Esc goes back to
 * the list.
 */
export function ItemScreen({
  party,
  inventory,
  bag,
  pieces,
  loot,
  tools,
  questItems,
  proofs,
  boxes,
  onUse,
  onOpenBox,
  onBack,
}: Props) {
  const { t } = useTranslation()
  const wiki = useWiki()
  const [tab, setTab] = useState<Tab>('items')
  const [using, setUsing] = useState<ItemId | null>(null)
  const [aimed, setAimed] = useState<string | null>(null)

  const entries = (() => {
    switch (tab) {
      case 'items':
        return Object.entries(inventory).map(([id, count]) => ({
          key: id,
          label: t(`item-${id}`),
          detail: `×${count ?? 0}`,
          disabled: !FIELD_ITEMS.includes(id),
          onSelect: () => setUsing(id),
        }))
      case 'equipment':
        return bag.map((entry) => ({
          key: entry.id,
          label: t(`equipment-${entry.id}`),
          detail: `×${entry.count}`,
          disabled: true,
          onSelect: () => {},
        }))
      case 'loot':
        return Object.entries(loot).map(([id, count]) => ({
          key: id,
          label: t(`loot-${id}`),
          detail: `×${count ?? 0}`,
          disabled: true,
          onSelect: () => {},
        }))
      case 'key':
        return [
          ...Object.entries(boxes).map(([id, count]) => ({
            key: `box-${id}`,
            label: t(`box-${id}`),
            detail: `×${count ?? 0}`,
            disabled: false,
            onSelect: () => onOpenBox(id),
          })),
          ...[
            ...tools.map((id) => ({ key: `tool-${id}`, label: t(`tool-${id}`) })),
            ...questItems.map((id) => ({ key: `quest-${id}`, label: t(`quest-item-${id}`) })),
            ...Object.entries(proofs).map(([id, count]) => ({
              key: `quest-${id}`,
              label: t(`quest-item-${id}`),
              detail: `×${count ?? 0}`,
            })),
          ].map((entry) => ({ ...entry, disabled: true, onSelect: () => {} })),
        ]
    }
  })()

  const about = (key: string): ReactNode => {
    switch (tab) {
      case 'items': {
        const action = wiki?.items[key]?.action
        const numbers = wiki?.actions.find((a) => a.id === action)?.numbers ?? {}
        return action === undefined ? null : t(`action-${action}.description`, numbers)
      }
      case 'equipment': {
        const piece = pieces[key]
        return piece === undefined ? null : <PieceInfo piece={piece} />
      }
      case 'loot': {
        const price = wiki?.loot.find((l) => l.id === key)?.price
        return price === undefined ? null : t('ui-menu-loot-about', { price })
      }
      case 'key':
        return key.startsWith('quest-')
          ? t(`quest-item-${key.slice('quest-'.length)}.description`)
          : t(`${key}.description`)
    }
  }
  const shown = entries.find((entry) => entry.key === aimed) ?? entries[0]

  const switchTab = (next: Tab) => {
    setAimed(null)
    setTab(next)
  }
  useMenuKeys((key) => {
    if (key !== 'left' && key !== 'right') return false
    const at = TABS.indexOf(tab) + (key === 'right' ? 1 : -1)
    switchTab(TABS[(at + TABS.length) % TABS.length] ?? 'items')
    return true
  }, using === null)
  // An empty tab has no list to leave by: Esc still goes back.
  useMenuKeys(
    (key) => {
      if (key !== 'cancel') return false
      onBack()
      return true
    },
    using === null && entries.length === 0,
  )

  return (
    <div className="menu-screen menu-screen--items" data-testid="item-screen">
      <Window className="menu-screen__head">
        <div className="menu-screen__tabs">
          {TABS.map((name) => (
            <Button
              key={name}
              onClick={() => switchTab(name)}
              pressed={tab === name}
              testId={`items-tab-${name}`}
            >
              {t(`ui-menu-items-${name}`)}
            </Button>
          ))}
        </div>
        <p className="menu-screen__hint">
          {using === null
            ? t('ui-menu-items-hint')
            : t('ui-menu-use-on', { item: t(`item-${using}`), count: inventory[using] ?? 0 })}
        </p>
      </Window>
      <Window className="menu-screen__side">
        <MenuList
          key={`party-${using ?? ''}`}
          keyboard={using !== null}
          onCancel={() => setUsing(null)}
          entries={party.map((hero, index) => ({
            key: hero.hero,
            label: <HeroCard hero={hero} />,
            disabled: using === null || (inventory[using] ?? 0) === 0,
            onSelect: () => using !== null && onUse(using, index),
          }))}
          testId="items-party"
        />
      </Window>
      <Window className="menu-screen__main">
        {entries.length === 0 ? (
          <p className="game-window__empty">{t('ui-menu-items-none')}</p>
        ) : (
          <MenuList
            key={tab}
            keyboard={using === null}
            onCancel={onBack}
            onCursor={setAimed}
            entries={entries}
            testId={`items-${tab}`}
          />
        )}
        {shown !== undefined && (
          <div className="item-about" data-testid="item-about">
            {about(shown.key)}
          </div>
        )}
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </Window>
    </div>
  )
}
