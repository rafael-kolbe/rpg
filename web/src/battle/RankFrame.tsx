/** What a foe is, as its frame shows it. */
export type FoeKind = 'elite' | 'miniboss' | 'boss' | 'summon'

/** The frame's drawing is 60 units across; the avatar's disc is 40 of them. */
const CENTER = 30
const RING = 21.5

/** `count` points around the ring, starting at the top. */
function around(count: number, radius: number): [number, number][] {
  return Array.from({ length: count }, (_, index) => {
    const angle = (index / count) * 2 * Math.PI - Math.PI / 2
    return [CENTER + radius * Math.cos(angle), CENTER + radius * Math.sin(angle)]
  })
}

/** The point at `angle` and `radius` from the center, as path text. */
function at(angle: number, radius: number): string {
  return `${(CENTER + radius * Math.cos(angle)).toFixed(2)} ${(CENTER + radius * Math.sin(angle)).toFixed(2)}`
}

/** Triangles standing out of the ring, `count` of them, `length` long. */
function spikes(count: number, length: number): string {
  const half = Math.PI / count / 2
  return Array.from({ length: count }, (_, index) => {
    const angle = (index / count) * 2 * Math.PI - Math.PI / 2
    return `M${at(angle - half, RING)} L${at(angle, RING + length)} L${at(angle + half, RING)}Z`
  }).join(' ')
}

/** A small diamond centered on a point. */
function diamond([x, y]: [number, number], size: number): string {
  return `M${x} ${y - size} L${x + size} ${y} L${x} ${y + size} L${x - size} ${y}Z`
}

/**
 * The frame around a foe's portrait that tells what it is: a double silver
 * ring with four studs (Elite), a purple ring with eight spikes (Miniboss), a
 * golden ring with twelve spikes and red gems (Boss), a dashed ring (summon).
 */
export function RankFrame({ kind }: { kind: FoeKind }) {
  return (
    <svg
      className={`rank-frame rank-frame--${kind}`}
      viewBox="0 0 60 60"
      aria-hidden="true"
      data-testid={`rank-frame-${kind}`}
    >
      {kind === 'elite' && (
        <>
          <circle cx={CENTER} cy={CENTER} r={RING} fill="none" stroke="#d9dee8" strokeWidth="2.5" />
          <circle
            cx={CENTER}
            cy={CENTER}
            r={RING + 3}
            fill="none"
            stroke="#8a93a6"
            strokeWidth="1.2"
          />
          {around(4, RING + 1.5).map((point) => (
            <path
              key={point.join()}
              d={diamond(point, 3)}
              fill="#6fb7ff"
              stroke="#1b2a44"
              strokeWidth=".8"
            />
          ))}
        </>
      )}
      {kind === 'miniboss' && (
        <>
          <path d={spikes(8, 6)} fill="#9b59d6" stroke="#2a1240" strokeWidth=".8" />
          <circle cx={CENTER} cy={CENTER} r={RING} fill="none" stroke="#b77ef0" strokeWidth="3" />
        </>
      )}
      {kind === 'boss' && (
        <>
          <path d={spikes(12, 7)} fill="#e0b13a" stroke="#4a3208" strokeWidth=".8" />
          <circle cx={CENTER} cy={CENTER} r={RING} fill="none" stroke="#f2c94c" strokeWidth="3.2" />
          {around(4, RING).map((point) => (
            <circle
              key={point.join()}
              cx={point[0]}
              cy={point[1]}
              r="2.4"
              fill="#d63a2f"
              stroke="#4a3208"
              strokeWidth=".7"
            />
          ))}
        </>
      )}
      {kind === 'summon' && (
        <circle
          cx={CENTER}
          cy={CENTER}
          r={RING}
          fill="none"
          stroke="#9fb3c8"
          strokeWidth="2.2"
          strokeDasharray="4 3"
        />
      )}
    </svg>
  )
}
