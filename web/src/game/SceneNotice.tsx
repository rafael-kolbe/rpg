import type { ReactNode } from 'react'

import type { SceneView } from '../protocol/generated/SceneView.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { Button } from '../ui/Button.tsx'
import { useMenuKeys } from '../ui/use-menu-keys.ts'
import { Window } from '../ui/Window.tsx'

type Notice = Extract<
  SceneView,
  {
    type:
      | 'victory'
      | 'defeat'
      | 'rested'
      | 'slept'
      | 'found'
      | 'paid'
      | 'game_over'
      | 'notice'
      | 'thought'
  }
>

interface Props {
  scene: Notice
  onContinue: () => void
}

/**
 * Rewards (equipment in a color of its own), a defeat, a Game Over, a rest, a chest's loot, a
 * mission's pay, why a way is closed or a thought of Tauryen (in italics); confirm closes it.
 */
export function SceneNotice({ scene, onContinue }: Props) {
  const { t } = useTranslation()
  useMenuKeys((key) => {
    if (key !== 'confirm' && key !== 'cancel') return false
    onContinue()
    return true
  })

  let title: string
  let lines: ReactNode[] = []
  switch (scene.type) {
    case 'victory': {
      const { rewards } = scene
      title = t('ui-victory-title')
      lines = [
        t('ui-victory-xp', { xp: rewards.xp }),
        t('ui-victory-kalds', { amount: rewards.kalds }),
        ...Object.entries(rewards.items).map(([item, count]) =>
          t('ui-found-item', { name: t(`item-${item}`), count: count ?? 0 }),
        ),
        ...rewards.questItems.map((item) =>
          t('ui-found-item', { name: t(`quest-item-${item}`), count: 1 }),
        ),
        ...rewards.equipment.map((piece) => <Equipment key={piece} id={piece} />),
        ...Object.entries(rewards.loot).map(([loot, count]) =>
          t('ui-found-item', { name: t(`loot-${loot}`), count: count ?? 0 }),
        ),
        ...rewards.collected.map(([item, count]) =>
          t('ui-found-item', { name: t(`quest-item-${item}`), count }),
        ),
        ...rewards.gathered.map(([quest, count]) =>
          t('ui-gathered', { quest: t(`quest-${quest}`), count }),
        ),
        ...rewards.levelUps.flatMap((up) => [
          ...(up.level === null
            ? []
            : [t('ui-level-up', { name: t(`hero-${up.hero}`), level: up.level })]),
          ...(up.mastery === null
            ? []
            : [t('ui-mastery-up', { name: t(`hero-${up.hero}`), level: up.mastery })]),
        ]),
        ...rewards.questsDone.map((quest) => t('ui-quest-done', { name: t(`quest-${quest}`) })),
        ...rewards.boxes.map((id) => t('ui-found-item', { name: t(`box-${id}`), count: 1 })),
      ]
      break
    }
    case 'game_over':
      title = t('ui-game-over-title')
      lines = [t('ui-game-over-text')]
      break
    case 'defeat':
      title = t('ui-defeat-title')
      lines = [t('ui-defeat-text')]
      break
    case 'rested':
      title = t('ui-rested-title')
      lines = [t('ui-rested-text')]
      break
    case 'slept':
      title = t('ui-slept-title')
      lines = [t('ui-slept-text', { seconds: scene.seconds })]
      break
    case 'notice':
      title = t('ui-notice-title')
      lines = [t(scene.message)]
      break
    case 'thought':
      title = t('hero-tauryen')
      lines = [
        <em key="thought">
          {t(scene.message)}
          {scene.more && ' ▼'}
        </em>,
      ]
      break
    case 'found':
    case 'paid': {
      const { loot } = scene
      title = scene.type === 'paid' ? t('ui-paid-title') : t('ui-found-title')
      lines = [
        ...(scene.type === 'paid' ? [t('ui-quest-done', { name: t(`quest-${scene.quest}`) })] : []),
        ...Object.entries(loot.items).map(([item, count]) =>
          t('ui-found-item', { name: t(`item-${item}`), count: count ?? 0 }),
        ),
        ...loot.equipment.map((piece) => <Equipment key={piece} id={piece} />),
        ...(loot.kalds > 0 ? [t('ui-kalds', { amount: loot.kalds })] : []),
      ]
      break
    }
  }

  return (
    <Window className="game-window notice" testId={`notice-${scene.type}`}>
      <h2>{title}</h2>
      <ul className="notice__lines">
        {lines.map((line, index) => (
          <li key={index}>{line}</li>
        ))}
      </ul>
      <Button onClick={onContinue} testId="notice-continue">
        {t('ui-continue')}
      </Button>
    </Window>
  )
}

/** A piece of equipment among the rewards: its own color, apart from items. */
function Equipment({ id }: { id: string }) {
  const { t } = useTranslation()
  return (
    <span className="notice__equipment" data-testid="notice-equipment">
      {t(`equipment-${id}`)}
    </span>
  )
}
