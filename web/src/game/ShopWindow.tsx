import { Fragment, useEffect, useRef, useState } from 'react'

import type { ShopEntry } from '../protocol/generated/ShopEntry.ts'
import type { ShopGood } from '../protocol/generated/ShopGood.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { MenuList } from '../ui/MenuList.tsx'
import { useMenuKeys } from '../ui/use-menu-keys.ts'
import { Window } from '../ui/Window.tsx'
import { classNames } from '../utils/class-names.ts'
import { goodName } from './goods.ts'
import { PieceInfo } from './menu/PieceInfo.tsx'
import { useWiki } from './menu/use-wiki.ts'
import { categoriesOf, categoryName, categoryOf, groupOf } from './shop-categories.ts'
import './menu/menu.css'

interface Props {
  goods: ShopEntry[]
  /** What the party can sell here, each with what the shop pays. */
  sales: ShopEntry[]
  kalds: number
  onBuy: (good: ShopGood) => void
  onSell: (good: ShopGood) => void
  onLeave: () => void
}

type Mode = 'buy' | 'sell'

const keyOf = (entry: ShopEntry) => `${entry.good.type}-${entry.good.id}`

/**
 * A shop as a menu screen: Buy or Sell (Tab), the money and Leave on top;
 * below, three columns. The kinds of goods, grouped under Items, Weapons,
 * Armor, Shields and Other (only those with something; ←/→ go through
 * them); the goods of that kind with their price; and what the one under
 * the cursor is. Enter buys or sells one; Esc leaves.
 */
export function ShopWindow({ goods, sales, kalds, onBuy, onSell, onLeave }: Props) {
  const { t } = useTranslation()
  const wiki = useWiki()
  const [mode, setMode] = useState<Mode>('buy')
  const [chosen, setChosen] = useState<string | null>(null)
  const [aimed, setAimed] = useState<string | null>(null)
  // The server says what the party can sell here and what each fetches.
  const all = mode === 'buy' ? goods : sales
  const categories = categoriesOf(all)
  const category = chosen !== null && categories.includes(chosen) ? chosen : categories[0]
  const shown = all.filter((entry) => categoryOf(entry) === category)
  const current = shown.find((entry) => keyOf(entry) === aimed) ?? shown[0]
  // The column follows the kind chosen with ←/→.
  const here = useRef<HTMLButtonElement>(null)
  useEffect(() => {
    if (category !== undefined) here.current?.scrollIntoView({ block: 'nearest' })
  }, [category])

  const switchMode = () => {
    setMode(mode === 'buy' ? 'sell' : 'buy')
    setChosen(null)
    setAimed(null)
  }
  useMenuKeys((key) => {
    switch (key) {
      case 'next':
        switchMode()
        return true
      case 'left':
      case 'right': {
        if (category === undefined) return true
        const at = categories.indexOf(category) + (key === 'right' ? 1 : -1)
        setChosen(categories[(at + categories.length) % categories.length] ?? null)
        setAimed(null)
        return true
      }
      case 'cancel':
        // An empty list has none to leave by.
        if (shown.length > 0) return false
        onLeave()
        return true
      default:
        return false
    }
  })

  const canBuy = (entry: ShopEntry) =>
    entry.price <= kalds && !(entry.good.type === 'tool' && entry.owned > 0)

  return (
    <div className="menu-screen menu-screen--shop" data-testid="shop">
      <Window className="menu-screen__head">
        <div className="shop__top">
          <div className="shop__modes">
            <Button
              onClick={() => mode !== 'buy' && switchMode()}
              pressed={mode === 'buy'}
              testId="shop-buy"
            >
              {t('ui-shop-buy')}
            </Button>
            <Button
              onClick={() => mode !== 'sell' && switchMode()}
              pressed={mode === 'sell'}
              testId="shop-sell"
            >
              {t('ui-shop-sell')}
            </Button>
          </div>
          <p className="menu-screen__hint">{t('ui-shop-keys')}</p>
          <div className="shop__purse">
            <span className="kalds">{t('ui-kalds', { amount: kalds })}</span>
            <Button onClick={onLeave} testId="shop-leave">
              {t('ui-shop-leave')}
            </Button>
          </div>
        </div>
      </Window>
      <Window className="shop__kinds">
        {categories.map((name, index) => {
          const group = groupOf(name)
          return (
            <Fragment key={name}>
              {group !== null && group !== groupOf(categories[index - 1]) && (
                <p className="shop__group">{t(`ui-shop-group-${group}`)}</p>
              )}
              <button
                type="button"
                className={classNames('shop__kind', name === category && 'shop__kind--here')}
                ref={name === category ? here : undefined}
                onClick={() => {
                  setChosen(name)
                  setAimed(null)
                }}
                data-testid={`shop-tab-${name}`}
              >
                {t(categoryName(name))}
              </button>
            </Fragment>
          )
        })}
      </Window>
      <Window className="menu-screen__side">
        {shown.length === 0 ? (
          <p className="game-window__empty">{t('ui-shop-nothing')}</p>
        ) : (
          <MenuList
            key={`${mode}-${category ?? ''}`}
            keyboard
            onCancel={onLeave}
            onCursor={setAimed}
            initialKey={aimed ?? undefined}
            entries={shown.map((entry) => ({
              key: keyOf(entry),
              label: t(goodName(entry.good)),
              detail: t('ui-kalds', { amount: entry.price }),
              disabled: mode === 'buy' && !canBuy(entry),
              onSelect: () => (mode === 'buy' ? onBuy(entry.good) : onSell(entry.good)),
            }))}
            testId="shop-goods"
          />
        )}
      </Window>
      <Window className="menu-screen__main">
        {current !== undefined && (
          <div className="shop__about" data-testid="shop-about">
            <h3>{t(goodName(current.good))}</h3>
            <p className="menu-screen__hint">
              {t(mode === 'buy' ? 'ui-shop-costs' : 'ui-shop-pays', { price: current.price })} ·{' '}
              {t('ui-shop-owned', { owned: current.owned })}
            </p>
            <GoodAbout entry={current} wiki={wiki} />
          </div>
        )}
      </Window>
    </div>
  )
}

/** What a good is: an item's effect, a piece's numbers and who may wear it. */
function GoodAbout({ entry, wiki }: { entry: ShopEntry; wiki: ReturnType<typeof useWiki> }) {
  const { t } = useTranslation()
  const { good } = entry
  switch (good.type) {
    case 'item': {
      const action = wiki?.items[good.id]?.action
      const numbers = wiki?.actions.find((a) => a.id === action)?.numbers ?? {}
      return action === undefined ? null : <p>{t(`action-${action}.description`, numbers)}</p>
    }
    case 'equipment':
      return (
        <>
          {entry.piece !== null && <PieceInfo piece={entry.piece} />}
          <p className="menu-screen__hint">
            {entry.wearers.length === 0
              ? t('ui-shop-nobody-wears')
              : t('ui-shop-wearers', {
                  heroes: entry.wearers.map((hero) => t(`hero-${hero}`)).join(', '),
                })}
          </p>
        </>
      )
    case 'tool':
      return <p>{t(`tool-${good.id}.description`)}</p>
    case 'loot':
      return <p>{t('ui-shop-loot-about')}</p>
  }
}
