import { Link, createFileRoute, useNavigate } from '@tanstack/react-router'
import { useEffect, useRef, useState } from 'react'

import { Emblem } from '#/components/Landscape'
import { CHARACTER_NAME } from '#/lib/api'
import { useSession } from '#/lib/session'

export const Route = createFileRoute('/play')({
  validateSearch: (search): { character: string } => ({
    character: typeof search.character === 'string' ? search.character : '',
  }),
  head: () => ({ meta: [{ title: 'Playing · Siamscape' }] }),
  component: Play,
})

function Play() {
  const { character } = Route.useSearch()
  const { session } = useSession()
  const navigate = useNavigate()
  const stage = useRef<HTMLDivElement>(null)
  const frame = useRef<HTMLIFrameElement>(null)
  const [fullscreen, setFullscreen] = useState(false)
  const [notice, setNotice] = useState('')
  const valid = CHARACTER_NAME.test(character)

  useEffect(() => {
    if (session && !session.username) navigate({ to: '/signin', search: { mode: undefined } })
    else if (session && !valid) navigate({ to: '/account' })
  }, [session, valid, navigate])

  useEffect(() => {
    const sync = () => {
      setFullscreen(document.fullscreenElement === stage.current)
      frame.current?.focus()
    }
    document.addEventListener('fullscreenchange', sync)
    return () => document.removeEventListener('fullscreenchange', sync)
  }, [])

  async function toggleFullscreen() {
    if (document.fullscreenElement) return void document.exitFullscreen().catch(() => undefined)
    // Some embedded browsers leave the request pending instead of refusing it...
    const stalled = setTimeout(() => {
      if (!document.fullscreenElement) showNotice('Fullscreen didn’t start. Press F11, or open the game in a regular browser tab.')
    }, 2500)
    try {
      await stage.current?.requestFullscreen()
    } catch {
      showNotice('Fullscreen is blocked here. Try a regular browser tab.')
    } finally {
      clearTimeout(stalled)
    }
  }

  function showNotice(message: string) {
    setNotice(message)
    setTimeout(() => setNotice(''), 6000)
  }

  if (!session?.username || !valid) {
    return (
      <main className="page narrow">
        <p className="muted">Preparing your character…</p>
      </main>
    )
  }

  return (
    <div className="play" ref={stage}>
      <div className="play-bar">
        <Link to="/" className="brand">
          <Emblem className="brand-emblem" />
          <span>Siamscape</span>
        </Link>
        <span className="playing">
          Playing as <strong>{character}</strong>
        </span>
        <output className="play-notice">{notice}</output>
        <button className="button button-small" onClick={toggleFullscreen} aria-pressed={fullscreen}>
          {fullscreen ? 'Exit fullscreen' : 'Fullscreen'}
        </button>
        <Link to="/account" className="button button-small button-ghost">
          Leave game
        </Link>
      </div>
      {/* The game page joins straight away with ?play and saves when the frame closes... */}
      <iframe
        ref={frame}
        className="game-frame"
        title={'Siamscape game world, playing as ' + character}
        src={'/game?' + new URLSearchParams({ play: character })}
        allow="fullscreen; autoplay; gamepad"
        onLoad={() => frame.current?.focus()}
      />
    </div>
  )
}
