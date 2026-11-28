import type { WikiSkill } from '../protocol/generated/WikiSkill.ts'

/** Size of a skill's box in the tree diagram, in px. */
export const BOX = { width: 140, height: 56 }
/** Space between columns (where arrows turn) and between rows. */
export const GAP = { x: 44, y: 14 }
/** Room on the left for the path names (written upwards). */
export const LEFT = 40

/** Top-left corner of the box drawn at `[column, row]`. */
export function boxAt([column, row]: readonly [number, number]): { x: number; y: number } {
  return { x: LEFT + column * (BOX.width + GAP.x), y: row * (BOX.height + GAP.y) }
}

/**
 * One prerequisite arrow: its SVG path, and where its level label ends
 * (right-aligned just before the arrowhead, on the arrow's own last line).
 */
export interface Arrow {
  key: string
  path: string
  label: { x: number; y: number }
  level: number
}

/**
 * The arrows of a tree: from each skill needed to the skill needing it,
 * inside one path (a skill of another path is written in the box instead,
 * see {@link otherPathNeeds}, so no line crosses the whole tree). The
 * arrows into one skill end at evenly spaced points down its left side, so
 * their labels never pile up. A skill in the next column is reached by a
 * line that turns in the gap before it; one further right, by a line along
 * the gap above its row (no box in between is crossed); one in the same
 * column or further left, by a line along the left of the columns.
 */
export function arrowsOf(skills: readonly WikiSkill[]): Arrow[] {
  const byId = new Map(skills.map((skill) => [skill.id, skill]))
  const arrows: Arrow[] = []
  for (const skill of skills) {
    const to = boxAt(skill.at)
    const drawn = skill.requires.filter((r) => byId.get(r.skill)?.path === skill.path)
    const count = drawn.length
    drawn.forEach((requirement, index) => {
      const from = byId.get(requirement.skill)
      if (from === undefined) return
      const start = boxAt(from.at)
      const endY = to.y + (BOX.height * (index + 1)) / (count + 1)
      const startY = start.y + BOX.height / 2
      const key = `${requirement.skill}->${skill.id}`
      if (from.at[0] < skill.at[0]) {
        const startX = start.x + BOX.width
        const turnX = to.x - GAP.x / 2 + (index - (count - 1) / 2) * 6
        // Columns between them: run along the gap above the target's row
        // (below it, on the top row), so the line never crosses a box.
        const far = skill.at[0] - from.at[0] > 1
        const gapY = to.y > 0 ? to.y - GAP.y / 2 : to.y + BOX.height + GAP.y / 2
        const path = far
          ? `M${startX} ${startY} H${startX + GAP.x / 2} V${gapY} H${turnX} V${endY} H${to.x}`
          : `M${startX} ${startY} H${turnX} V${endY} H${to.x}`
        arrows.push({
          key,
          path,
          label: { x: to.x - 8, y: endY - 2 },
          level: requirement.level,
        })
      } else {
        const sideX = to.x - GAP.x / 3 - index * 6
        arrows.push({
          key,
          path: `M${start.x} ${startY} H${sideX} V${endY} H${to.x}`,
          label: { x: to.x - 8, y: endY - 2 },
          level: requirement.level,
        })
      }
    })
  }
  return arrows
}

/** What `skill` needs from other paths: written in its box, not drawn. */
export function otherPathNeeds(skill: WikiSkill, skills: readonly WikiSkill[]) {
  const pathOf = new Map(skills.map((s) => [s.id, s.path]))
  return skill.requires.filter((r) => pathOf.get(r.skill) !== skill.path)
}

/** Width and height of the whole diagram, in px. */
export function diagramSize(skills: readonly WikiSkill[]): { width: number; height: number } {
  const columns = Math.max(0, ...skills.map((s) => s.at[0])) + 1
  const rows = Math.max(0, ...skills.map((s) => s.at[1])) + 1
  return {
    width: LEFT + columns * (BOX.width + GAP.x),
    height: rows * (BOX.height + GAP.y),
  }
}
