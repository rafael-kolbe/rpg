import { useEffect, useRef, useState } from 'react'

import type { HeroView } from '../../protocol/generated/HeroView.ts'
import type { SkillId } from '../../protocol/generated/SkillId.ts'
import type { WikiClass } from '../../protocol/generated/WikiClass.ts'
import type { WikiSkill } from '../../protocol/generated/WikiSkill.ts'
import { useTranslation } from '../../i18n/use-translation.ts'
import { Button } from '../../ui/Button.tsx'
import { useMenuKeys } from '../../ui/use-menu-keys.ts'
import { Window } from '../../ui/Window.tsx'
import { classNames } from '../../utils/class-names.ts'
import { HeroSwitch } from './HeroSwitch.tsx'
import { moveInTree, type Cell } from './skill-cursor.ts'
import { SkillIcon } from './SkillIcon.tsx'
import { SkillInfo } from './SkillInfo.tsx'
import { useWiki } from './use-wiki.ts'

interface Props {
  party: HeroView[]
  hero: number
  onSwitch: (hero: number) => void
  onRaise: (hero: number, skill: SkillId, pick: number) => void
  onBack: () => void
}

/** A level staged but not applied yet. */
interface Staged {
  skill: SkillId
  pick: number
}

/**
 * A hero's Mastery Tree as a grid of skill icons, each with its name above
 * and its level below. The skill under the cursor (arrows or the mouse)
 * shows what it does and its levels; choosing an option of the next level
 * stages it, Apply sends every staged level, Undo drops them. "Show
 * prerequisites" (L) lights the skills it needs, with the level each asks;
 * the cursor still walks the tree (to read or raise those skills) until L
 * again. A guest's skills are shown as they are, fixed for its stay.
 */
export function SkillsScreen({ party, hero: index, onSwitch, onRaise, onBack }: Props) {
  const { t } = useTranslation()
  const wiki = useWiki()
  const hero = party[index]
  const tree = wiki?.classes.find((c) => c.id === hero?.classId) ?? null

  return (
    <div className="menu-screen menu-screen--skills" data-testid="mastery">
      <Window className="menu-screen__head">
        <HeroSwitch party={party} index={index} onSwitch={onSwitch} />
      </Window>
      <Window className="menu-screen__wide">
        {hero?.guest === true ? (
          <GuestSkills hero={hero} onBack={onBack} />
        ) : hero !== undefined && tree !== null ? (
          <Tree
            key={hero.hero}
            tree={tree}
            hero={hero}
            onApply={(staged) => staged.forEach((s) => onRaise(index, s.skill, s.pick))}
            onBack={onBack}
          />
        ) : (
          <p>{t('ui-wiki-loading')}</p>
        )}
      </Window>
    </div>
  )
}

/**
 * A guest's skills, fixed for this stay: its Mastery's at their levels, and
 * those its scene brought at level 1.
 */
function GuestSkills({ hero, onBack }: { hero: HeroView; onBack: () => void }) {
  const { t } = useTranslation()
  const learned = Object.keys(hero.skills)
  const brought = hero.actions.filter((action) => !learned.includes(action))
  useMenuKeys((key) => {
    if (key !== 'cancel') return false
    onBack()
    return true
  })
  return (
    <>
      <p className="menu-screen__hint">{t('ui-menu-guest-skills')}</p>
      <ul className="guest-skills" data-testid="guest-skills">
        {learned.map((skill) => (
          <li key={skill}>
            {t(`skill-${skill}`)}{' '}
            <small>{t('ui-mastery-level', { level: hero.skills[skill]?.length ?? 0 })}</small>
          </li>
        ))}
        {brought.map((action) => (
          <li key={action}>
            {t(`action-${action}`)} <small>{t('ui-mastery-level', { level: 1 })}</small>
          </li>
        ))}
      </ul>
      <Button onClick={onBack} testId="menu-back">
        {t('ui-menu-back')}
      </Button>
    </>
  )
}

/** The tree grid, the skill's details beside it, points and buttons below. */
function Tree({
  tree,
  hero,
  onApply,
  onBack,
}: {
  tree: WikiClass
  hero: HeroView
  onApply: (staged: Staged[]) => void
  onBack: () => void
}) {
  const { t } = useTranslation()
  const [staged, setStaged] = useState<Staged[]>([])
  const [cursor, setCursor] = useState(tree.skills[0]?.id ?? '')
  const [hovered, setHovered] = useState<string | null>(null)
  const [choosing, setChoosing] = useState<number | null>(null)
  // The skill whose prerequisites are lit, while they are.
  const [needsOf, setNeedsOf] = useState<string | null>(null)
  const grid = useRef<HTMLDivElement>(null)
  // The grid scrolls to keep the skill under the cursor in view.
  useEffect(() => {
    grid.current
      ?.querySelector(`[data-testid="skill-cell-${cursor}"]`)
      ?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }, [cursor])

  // Paths stacked: each starts below the rows of the one before.
  const cells: Cell[] = []
  const rowsOf: Record<string, number> = {}
  let offset = 0
  for (const path of tree.paths) {
    const skills = tree.skills.filter((s) => s.path === path)
    const top = Math.min(...skills.map((s) => s.at[1]))
    const bottom = Math.max(...skills.map((s) => s.at[1]))
    rowsOf[path] = offset
    for (const skill of skills) {
      cells.push({ id: skill.id, column: skill.at[0], row: offset + skill.at[1] - top })
    }
    offset += bottom - top + 1
  }
  const byId = new Map(tree.skills.map((s) => [s.id, s]))
  const picksOf = (id: string) => [
    ...(hero.skills[id] ?? []),
    ...staged.filter((s) => s.skill === id).map((s) => s.pick),
  ]
  const levelOf = (id: string) => picksOf(id).length
  const spent = staged.reduce((sum, s) => {
    const skill = byId.get(s.skill)
    const before = staged.slice(0, staged.indexOf(s)).filter((o) => o.skill === s.skill).length
    return sum + (skill?.costs[(hero.skills[s.skill]?.length ?? 0) + before] ?? 0)
  }, 0)
  const points = hero.masteryPoints - spent
  const canStage = (skill: WikiSkill) => {
    const level = levelOf(skill.id)
    return (
      level < skill.levels.length &&
      (skill.costs[level] ?? 0) <= points &&
      skill.requires.every((r) => levelOf(r.skill) >= r.level)
    )
  }
  const shown = byId.get(hovered ?? cursor) ?? byId.get(cursor)
  const needs = needsOf === null ? [] : (byId.get(needsOf)?.requires ?? [])
  const neededLevel = new Map(needs.map((r) => [r.skill as string, r.level]))
  const stage = (skill: WikiSkill, pick: number) => {
    if (!canStage(skill)) return
    setStaged([...staged, { skill: skill.id, pick }])
    setChoosing(null)
  }
  const apply = () => {
    if (staged.length === 0) return
    onApply(staged)
    setStaged([])
  }

  const toggleNeeds = (id: string) =>
    setNeedsOf(needsOf === null && (byId.get(id)?.requires.length ?? 0) > 0 ? id : null)

  useMenuKeys((key) => {
    const current = byId.get(cursor)
    if (choosing !== null && current !== undefined) {
      const options = current.levels[levelOf(current.id)]?.length ?? 0
      switch (key) {
        case 'left':
        case 'right':
          setChoosing((choosing + (key === 'right' ? 1 : options - 1)) % Math.max(1, options))
          return true
        case 'confirm':
          stage(current, choosing)
          return true
        case 'cancel':
          setChoosing(null)
          return true
        default:
          return false
      }
    }
    switch (key) {
      case 'up':
      case 'down':
      case 'left':
      case 'right':
        setHovered(null)
        setCursor(moveInTree(cells, cursor, key))
        return true
      case 'confirm':
        if (current !== undefined && canStage(current)) setChoosing(0)
        return true
      case 'look':
        toggleNeeds(cursor)
        return true
      case 'next':
        apply()
        return true
      case 'withdraw':
        setStaged([])
        return true
      case 'cancel':
        // Only L leaves the prerequisites view.
        if (needsOf === null) onBack()
        return true
      default:
        return false
    }
  })

  return (
    <div className="skill-tree" data-testid="skill-tree">
      <div ref={grid} className="skill-tree__grid" onMouseLeave={() => setHovered(null)}>
        {tree.paths.map((path) => (
          <p
            key={path}
            className="skill-tree__path"
            style={{ gridRow: (rowsOf[path] ?? 0) * 2 + 1 }}
          >
            {t(`ui-wiki-path-${path}`)}
          </p>
        ))}
        {cells.map((cell) => {
          const skill = byId.get(cell.id)
          if (skill === undefined) return null
          const known = hero.skills[skill.id]?.length ?? 0
          const level = levelOf(skill.id)
          const needed = neededLevel.get(skill.id)
          return (
            <button
              key={skill.id}
              type="button"
              className={classNames(
                'skill-cell',
                skill.id === cursor && 'skill-cell--cursor',
                level === 0 && 'skill-cell--unlearned',
                needsOf !== null &&
                  needed === undefined &&
                  skill.id !== needsOf &&
                  skill.id !== cursor &&
                  'skill-cell--dim',
                skill.id === needsOf && 'skill-cell--source',
                needed !== undefined && 'skill-cell--needed',
              )}
              style={{ gridColumn: cell.column + 1, gridRow: cell.row * 2 + 2 }}
              onMouseEnter={() => setHovered(skill.id)}
              onClick={() => {
                setCursor(skill.id)
                setChoosing(null)
              }}
              data-testid={`skill-cell-${skill.id}`}
            >
              <span className="skill-cell__name">{t(`skill-${skill.id}`)}</span>
              <SkillIcon skill={skill} learned={level > 0} />
              <span className="skill-cell__level">
                {needed !== undefined
                  ? t('ui-wiki-skill-level', { level: needed })
                  : level > known
                    ? `${known} → ${level}`
                    : `${level}/${skill.levels.length}`}
              </span>
            </button>
          )
        })}
      </div>
      <div className="skill-tree__info">
        {needsOf !== null && <p className="menu-screen__hint">{t('ui-skills-needs-hint')}</p>}
        {shown !== undefined && (
          <SkillInfo
            skill={shown}
            hero={hero}
            picks={picksOf(shown.id)}
            open={canStage(shown)}
            cursor={shown.id === cursor ? choosing : null}
            onStage={(pick) => {
              setCursor(shown.id)
              stage(shown, pick)
            }}
            needsShown={needsOf === shown.id}
            onShowNeeds={() => {
              setHovered(null)
              toggleNeeds(shown.id)
            }}
          />
        )}
      </div>
      <footer className="skill-tree__foot">
        <span data-testid="skill-points">
          {t('ui-skills-points', { level: hero.masteryLevel, points })}
        </span>
        <span className="menu-screen__hint">{t('ui-skills-keys')}</span>
        <Button onClick={() => setStaged([])} disabled={staged.length === 0} testId="skills-undo">
          {t('ui-skills-undo')}
        </Button>
        <Button onClick={apply} disabled={staged.length === 0} testId="skills-apply">
          {t('ui-skills-apply')}
        </Button>
        <Button onClick={onBack} testId="menu-back">
          {t('ui-menu-back')}
        </Button>
      </footer>
    </div>
  )
}
