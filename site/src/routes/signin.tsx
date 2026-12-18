import { Link, createFileRoute, useNavigate } from '@tanstack/react-router'
import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'

import { RecoveryCode } from '#/components/RecoveryCode'
import { api } from '#/lib/api'
import { useSession } from '#/lib/session'

type Mode = 'login' | 'register' | 'recover'

export const Route = createFileRoute('/signin')({
  validateSearch: (search): { mode?: Mode } => ({
    mode: search.mode === 'register' || search.mode === 'recover' ? search.mode : undefined,
  }),
  head: () => ({ meta: [{ title: 'Sign in · Siamscape' }] }),
  component: SignIn,
})

const TITLES: Record<Mode, string> = {
  login: 'Sign in',
  register: 'Create your account',
  recover: 'Reset your password',
}

function SignIn() {
  const { mode = 'login' } = Route.useSearch()
  const { session, refresh } = useSession()
  const navigate = useNavigate()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [recovery, setRecovery] = useState<string>()

  useEffect(() => {
    setError('')
  }, [mode])

  useEffect(() => {
    if (session?.username && !recovery) navigate({ to: '/account' })
  }, [session, recovery, navigate])

  async function submit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    const data = Object.fromEntries(new FormData(form)) as Record<string, string>
    if (mode !== 'login' && data.password !== data.confirm) return setError('Passwords do not match.')
    delete data.confirm
    const body: Record<string, unknown> = { ...data }
    if (mode === 'register') body.import = data.import === 'on'

    await attempt(async () => {
      const result = await api<{ recovery: string | null }>(mode, body)
      form.reset()
      if (result.recovery) setRecovery(result.recovery)
      await refresh()
    })
  }

  async function attempt(action: () => Promise<void>) {
    setBusy(true)
    setError('')
    try {
      await action()
    } catch (e) {
      setError((e as Error).message)
    } finally {
      setBusy(false)
    }
  }

  if (recovery) {
    return (
      <main className="page auth">
        <RecoveryCode code={recovery} onDone={() => navigate({ to: '/account' })} />
      </main>
    )
  }

  const guests = mode === 'register' ? (session?.characters ?? []) : []

  return (
    <main className="page auth">
      <div className="card auth-card">
        <p className="eyebrow">Your account</p>
        <h1>{TITLES[mode]}</h1>
        <form onSubmit={submit} aria-busy={busy}>
          <label>
            Account name
            <input
              name="username"
              required
              minLength={3}
              maxLength={24}
              pattern="[a-zA-Z0-9_\-]{3,24}"
              autoComplete="username"
              autoCapitalize="none"
              spellCheck={false}
            />
          </label>
          {mode === 'register' && <small>3–24 letters, numbers, underscores or hyphens. Your character names are separate.</small>}
          {mode === 'recover' && (
            <label>
              Recovery code
              <input name="recovery" required autoComplete="off" spellCheck={false} />
            </label>
          )}
          <label>
            {mode === 'recover' ? 'New password' : 'Password'}
            <input
              name="password"
              type="password"
              required
              minLength={15}
              maxLength={128}
              autoComplete={mode === 'login' ? 'current-password' : 'new-password'}
            />
          </label>
          {mode !== 'login' && (
            <>
              <small>Use at least 15 characters. A short phrase works well.</small>
              <label>
                Confirm password
                <input name="confirm" type="password" required autoComplete="new-password" />
              </label>
            </>
          )}
          {guests.length > 0 && (
            <label className="check">
              <input type="checkbox" name="import" />
              <span>
                Bring my guest characters into this account
                <small>{guests.map((c) => c.name).join(', ')}</small>
              </span>
            </label>
          )}
          <p role="alert" className="error">
            {error}
          </p>
          <button className="button wide" disabled={busy}>
            {busy ? 'Please wait…' : TITLES[mode]}
          </button>
        </form>

        {mode === 'login' && session?.test_available && (
          <button
            type="button"
            className="test-account"
            disabled={busy}
            onClick={() => attempt(async () => void (await api('demo'), await refresh()))}
          >
            <img src="/assets/ui/pack.png" alt="" width={36} height={36} />
            <span>
              {session.test_saved ? 'Resume test account' : 'Play test account'}
              <small>
                {session.test_saved ? 'Mali Test · continue your saved progress' : '21 trained skills · 2,500 baht · no sign-up'}
              </small>
            </span>
          </button>
        )}

        <div className="auth-links">
          {mode === 'login' ? (
            <>
              <Link to="/signin" search={{ mode: 'register' }}>
                Create account
              </Link>
              <Link to="/signin" search={{ mode: 'recover' }}>
                Forgot password?
              </Link>
            </>
          ) : (
            <Link to="/signin" search={{ mode: undefined }}>
              Back to sign in
            </Link>
          )}
        </div>
      </div>
    </main>
  )
}
