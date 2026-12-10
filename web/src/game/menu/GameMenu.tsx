import { useState } from 'react'

import type { GameView } from '../../protocol/generated/GameView.ts'
import type { GameCommand } from '../../protocol/generated/GameCommand.ts'
import type { TimeMode } from '../../protocol/generated/TimeMode.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { classNames } from '../../utils/class-names.ts'
import { MenuList } from '../../ui/MenuList.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'
import { WorldMapWindow } from '../WorldMapWindow.tsx'
import { ConfigScreen } from './ConfigScreen.tsx'
import { CreditsScreen } from './CreditsScreen.tsx'
import { EquipScreen } from './EquipScreen.tsx'
import { HeroCard } from './HeroCard.tsx'
import { ItemScreen } from './ItemScreen.tsx'
import { SkillsScreen } from './SkillsScreen.tsx'
import { StatusScreen } from './StatusScreen.tsx'
import './menu.css'

/** Heroes the party window shows at once; more scroll inside it. */
const MENU_HEROES = 6

/** The screens that are about one hero: the hero is picked first. */
type HeroScreen = 'skills' | 'equip' | 'status'

type View =
  | { kind: 'commands' }
  | { kind: 'pick'; screen: HeroScreen }
  | { kind: HeroScreen; hero: number }
  | { kind: 'items' }
  | { kind: 'world' }
  | { kind: 'config' }
  | { kind: 'credits' }

interface Props {
  game: GameView
  timeMode: TimeMode
  onTimeMode: (mode: TimeMode) => void
  act: (command: GameCommand) => void
  onClose: () => void
}

/**
 * The game menu: the party on the left (it scrolls past six heroes), the
 * commands on the right, money and place below. A hero screen (Skills,
 * Equip, Status) asks for the hero first, then switches heroes in place (a
 * guest's is read-only: it keeps its own skills and gear);
 * Items opens at once (the party shares one bag; a guest's own bag stays
 * hidden), the item chosen first, then whom to use it on.
 */
export function GameMenu({ game, timeMode, onTimeMode, act, onClose }: Props) {
  const { t } = useTranslation()
  const [view, setView] = useState<View>({ kind: 'commands' })
  const back = () => setView({ kind: 'commands' })
  useMenuKeys((key) => {
    if (key !== 'cancel') return false
    back()
    return true
  }, view.kind === 'pick')
  // M opens the menu from the map and closes it from its commands.
  useMenuKeys((key) => {
    if (key !== 'memory') return false
    onClose()
    return true
  }, view.kind === 'commands')

  switch (view.kind) {
    case 'items':
      return (
        <ItemScreen
          party={game.party}
          inventory={game.inventory}
          bag={game.bag}
          pieces={game.pieces}
          loot={game.loot}
          tools={game.tools}
          questItems={game.questItems}
          proofs={game.proofs}
          boxes={game.boxes}
          onUse={(item, hero) => act({ type: 'use_item', item, hero })}
          onOpenBox={(id) => {
            act({ type: 'open_box', id })
            onClose()
          }}
          onBack={back}
        />
      )
    case 'skills':
    case 'equip':
    case 'status': {
      const props = {
        party: game.party,
        hero: view.hero,
        onSwitch: (hero: number) => setView({ kind: view.kind, hero }),
        onBack: back,
      }
      if (view.kind === 'skills') {
        return (
          <SkillsScreen
            {...props}
            onRaise={(hero, skill, pick) => act({ type: 'raise_skill', hero, skill, pick })}
          />
        )
      }
      if (view.kind === 'equip') {
        return (
          <EquipScreen
            {...props}
            bag={game.bag}
            pieces={game.pieces}
            onEquip={(hero, slot, id) => act({ type: 'equip', hero, slot, id })}
          />
        )
      }
      return <StatusScreen {...props} pieces={game.pieces} />
    }
    case 'world':
      return <WorldMapWindow squares={game.worldMap} onClose={back} />
    case 'config':
      return (
        <ConfigScreen
          timeMode={timeMode}
          onTimeMode={onTimeMode}
          onCredits={() => setView({ kind: 'credits' })}
          onBack={back}
        />
      )
    case 'credits':
      return <CreditsScreen onBack={() => setView({ kind: 'config' })} />
    case 'commands':
    case 'pick':
      break
  }

  const picking = view.kind === 'pick' ? view.screen : null
  const pickHero = (screen: HeroScreen) => {
    if (game.party.length === 1) setView({ kind: screen, hero: 0 })
    else setView({ kind: 'pick', screen })
  }
  const commands = [
    { key: 'items', onSelect: () => setView({ kind: 'items' }) },
    { key: 'skills', onSelect: () => pickHero('skills') },
    { key: 'equip', onSelect: () => pickHero('equip') },
    { key: 'status', onSelect: () => pickHero('status') },
    { key: 'world', onSelect: () => setView({ kind: 'world' }) },
    { key: 'wiki', onSelect: () => window.open('/wiki', '_blank', 'noopener') },
    { key: 'config', onSelect: () => setView({ kind: 'config' }) },
    { key: 'close', onSelect: onClose },
  ]

  return (
    <div className="game-menu" data-testid="game-menu">
      <Window className="game-menu__party">
        {picking !== null && <p className="game-menu__prompt">{t('ui-menu-pick-hero')}</p>}
        <div
          className={classNames(
            'game-menu__heroes',
            game.party.length > MENU_HEROES && 'game-menu__heroes--many',
          )}
          data-testid="menu-party"
        >
          <MenuList
            key={picking ?? 'idle'}
            keyboard={picking !== null}
            onCancel={back}
            entries={game.party.map((hero, index) => ({
              key: hero.hero,
              label: <HeroCard hero={hero} />,
              disabled: picking === null,
              onSelect: () => picking !== null && setView({ kind: picking, hero: index }),
            }))}
            testId="menu-heroes"
          />
        </div>
      </Window>
      <Window className="game-menu__commands">
        <MenuList
          testId="menu-commands"
          key={picking === null ? 'commands' : 'paused'}
          keyboard={picking === null}
          onCancel={onClose}
          initialKey={picking ?? undefined}
          entries={commands.map((command) => ({
            key: command.key,
            label: t(`ui-menu-${command.key}`),
            disabled: picking !== null,
            onSelect: command.onSelect,
          }))}
        />
      </Window>
      <Window className="game-menu__info">
        <span>{t('ui-kalds', { amount: game.kalds })}</span>
        {game.rank !== null && <span>{t(`ui-rank-${game.rank}`)}</span>}
      </Window>
      <Window className="game-menu__place">
        <span data-testid="menu-place">{t(`instance-${game.instance.id}`)}</span>
      </Window>
    </div>
  )
}
