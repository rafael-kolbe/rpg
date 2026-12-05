import type { ReactNode } from 'react'

import type { Wiki } from '../protocol/generated/Wiki.ts'
import type { WikiNode } from '../protocol/generated/WikiNode.ts'
import type { WikiScene } from '../protocol/generated/WikiScene.ts'
import { useTranslation } from '../i18n/use-translation.ts'
import { InstanceMiniMap } from './InstanceMiniMap.tsx'
import { wikiHref } from './wiki-route.ts'
import { monsterLabel } from './monster-name.ts'

interface Props {
  id: string
  wiki: Wiki
  whole: boolean
}

/**
 * A place: an index of its points, then each point with its description and
 * what is there: story scenes, someone to talk to and the missions posted,
 * the party's conversations, a chest's contents, the way out and the
 * monsters that may show up.
 */
export function InstancePage({ id, wiki, whole }: Props) {
  const { t } = useTranslation()
  const instance = wiki.instances.find((i) => i.id === id)
  if (instance === undefined) return <p>{t('ui-wiki-not-found')}</p>
  const nameOf = (node: WikiNode) =>
    node.label === null ? t(`ui-wiki-node-${node.kind}`) : t(node.label)
  return (
    <>
      <p className="wk-crumbs">
        <a href={wikiHref(whole, 'instances')}>{t('ui-wiki-section-instances')}</a> ›{' '}
        {t(`instance-${id}`)}
      </p>
      <h1>{t(`instance-${id}`)}</h1>
      <InstanceMiniMap instance={instance} nameOf={nameOf} />
      <ol className="wk-node-index">
        {instance.nodes.map((node) => (
          <li key={node.id}>
            <a href={`#${node.id}`}>{nameOf(node)}</a>
          </li>
        ))}
      </ol>
      {instance.nodes.map((node) => (
        <section
          key={node.id}
          id={node.id}
          className="wk-node"
          data-testid={`wiki-node-${node.id}`}
        >
          <h2>
            {nameOf(node)} <small>{t(`ui-wiki-node-${node.kind}`)}</small>
          </h2>
          <p className="wk-muted">{t(`place-${id}-${node.id}`)}</p>
          <NodeContents instance={id} node={node} wiki={wiki} whole={whole} />
        </section>
      ))}
    </>
  )
}

/**
 * What is at one point: a line per kind of thing (the way out, someone to
 * talk to, missions, a chest, monsters with their level), then the story
 * scenes and the party's conversations written out, then every thought of
 * looking around.
 */
function NodeContents({
  instance,
  node,
  wiki,
  whole,
}: {
  instance: string
  node: WikiNode
  wiki: Wiki
  whole: boolean
}) {
  const { t } = useTranslation()
  const known = (section: 'items' | 'equipment', entry: string, name: string) => {
    const listed =
      section === 'items'
        ? wiki.items[entry] !== undefined
        : wiki.equipment.some((e) => e.id === entry)
    return listed ? <a href={wikiHref(whole, section, entry)}>{name}</a> : name
  }
  const rows: [string, ReactNode][] = []
  if (node.leadsTo !== null) {
    rows.push([
      'ui-wiki-node-leads-to',
      wiki.instances.some((i) => i.id === node.leadsTo) ? (
        <a href={wikiHref(whole, 'instances', node.leadsTo)}>{t(`instance-${node.leadsTo}`)}</a>
      ) : (
        t(`instance-${node.leadsTo}`)
      ),
    ])
  }
  if (node.npc !== null) {
    rows.push([
      'ui-wiki-node-npc',
      t('ui-wiki-node-talks', { name: t(node.npc), count: node.talks }),
    ])
  }
  if (node.quests.length > 0) {
    rows.push(['ui-wiki-node-quests', node.quests.map((q) => t(`quest-${q}`)).join(' · ')])
  }
  if (node.chest !== null) {
    const { items, equipment, kalds, tools } = node.chest
    rows.push([
      'ui-wiki-node-chest',
      <span key="chest" className="wk-node__list">
        {Object.entries(items).map(([item, count]) => (
          <span key={item}>
            {known('items', item, t(`item-${item}`))} ×{count}
          </span>
        ))}
        {equipment.map((piece) => (
          <span key={piece}>{known('equipment', piece, t(`equipment-${piece}`))}</span>
        ))}
        {tools.map((tool) => (
          <span key={tool}>{t(`tool-${tool}`)}</span>
        ))}
        {kalds > 0 && <span>{t('ui-kalds', { amount: kalds })}</span>}
      </span>,
    ])
  }
  if (node.monsters.length > 0 || node.unknownMonsters > 0) {
    rows.push([
      node.boss ? 'ui-wiki-node-boss' : 'ui-wiki-node-monsters',
      <span key="monsters" className="wk-node__list">
        {node.monsters.map((monster) => {
          const met = wiki.monsters.find((m) => m.id === monster)
          return (
            <a key={monster} href={wikiHref(whole, 'monsters', monster)}>
              {t('ui-wiki-monster-level', {
                name: met === undefined ? t(`monster-${monster}`) : monsterLabel(t, met),
                level: met?.level ?? '?',
              })}
            </a>
          )
        })}
        {node.unknownMonsters > 0 && (
          <span className="wk-muted">
            {t('ui-wiki-node-unknown', { count: node.unknownMonsters })}
          </span>
        )}
      </span>,
    ])
  }
  const thoughts = node.thoughts.flatMap((set) =>
    Array.from(
      { length: set.count },
      (_, n) => `thought-${instance}-${node.id}-${set.key}-${n + 1}`,
    ),
  )
  return (
    <>
      {rows.length > 0 && (
        <dl className="wk-node__contents">
          {rows.map(([label, value]) => (
            <div key={label}>
              <dt>{t(label)}</dt>
              <dd>{value}</dd>
            </div>
          ))}
        </dl>
      )}
      <Talks title="ui-wiki-node-scenes" scenes={node.scenes} unseen={node.unseenScenes} />
      <Talks title="ui-wiki-node-banter" scenes={node.banter} unseen={node.unseenBanter} />
      {thoughts.length > 0 && (
        <div className="wk-talks" data-testid="wiki-thoughts">
          <h3>{t('ui-wiki-node-thoughts')}</h3>
          {thoughts.map((line) => (
            <Line key={line} speaker="hero-tauryen" text={line} />
          ))}
        </div>
      )}
    </>
  )
}

/** Scenes with every line written out, and how many are still unseen. */
function Talks({ title, scenes, unseen }: { title: string; scenes: WikiScene[]; unseen: number }) {
  const { t } = useTranslation()
  if (scenes.length === 0 && unseen === 0) return null
  return (
    <div className="wk-talks">
      <h3>
        {t(title)}
        {unseen > 0 && <small> ({t('ui-wiki-node-unseen', { count: unseen })})</small>}
      </h3>
      {scenes.map((scene) => (
        <div key={scene.id} className="wk-scene" data-testid={`wiki-scene-${scene.id}`}>
          {scene.speakers.map((speaker, n) => (
            <Line key={n} speaker={speaker} text={`dialogue-${scene.id}-${n + 1}`} />
          ))}
        </div>
      ))}
    </div>
  )
}

/** One line: who says it, then the words in italics; narration alone. */
function Line({ speaker, text }: { speaker: string | null; text: string }) {
  const { t } = useTranslation()
  return speaker === null ? (
    <p className="wk-line wk-line--narration">
      <i>{t(text)}</i>
    </p>
  ) : (
    <p className="wk-line">
      <b>{t(speaker)}:</b> “<i>{t(text)}</i>”
    </p>
  )
}
