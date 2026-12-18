import { Link, Outlet, createFileRoute, useNavigate } from '@tanstack/react-router'
import { useEffect } from 'react'

import { api } from '#/lib/api'
import { useSession } from '#/lib/session'

export const Route = createFileRoute('/account')({
  head: () => ({ meta: [{ title: 'Your account · Siamscape' }] }),
  component: AccountLayout,
})

function AccountLayout() {
  const { session, error, refresh } = useSession()
  const navigate = useNavigate()

  useEffect(() => {
    if (session && !session.username) navigate({ to: '/signin', search: { mode: undefined } })
  }, [session, navigate])

  if (!session?.username) {
    return (
      <main className="page narrow">
        <p className="muted">{error ?? 'Opening your account…'}</p>
      </main>
    )
  }

  // Ending the session also signs the account's characters out of the world within seconds.
  async function signOut() {
    await api('logout')
    await navigate({ to: '/' })
    await refresh()
  }

  return (
    <main className="page">
      <header className="account-head">
        <div>
          <p className="eyebrow">
            <span lang="th">สวัสดี</span> · {session.demo ? 'Test account, saved in this browser' : 'Signed in'}
          </p>
          <h1>{session.demo ? 'Test account' : session.username}</h1>
        </div>
        <button className="button button-small button-ghost" onClick={signOut}>
          Sign out
        </button>
      </header>
      <nav className="tabs" aria-label="Account">
        <Link to="/account" activeOptions={{ exact: true }}>
          Characters
        </Link>
        <Link to="/account/security">Security</Link>
      </nav>
      <Outlet />
    </main>
  )
}
