// The game gateway forwards these same-origin POSTs to the Laravel Rust backend.
export type Character = {
  name: string
  updated_at: string | null
  last_x: number | null
  last_z: number | null
}

export type Session = {
  username: string | null
  characters: Character[]
  test_available: boolean
  test_saved: boolean
  demo: boolean
}

export type HiscoreSkill = { id: string; name: string; icon: string | null }
export type HiscoreRow = { rank: number; name: string; level: number; xp: number }
export type Hiscores = {
  skill: string
  skills: HiscoreSkill[]
  ranked: number
  rows: HiscoreRow[]
}

/** One of the account's characters, with standings from its last sign-out of the world. */
export type Standing = {
  name: string
  updated_at: string | null
  started: boolean
  recorded_at: number | null
  total_level: number
  total_xp: number
  rank: number | null
  skills: { id: string; level: number; xp: number }[]
}
export type Roster = { characters: Standing[]; skills: HiscoreSkill[] }

export class ApiError extends Error {
  constructor(
    message: string,
    readonly status: number,
  ) {
    super(message)
  }
}

export async function api<T>(action: string, body: object = {}): Promise<T> {
  let response: Response
  try {
    response = await fetch('/api/' + action, {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify(body),
      cache: 'no-store',
      signal: AbortSignal.timeout(12000),
    })
  } catch {
    throw new ApiError('The game servers are unreachable. Please try again.', 0)
  }
  const result = await response.json().catch(() => null)
  if (response.status >= 500 && !result?.message) {
    throw new ApiError('The account service is unavailable. Please try again.', response.status)
  }
  if (!response.ok) {
    throw new ApiError(result?.message || 'Please check your details and try again.', response.status)
  }
  return result as T
}

export const CHARACTER_NAME = /^[\p{L}\p{M}0-9 _-]{1,24}$/u

export function playUrl(character: string) {
  return '/play?' + new URLSearchParams({ character })
}
