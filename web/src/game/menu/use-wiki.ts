import { useEffect, useState } from 'react'

import type { Wiki } from '../../protocol/generated/Wiki.ts'
import { fetchWiki } from '../../api/fetch-wiki.ts'

/**
 * The player's wiki (what the account knows), fetched when a menu screen
 * opens: skill trees, what items do, what loot sells for. `null` until it
 * arrives.
 */
export function useWiki(): Wiki | null {
  const [wiki, setWiki] = useState<Wiki | null>(null)
  useEffect(() => {
    const controller = new AbortController()
    fetchWiki(false, controller.signal)
      .then(setWiki)
      .catch(() => {
        // Aborted on close: nothing to update.
      })
    return () => controller.abort()
  }, [])
  return wiki
}
