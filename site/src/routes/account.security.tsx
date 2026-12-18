import { createFileRoute } from '@tanstack/react-router'
import { useState } from 'react'
import type { FormEvent } from 'react'

import { api } from '#/lib/api'
import { useSession } from '#/lib/session'

export const Route = createFileRoute('/account/security')({
  head: () => ({ meta: [{ title: 'Security · Siamscape' }] }),
  component: Security,
})

function Security() {
  const { session, refresh } = useSession()
  const [recovery, setRecovery] = useState<string>()
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  if (session?.demo) {
    return (
      <section className="panel quiet" style={{ maxWidth: '36rem' }}>
        <h2>No password to manage</h2>
        <p className="muted">The test account lives in this browser profile, and anyone using it can resume the character. Create a real account to keep a character safe.</p>
      </section>
    )
  }

  async function change(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const form = event.currentTarget
    const data = Object.fromEntries(new FormData(form)) as Record<string, string>
    if (data.password !== data.confirm) return setError('Passwords do not match.')
    setBusy(true)
    setError('')
    try {
      const result = await api<{ recovery: string }>('password', {
        current_password: data.current_password,
        password: data.password,
      })
      form.reset()
      await refresh()
      setRecovery(result.recovery)
    } catch (e) {
      setError((e as Error).message)
    } finally {
      setBusy(false)
    }
  }

  return (
    <div className="settings">
      <section className="panel quiet">
        <h2>Password</h2>
        {recovery ? (
          <>
            <p>Password changed. This is your new recovery code. It is shown once, and the old one no longer works.</p>
            <code className="recovery">{recovery}</code>
            <button className="button button-ghost wide" style={{ marginTop: '1rem' }} onClick={() => setRecovery(undefined)}>
              I’ve saved my code
            </button>
          </>
        ) : (
          <form onSubmit={change} aria-busy={busy}>
            <p className="muted">Changing it signs out your other browsers and replaces your recovery code.</p>
            <label>
              Current password
              <input name="current_password" type="password" required autoComplete="current-password" />
            </label>
            <label>
              New password
              <input name="password" type="password" required minLength={15} maxLength={128} autoComplete="new-password" />
            </label>
            <small>At least 15 characters. A short phrase works well.</small>
            <label>
              Confirm new password
              <input name="confirm" type="password" required autoComplete="new-password" />
            </label>
            <p role="alert" className="error">
              {error}
            </p>
            <button className="button wide" disabled={busy}>
              {busy ? 'Please wait…' : 'Change password'}
            </button>
          </form>
        )}
      </section>

      <div style={{ display: 'grid', gap: '1.25rem' }}>
        <section className="panel quiet">
          <h2>Recovery code</h2>
          <p className="muted">
            Your recovery code is the only way back in if you forget your password. It was shown once when you created the
            account. If you’ve lost it, change your password here to get a new one.
          </p>
        </section>
        <section className="panel quiet">
          <h2>This browser</h2>
          <p className="muted">You stay signed in here for up to seven days. Signing out also takes your character out of the world and records its hiscores.</p>
        </section>
      </div>
    </div>
  )
}
