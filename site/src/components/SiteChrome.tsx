import { Link } from '@tanstack/react-router'

import { displayName, useSession } from '#/lib/session'
import { Lockup, Weave } from './Brand'

export function SiteHeader() {
  const { session } = useSession()
  const signedIn = Boolean(session?.username)

  return (
    <header className="site-header">
      <Lockup />
      <nav aria-label="Main">
        <Link to="/" activeOptions={{ exact: true }}>
          Home
        </Link>
        <Link to="/hiscores" search={{ skill: undefined }}>
          Hiscores
        </Link>
        {signedIn ? (
          <Link to="/account">{displayName(session!)}</Link>
        ) : (
          <Link to="/signin" search={{ mode: undefined }}>
            Sign in
          </Link>
        )}
      </nav>
      {signedIn ? (
        <Link to="/account" className="button button-small">
          Play now
        </Link>
      ) : (
        <Link to="/signin" search={{ mode: 'register' }} className="button button-small">
          Play free
        </Link>
      )}
    </header>
  )
}

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <Weave />
      <div className="footer-grid">
        <div>
          <Lockup />
          <p>An old-school adventure on the rivers of Siam. Free to play in your browser, in one world shared by everyone.</p>
        </div>
        <nav aria-label="Game">
          <strong>The game</strong>
          <Link to="/signin" search={{ mode: 'register' }}>
            Create an account
          </Link>
          <Link to="/hiscores" search={{ skill: undefined }}>
            Hiscores
          </Link>
        </nav>
        <nav aria-label="Account">
          <strong>Your account</strong>
          <Link to="/account">Characters</Link>
          <Link to="/account/security">Password and security</Link>
          <Link to="/signin" search={{ mode: 'recover' }}>
            Reset a password
          </Link>
        </nav>
        <small>© {new Date().getFullYear()} Siamscape. A proof of concept, so saves may be reset.</small>
      </div>
    </footer>
  )
}
