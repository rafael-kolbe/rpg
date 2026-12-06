import { useState } from 'react'

import type { BoardEntry } from '../protocol/generated/BoardEntry.ts'
import type { QuestId } from '../protocol/generated/QuestId.ts'
import { Portrait } from '../avatars/Portrait.tsx'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { Gauge } from '../ui/Gauge.tsx'
import { MenuList } from '../ui/MenuList.tsx'
import { useMenuKeys } from '../ui/use-menu-keys.ts'
import { Window } from '../ui/Window.tsx'
import { classNames } from '../utils/class-names.ts'
import './menu/menu.css'

interface Props {
  entries: BoardEntry[]
  onAccept: (quest: QuestId) => void
  onHandIn: () => void
  onClose: () => void
}

/** Whether a mission's proofs are all carried. */
const ready = (entry: BoardEntry) => entry.progress >= entry.count

/**
 * The Guild's board as a menu screen: the missions posted on the left (the
 * one under way marked), and the one under the cursor on the right: whom
 * it is about (portrait, level), where, the proofs carried and the pay.
 * Enter takes it (the one before pauses, its proofs kept) or, under way
 * with every proof, hands it in; Esc closes.
 */
export function BoardWindow({ entries, onAccept, onHandIn, onClose }: Props) {
  const { t } = useTranslation()
  const [aimed, setAimed] = useState<string | null>(null)
  const current = entries.find((entry) => entry.quest === aimed) ?? entries[0]
  useMenuKeys((key) => {
    // An empty board has no list to close it.
    if (key !== 'cancel' || entries.length > 0) return false
    onClose()
    return true
  })
  return (
    <div className="menu-screen menu-screen--board" data-testid="board">
      <Window className="menu-screen__head">
        <div className="board__top">
          <h2>{t('ui-board-title')}</h2>
          <p className="menu-screen__hint">{t('ui-board-keys')}</p>
          <Button onClick={onClose} testId="board-close">
            {t('ui-close')}
          </Button>
        </div>
      </Window>
      <Window className="menu-screen__side">
        {entries.length === 0 ? (
          <p className="game-window__empty">{t('ui-board-empty')}</p>
        ) : (
          <MenuList
            keyboard
            onCancel={onClose}
            onCursor={setAimed}
            entries={entries.map((entry) => ({
              key: entry.quest,
              label: t(`quest-${entry.quest}`),
              detail: (
                <span
                  className={classNames(
                    'board__state',
                    entry.active ? 'board__state--active' : 'board__state--open',
                  )}
                >
                  {entry.active ? t('ui-board-active') : t(`ui-rank-${entry.rank}`)}
                </span>
              ),
              disabled: entry.active && !ready(entry),
              onSelect: () => (entry.active ? onHandIn() : onAccept(entry.quest)),
            }))}
            testId="board-quests"
          />
        )}
      </Window>
      <Window className="menu-screen__main">
        {current !== undefined && (
          <QuestAbout
            entry={current}
            onAccept={() => onAccept(current.quest)}
            onHandIn={onHandIn}
          />
        )}
      </Window>
    </div>
  )
}

interface AboutProps {
  entry: BoardEntry
  onAccept: () => void
  onHandIn: () => void
}

/** One mission in full: whom, where, how far along, and what it pays. */
function QuestAbout({ entry, onAccept, onHandIn }: AboutProps) {
  const { t } = useTranslation()
  const { item } = entry
  return (
    <div className="board__about" data-testid="board-about">
      <div className="board__title">
        <h2>{t(`quest-${entry.quest}`)}</h2>
        <span className={classNames('rank-badge', `rank-badge--${entry.rank}`)}>
          {t(`ui-rank-${entry.rank}`)}
        </span>
      </div>
      <p className="menu-screen__hint">
        {t('ui-board-bring', { count: entry.count, item: t(`quest-item-${item}`) })}
      </p>
      {entry.targets.length > 0 && (
        <section>
          <h3>{t('ui-board-dropped-by')}</h3>
          <ul className="board__targets">
            {entry.targets.map((target) => (
              <li key={target.monster} className="board__target">
                <Portrait nameId={`monster-${target.monster}`} className="board__portrait" />
                <span className="board__target-name">{t(`monster-${target.monster}`)}</span>
                <span className="menu-screen__hint">
                  {t('ui-menu-level', { level: target.level })}
                </span>
              </li>
            ))}
          </ul>
        </section>
      )}
      {entry.places.length > 0 && (
        <section>
          <h3>{t('ui-board-where')}</h3>
          <ul className="board__places">
            {entry.places.map((place) => (
              <li key={place}>{t(`instance-${place}`)}</li>
            ))}
          </ul>
        </section>
      )}
      <section>
        <h3>{t('ui-board-progress')}</h3>
        <div className="board__progress">
          <Gauge value={entry.progress} max={entry.count} variant="xp" />
          <span>
            {entry.progress}/{entry.count}
          </span>
        </div>
      </section>
      <section>
        <h3>{t('ui-board-reward')}</h3>
        <span className="kalds">{t('ui-kalds', { amount: entry.kalds })}</span>
        {entry.equipment !== null && (
          <span className="notice__equipment">{t(`equipment-${entry.equipment}`)}</span>
        )}
      </section>
      <div className="board__act">
        {!entry.active ? (
          <Button onClick={onAccept} testId={`accept-${entry.quest}`}>
            {t('ui-board-accept')}
          </Button>
        ) : ready(entry) ? (
          <Button onClick={onHandIn} testId={`hand-in-${entry.quest}`}>
            {t('ui-board-hand-in')}
          </Button>
        ) : (
          <span className="board__state board__state--active">{t('ui-board-active')}</span>
        )}
      </div>
    </div>
  )
}
