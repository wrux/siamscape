import { Link, createFileRoute, useNavigate } from '@tanstack/react-router'
import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'

import { RecoveryCode } from '#/components/RecoveryCode'
import { CHARACTER_NAME, api } from '#/lib/api'
import type { Character } from '#/lib/api'
import { useSession } from '#/lib/session'

export const Route = createFileRoute('/account')({
  head: () => ({ meta: [{ title: 'Your account · Siamscape' }] }),
  component: Account,
})

function Account() {
  const { session, error, refresh } = useSession()
  const navigate = useNavigate()
  const [recovery, setRecovery] = useState<string>()

  useEffect(() => {
    if (session && !session.username) navigate({ to: '/signin', search: { mode: undefined } })
  }, [session, navigate])

  if (recovery) {
    return (
      <main className="page auth">
        <RecoveryCode code={recovery} onDone={() => setRecovery(undefined)} />
      </main>
    )
  }

  if (!session?.username) {
    return (
      <main className="page narrow">
        <p className="muted">{error ?? 'Opening your account…'}</p>
      </main>
    )
  }

  async function signOut() {
    await api('logout')
    await navigate({ to: '/' })
    await refresh()
  }

  return (
    <main className="page account">
      <header className="section-head left">
        <p className="eyebrow">{session.demo ? 'Test account · saved in this browser' : 'Signed in as ' + session.username}</p>
        <h1>Choose your character</h1>
        <p>Pick up where you left off, or start a new journey. Each character keeps its own skills, pack and quests.</p>
      </header>

      <div className="account-grid">
        <section className="card" aria-labelledby="roster">
          <h2 id="roster">Characters</h2>
          {session.characters.length === 0 ? (
            <p className="muted">No characters yet. Name your first one to begin.</p>
          ) : (
            <ul className="roster">
              {session.characters.map((character) => (
                <CharacterRow key={character.name} character={character} />
              ))}
            </ul>
          )}
          {!session.demo && <NewCharacter taken={session.characters.map((c) => c.name.toLowerCase())} />}
        </section>

        <aside className="stack">
          {!session.demo && <PasswordChange onChanged={setRecovery} />}
          <section className="card">
            <h2>Session</h2>
            <p className="muted">
              {session.demo
                ? 'Anyone using this browser profile can resume the test account.'
                : 'You stay signed in on this browser for up to seven days.'}
            </p>
            <button className="button button-ghost wide" onClick={signOut}>
              Sign out
            </button>
          </section>
        </aside>
      </div>
    </main>
  )
}

function CharacterRow({ character }: { character: Character }) {
  const saved = character.last_x == null ? 'New journey' : 'Last saved ' + formatSaved(character.updated_at)

  return (
    <li>
      <div>
        <strong>{character.name}</strong>
        <small className="muted">{saved}</small>
      </div>
      <Link to="/play" search={{ character: character.name }} className="button button-small">
        Play
      </Link>
    </li>
  )
}

function NewCharacter({ taken }: { taken: string[] }) {
  const navigate = useNavigate()
  const [error, setError] = useState('')

  function create(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const name = String(new FormData(event.currentTarget).get('name')).trim()
    if (!CHARACTER_NAME.test(name)) return setError('Use 1–24 letters, numbers, spaces, underscores or hyphens.')
    if (taken.includes(name.toLowerCase())) return setError('You already have that character. Choose Play above.')
    navigate({ to: '/play', search: { character: name } })
  }

  return (
    <form className="new-character" onSubmit={create}>
      <label>
        New character name
        <input name="name" required maxLength={24} autoComplete="off" spellCheck={false} placeholder="Wayfarer" />
      </label>
      <p role="alert" className="error">
        {error}
      </p>
      <button className="button wide">Create and play</button>
    </form>
  )
}

function PasswordChange({ onChanged }: { onChanged: (recovery: string) => void }) {
  const { refresh } = useSession()
  const [open, setOpen] = useState(false)
  const [error, setError] = useState('')
  const [busy, setBusy] = useState(false)

  async function change(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const data = Object.fromEntries(new FormData(event.currentTarget)) as Record<string, string>
    if (data.password !== data.confirm) return setError('Passwords do not match.')
    setBusy(true)
    setError('')
    try {
      const result = await api<{ recovery: string }>('password', {
        current_password: data.current_password,
        password: data.password,
      })
      await refresh()
      onChanged(result.recovery)
    } catch (e) {
      setError((e as Error).message)
    } finally {
      setBusy(false)
    }
  }

  return (
    <section className="card">
      <h2>Password</h2>
      {!open ? (
        <>
          <p className="muted">Changing your password signs out your other browsers and replaces your recovery code.</p>
          <button className="button button-ghost wide" onClick={() => setOpen(true)}>
            Change password
          </button>
        </>
      ) : (
        <form onSubmit={change} aria-busy={busy}>
          <label>
            Current password
            <input name="current_password" type="password" required autoComplete="current-password" />
          </label>
          <label>
            New password
            <input name="password" type="password" required minLength={15} maxLength={128} autoComplete="new-password" />
          </label>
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
  )
}

function formatSaved(value: string | null) {
  if (!value) return 'recently'
  const date = new Date(value.replace(' ', 'T') + 'Z')
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })
}
