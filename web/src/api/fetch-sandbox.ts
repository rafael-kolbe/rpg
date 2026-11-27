import type { SandboxList } from '../protocol/generated/SandboxList.ts'
import { fetchJson } from '../utils/fetch-json.ts'

/**
 * Calls `GET /api/sandbox`: the scenarios and what a battle can be put
 * together from. Builds without the sandbox answer 404: `null`.
 */
export async function fetchSandbox(signal?: AbortSignal): Promise<SandboxList | null> {
  const response = await fetchJson<SandboxList>('/api/sandbox', { signal })
  return response?.status === 200 && response.body ? response.body : null
}
