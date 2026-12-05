import type { DamageReport } from '../protocol/generated/DamageReport.ts'
import type { DamageQuery } from '../protocol/generated/DamageQuery.ts'
import { fetchJson } from '../utils/fetch-json.ts'

/**
 * `POST /api/wiki/damage`: the wiki's damage calculator, by the battle's own
 * numbers. `null` when the server cannot answer.
 */
export async function fetchDamage(
  query: DamageQuery,
  signal?: AbortSignal,
): Promise<DamageReport | null> {
  const response = await fetchJson<DamageReport>('/api/wiki/damage', {
    method: 'POST',
    body: query,
    signal,
  })
  return response?.status === 200 && response.body ? response.body : null
}
