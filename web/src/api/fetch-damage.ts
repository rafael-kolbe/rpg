import type { DamageCurve } from '../protocol/generated/DamageCurve.ts'
import type { DamageQuery } from '../protocol/generated/DamageQuery.ts'
import { fetchJson } from '../utils/fetch-json.ts'

/**
 * `POST /api/wiki/damage`: the wiki's damage calculator, by the battle's own
 * numbers. `null` when the server cannot answer.
 */
export async function fetchDamage(
  query: DamageQuery,
  signal?: AbortSignal,
): Promise<DamageCurve | null> {
  const response = await fetchJson<DamageCurve>('/api/wiki/damage', {
    method: 'POST',
    body: query,
    signal,
  })
  return response?.status === 200 && response.body ? response.body : null
}
