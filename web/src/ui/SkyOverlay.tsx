import { useId } from 'react'

import type { Sky } from '../protocol/generated/Sky.ts'

/**
 * The sky over a place, inside an SVG: the dark of a rainy night, and the
 * rain itself, a pattern of streaks sliding down one tile so it loops. It
 * covers the whole drawing and lets clicks through; a clear sky draws nothing.
 */
export function SkyOverlay({ sky }: { sky: Sky }) {
  // useId's own characters are not safe inside url(#…).
  const id = `rain-${useId().replace(/[^a-zA-Z0-9]/g, '')}`
  if (sky === 'clear') return null
  return (
    <g className="sky" data-testid="rain">
      {sky === 'night_rain' && (
        <rect className="sky__night" width="100%" height="100%" data-testid="night" />
      )}
      <g className="sky__rain">
        <defs>
          <pattern id={id} width="60" height="60" patternUnits="userSpaceOnUse">
            <path d="M10 0 L4 18 M40 25 L34 43" />
          </pattern>
        </defs>
        <rect x="-60" y="-60" width="120%" height="120%" fill={`url(#${id})`} />
      </g>
    </g>
  )
}
