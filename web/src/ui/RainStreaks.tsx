import { useId } from 'react'

/**
 * Falling rain inside an SVG: a pattern of streaks sliding down one tile,
 * so it loops; it covers the whole drawing and lets clicks through.
 */
export function RainStreaks() {
  // useId's own characters are not safe inside url(#…).
  const id = `rain-${useId().replace(/[^a-zA-Z0-9]/g, '')}`
  return (
    <g className="rain" data-testid="rain">
      <defs>
        <pattern id={id} width="60" height="60" patternUnits="userSpaceOnUse">
          <path d="M10 0 L4 18 M40 25 L34 43" />
        </pattern>
      </defs>
      <rect x="-60" y="-60" width="120%" height="120%" fill={`url(#${id})`} />
    </g>
  )
}
