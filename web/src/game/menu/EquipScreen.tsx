import { useState } from 'react'

import type { BagEntry } from '../../protocol/generated/BagEntry.ts'
import type { EquipmentId } from '../../protocol/generated/EquipmentId.ts'
import type { HeroView } from '../../protocol/generated/HeroView.ts'
import type { PieceView } from '../../protocol/generated/PieceView.ts'
import type { Slot } from '../../protocol/generated/Slot.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { MenuList } from '../../ui/MenuList.tsx'
import { Window } from '../../ui/Window.tsx'
import { HeroSwitch } from './HeroSwitch.tsx'
import { GearEffects } from './GearEffects.tsx'
import { PieceInfo } from './PieceInfo.tsx'
import { PIECE_STATS, SIZES, SLOTS } from './slots.ts'
import { statValue } from './stat-text.ts'

/** What taking it off means: no piece, so nothing to compare. */
const NOTHING = ''

interface Props {
  party: HeroView[]
  hero: number
  bag: BagEntry[]
  pieces: Partial<Record<EquipmentId, PieceView>>
  onSwitch: (hero: number) => void
  onEquip: (hero: number, slot: Slot, id: EquipmentId | null) => void
  onBack: () => void
}

/**
 * A hero's gear: the eight slots on the left, the piece in the one under
 * the cursor described on the right; choosing one lists what the
 * hero may wear there (the base level each needs shown, too high ones
 * greyed), with how each number would change. Q/E go round the party.
 */
export function EquipScreen({ party, hero, bag, pieces, onSwitch, onEquip, onBack }: Props) {
  const { t } = useTranslation()
  const [slot, setSlot] = useState<Slot | null>(null)
  const [aimed, setAimed] = useState<string>(NOTHING)
  const [pointed, setPointed] = useState<string>(SLOTS[0] ?? NOTHING)
  const member = party[hero]
  if (member === undefined) return null
  const worn = slot === null ? undefined : member.gear[slot]
  // A dagger goes in the left hand beside another in the right.
  const right = member.gear.right_hand
  const offHandDagger = (id: string) =>
    pieces[id]?.weapon === 'dagger' && right !== undefined && pieces[right]?.weapon === 'dagger'
  const stat = (id: string | undefined, name: string) =>
    id === undefined || id === NOTHING ? 0 : (pieces[id]?.stats[name] ?? 0)
  // What the slot under the cursor holds, described before it is chosen.
  const pointedSlot = SLOTS.find((name) => name === pointed)
  const pointedId = pointedSlot === undefined ? undefined : member.gear[pointedSlot]
  const pointedPiece = pointedId === undefined ? undefined : pieces[pointedId]
  const choices =
    slot === null
      ? []
      : bag.filter(
          (entry) =>
            entry.wearers.includes(member.hero) &&
            (entry.slot === slot || (slot === 'left_hand' && offHandDagger(entry.id))),
        )

  return (
    <div className="menu-screen menu-screen--equip" data-testid="equip-screen">
      <Window className="menu-screen__head">
        <HeroSwitch
          party={party}
          index={hero}
          onSwitch={(next) => {
            setSlot(null)
            onSwitch(next)
          }}
        />
      </Window>
      <Window className="menu-screen__side">
        <MenuList
          key={`slots-${member.hero}-${slot ?? ''}`}
          keyboard={slot === null}
          onCancel={onBack}
          initialKey={slot ?? undefined}
          onCursor={setPointed}
          entries={SLOTS.map((name) => {
            const id = member.gear[name]
            return {
              key: name,
              label: (
                <span className="equip-slot">
                  <small>{t(`ui-party-${name}`)}</small>
                  {id === undefined ? t('ui-party-none') : t(`equipment-${id}`)}
                </span>
              ),
              // A guest's gear is its own: shown, not changed.
              disabled: member.guest,
              onSelect: () => {
                setAimed(NOTHING)
                setSlot(name)
              },
            }
          })}
          testId="equip-slots"
        />
      </Window>
      <Window className="menu-screen__main">
        {slot === null ? (
          <>
            <p className="menu-screen__hint">
              {t(member.guest ? 'ui-menu-guest-gear' : 'ui-menu-equip-hint')}
            </p>
            {pointedPiece !== undefined && (
              <div className="item-about" data-testid="equip-worn">
                <h3>{t(`equipment-${pointedId}`)}</h3>
                <PieceInfo piece={pointedPiece} />
              </div>
            )}
          </>
        ) : (
          <>
            <MenuList
              key={`choices-${member.hero}-${slot}`}
              keyboard
              onCancel={() => setSlot(null)}
              onCursor={setAimed}
              entries={[
                {
                  key: NOTHING,
                  label: t('ui-menu-take-off'),
                  disabled: worn === undefined,
                  onSelect: () => {
                    onEquip(hero, slot, null)
                    setSlot(null)
                  },
                },
                ...choices.map((entry) => ({
                  key: entry.id,
                  label: t(`equipment-${entry.id}`),
                  detail: `${t('ui-menu-level', { level: entry.level })} ×${entry.count}`,
                  disabled: entry.level > member.level,
                  onSelect: () => {
                    onEquip(hero, slot, entry.id)
                    setSlot(null)
                  },
                })),
              ]}
              testId="equip-choices"
            />
            <dl className="equip-compare" data-testid="equip-compare">
              {PIECE_STATS.filter(
                // The four main numbers always; the rest when either piece has them.
                (name, index) => index < 4 || stat(worn, name) > 0 || stat(aimed, name) > 0,
              ).map((name) => {
                const now = stat(worn, name)
                const then = stat(aimed, name)
                const change = then - now
                return (
                  <div key={name}>
                    <dt>{t(`ui-wiki-stat-${name}`)}</dt>
                    <dd>
                      {statValue(name, now)} →{' '}
                      <b className={change > 0 ? 'up' : change < 0 ? 'down' : ''}>
                        {statValue(name, then)}
                      </b>
                    </dd>
                  </div>
                )
              })}
            </dl>
            {slot === 'right_hand' && (
              <p className="menu-screen__hint">{t('ui-menu-size-damage')}</p>
            )}
            {slot === 'right_hand' && (
              <dl className="equip-compare equip-compare--sizes" data-testid="equip-sizes">
                {SIZES.map((size, index) => {
                  // Bare hands hit every size alike.
                  const vs = (id: string | undefined) =>
                    id === undefined || id === NOTHING ? 100 : (pieces[id]?.vsSize?.[index] ?? 100)
                  const now = vs(worn)
                  const then = vs(aimed)
                  return (
                    <div key={size}>
                      <dt>{t(`ui-size-${size}`)}</dt>
                      <dd>
                        {now}% →{' '}
                        <b className={then > now ? 'up' : then < now ? 'down' : ''}>{then}%</b>
                      </dd>
                    </div>
                  )
                })}
              </dl>
            )}
            {aimed !== NOTHING && pieces[aimed] !== undefined && (
              <GearEffects piece={pieces[aimed]} />
            )}
          </>
        )}
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </Window>
    </div>
  )
}
