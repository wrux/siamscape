import { Link, createFileRoute, useNavigate } from '@tanstack/react-router'
import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'

import { Journey, Lockup } from '#/components/Brand'
import { Landscape } from '#/components/Landscape'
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

const COPY: Record<Mode, { title: string; action: string; welcome: string; pitch: string }> = {
  login: {
    title: 'Welcome back',
    action: 'Sign in',
    welcome: 'The river remembers you',
    pitch: 'Your characters are where you left them, with their packs, skills and quests intact.',
  },
  register: {
    title: 'Create your account',
    action: 'Create account',
    welcome: 'Four steps to the pier',
    pitch: 'An account keeps your characters safe and puts their names on the hiscores. It’s free, and there’s no email to confirm.',
  },
  recover: {
    title: 'Reset your password',
    action: 'Reset password',
    welcome: 'Lost your way in?',
    pitch: 'Use the recovery code you saved when you created the account. You’ll get a new code afterwards.',
  },
}

const MIN_PASSWORD = 15

function SignIn() {
  const { mode = 'login' } = Route.useSearch()
  const { session, refresh } = useSession()
  const navigate = useNavigate()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)
  const [typed, setTyped] = useState(0)
  const [recovery, setRecovery] = useState<{ code: string; firstTime: boolean }>()

  useEffect(() => {
    setError('')
    setTyped(0)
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
      if (result.recovery) setRecovery({ code: result.recovery, firstTime: mode === 'register' })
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
    return <RecoveryCode code={recovery.code} firstTime={recovery.firstTime} onDone={() => navigate({ to: '/account' })} />
  }

  const copy = COPY[mode]
  const guests = mode === 'register' ? (session?.characters ?? []) : []
  const short = MIN_PASSWORD - typed

  return (
    <main>
      <div className="gate">
        <aside className="gate-art">
          <Landscape className="landscape" />
          <Lockup />
          <div>
            <h2>{copy.welcome}</h2>
            <p>{copy.pitch}</p>
            {mode === 'register' && <Journey at="account" />}
          </div>
        </aside>

        <section className="gate-form">
          <p className="eyebrow">Your account</p>
          <h1>{copy.title}</h1>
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
            {mode === 'register' && <small>3–24 letters, numbers, underscores or hyphens. Only you see it. Character names come next.</small>}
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
                minLength={MIN_PASSWORD}
                maxLength={128}
                autoComplete={mode === 'login' ? 'current-password' : 'new-password'}
                onChange={(event) => setTyped(event.target.value.length)}
              />
            </label>
            {mode !== 'login' && (
              <>
                <small className={short <= 0 ? 'met' : ''} aria-live="polite">
                  {short <= 0
                    ? 'Long enough. A phrase you’ll remember works well.'
                    : typed === 0
                      ? 'At least 15 characters. A short phrase works well.'
                      : `${short} more ${short === 1 ? 'character' : 'characters'} to go.`}
                </small>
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
              {busy ? 'Please wait…' : copy.action}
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

          <p className="switch">
            {mode === 'login' ? (
              <>
                <span>
                  New here?{' '}
                  <Link to="/signin" search={{ mode: 'register' }}>
                    Create an account
                  </Link>
                </span>
                <Link to="/signin" search={{ mode: 'recover' }}>
                  Forgot password?
                </Link>
              </>
            ) : (
              <span>
                Already have an account?{' '}
                <Link to="/signin" search={{ mode: undefined }}>
                  Sign in
                </Link>
              </span>
            )}
          </p>
        </section>
      </div>
    </main>
  )
}
