import type { Wiki } from '../protocol/generated/Wiki.ts'
import { fetchJson } from '../utils/fetch-json.ts'

/**
 * The wiki: `whole` calls `GET /api/sandbox/wiki` (the author's, every
 * entry; builds without the sandbox answer 404), otherwise `GET /api/wiki`
 * (the logged-in player's: what the account has come to know; 401 when
 * logged out). `null` when there is none to show.
 */
export async function fetchWiki(whole: boolean, signal?: AbortSignal): Promise<Wiki | null> {
  const response = await fetchJson<Wiki>(whole ? '/api/sandbox/wiki' : '/api/wiki', { signal })
  return response?.status === 200 && response.body ? response.body : null
}
