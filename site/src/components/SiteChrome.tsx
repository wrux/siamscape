import { Link } from '@tanstack/react-router'

import { displayName, useSession } from '#/lib/session'
import { Emblem } from './Landscape'

export function SiteHeader() {
  const { session } = useSession()
  const signedIn = Boolean(session?.username)

  return (
    <header className="site-header">
      <Link to="/" className="brand">
        <Emblem className="brand-emblem" />
        <span>Siamscape</span>
      </Link>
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
      <Link to={signedIn ? '/account' : '/signin'} className="button button-small">
        Play now
      </Link>
    </header>
  )
}

export function SiteFooter() {
  return (
    <footer className="site-footer">
      <div>
        <Emblem className="footer-emblem" />
        <strong>Siamscape</strong>
        <p>An old-school adventure across the river kingdoms. Free to play in your browser.</p>
      </div>
      <nav aria-label="Footer">
        <Link to="/hiscores" search={{ skill: undefined }}>
          Hiscores
        </Link>
        <Link to="/signin" search={{ mode: 'register' }}>
          Create account
        </Link>
        <Link to="/account">Your account</Link>
      </nav>
      <small>© {new Date().getFullYear()} Siamscape. A proof of concept, so saves may be reset.</small>
    </footer>
  )
}
