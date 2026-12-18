import { createContext, useCallback, useContext, useEffect, useState } from 'react'
import type { ReactNode } from 'react'

import { api } from './api'
import type { Session } from './api'

type SessionState = {
  /** `undefined` until the browser has asked the account service. */
  session: Session | undefined
  error: string | null
  refresh: () => Promise<Session>
}

const SessionContext = createContext<SessionState | null>(null)

// Sessions live in an HttpOnly cookie scoped to /api, so only the browser can read them...
export function SessionProvider({ children }: { children: ReactNode }) {
  const [session, setSession] = useState<Session>()
  const [error, setError] = useState<string | null>(null)

  const refresh = useCallback(async () => {
    const next = await api<Session>('session')
    setSession(next)
    setError(null)
    return next
  }, [])

  useEffect(() => {
    refresh().catch((e: Error) => setError(e.message))
  }, [refresh])

  return <SessionContext.Provider value={{ session, error, refresh }}>{children}</SessionContext.Provider>
}

export function useSession() {
  const state = useContext(SessionContext)
  if (!state) throw new Error('useSession needs a SessionProvider')
  return state
}

export function displayName(session: Session) {
  return session.demo ? 'Test account' : session.username
}
