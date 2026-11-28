import type { WikiClass } from '../protocol/generated/WikiClass.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { arrowsOf, BOX, boxAt, diagramSize, GAP, otherPathNeeds } from './tree-layout.ts'

/**
 * A class's Mastery Tree drawn as boxes and arrows: each arrow comes from a
 * skill needed first and says the level it must reach; a skill needed from
 * another path is written inside the box. Paths are bands with their names
 * on the left; a box links to the skill's details below.
 */
export function TreeDiagram({ tree }: { tree: WikiClass }) {
  const { t } = useTranslation()
  const { width, height } = diagramSize(tree.skills)
  const arrows = arrowsOf(tree.skills)
  const bands = tree.paths.map((path) => {
    const rows = tree.skills.filter((s) => s.path === path).map((s) => s.at[1])
    const top = boxAt([0, Math.min(...rows)]).y
    const bottom = boxAt([0, Math.max(...rows)]).y + BOX.height
    return { path, top: top - GAP.y / 2, height: bottom - top + GAP.y }
  })
  return (
    <div className="wk-scroll">
      <div className="wk-tree" style={{ width, height }} data-testid="wiki-tree">
        {bands.map((band) => (
          <div
            key={band.path}
            className="wk-tree__band"
            style={{ top: band.top, height: band.height }}
          >
            <span className="wk-tree__path">{t(`ui-wiki-path-${band.path}`)}</span>
          </div>
        ))}
        <svg className="wk-tree__arrows" width={width} height={height} aria-hidden="true">
          <defs>
            <marker
              id="wk-tree-head"
              viewBox="0 0 8 8"
              refX="7"
              refY="4"
              markerWidth="7"
              markerHeight="7"
              orient="auto"
            >
              <path d="M0 0L8 4L0 8z" />
            </marker>
          </defs>
          {arrows.map((arrow) => (
            <g key={arrow.key}>
              <path d={arrow.path} markerEnd="url(#wk-tree-head)" />
              <text x={arrow.label.x} y={arrow.label.y} textAnchor="end">
                {t('ui-wiki-skill-level', { level: arrow.level })}
              </text>
            </g>
          ))}
        </svg>
        {tree.skills.map((skill) => {
          const { x, y } = boxAt(skill.at)
          return (
            <a
              key={skill.id}
              href={`#skill-${skill.id}`}
              className={`wk-tree__skill wk-tree__skill--${skill.kind}${skill.core ? ' wk-tree__skill--core' : ''}`}
              style={{ left: x, top: y, width: BOX.width, height: BOX.height }}
              data-testid={`wiki-tree-${skill.id}`}
            >
              <span>{t(`skill-${skill.id}`)}</span>
              <small>{t(`ui-wiki-skill-kind-${skill.kind}`)} (5)</small>
              {otherPathNeeds(skill, tree.skills).length > 0 && (
                <small className="wk-tree__needs">
                  +{' '}
                  {otherPathNeeds(skill, tree.skills)
                    .map(
                      (r) =>
                        `${t(`skill-${r.skill}`)} ${t('ui-wiki-skill-level', { level: r.level })}`,
                    )
                    .join(', ')}
                </small>
              )}
            </a>
          )
        })}
      </div>
    </div>
  )
}
