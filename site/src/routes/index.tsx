import { Link, createFileRoute } from '@tanstack/react-router'
import { useEffect, useState } from 'react'

import { Emblem, Landscape } from '#/components/Landscape'
import { api } from '#/lib/api'
import type { Hiscores } from '#/lib/api'
import { useSession } from '#/lib/session'

export const Route = createFileRoute('/')({ component: Home })

const FACTS = [
  ['21', 'skills to master'],
  ['25', 'quests to uncover'],
  ['10', 'cities to stamp'],
  ['162', 'items to trade'],
]

const FEATURES = [
  {
    icon: '/assets/ui/hud-globe.png',
    title: 'Travel the river kingdoms',
    text: 'Walk from Chatuchak Market to the temples of Bagan, the paper workshops of Chiang Mai and the old capital of Luang Prabang. Every district has its own residents, stations and secrets.',
  },
  {
    icon: '/assets/ui/fish.png',
    title: 'Train at your own pace',
    text: 'Fish from the piers, cook street wok on the hearths, mine the regional seams and craft from what you gather. Each of the 21 skills climbs all the way to level 99.',
  },
  {
    icon: '/assets/ui/quests.png',
    title: 'Quest with friends',
    text: 'Feed the golden carp at Carp Landing, chase the Seven Feathers and trace runes across Bagan. Many quests reward teamwork, and the journal pins your next step on the map.',
  },
  {
    icon: '/assets/ui/baht.png',
    title: 'Trade at the exchange',
    text: 'Haggle with players face to face or list your goods at the Chatuchak Exchange. Sales complete while you’re offline, and your baht waits for you when you return.',
  },
]

function Home() {
  const { session } = useSession()
  const play = session?.username ? '/account' : '/signin'

  return (
    <main>
      <section className="hero">
        <Landscape className="hero-art" />
        <div className="hero-copy">
          <Emblem className="hero-emblem" />
          <p className="eyebrow">A free browser MMORPG</p>
          <h1>Siamscape</h1>
          <p className="lede">
            An old-school adventure along the rivers of Siam. Fish at dawn, trade at dusk and light the lanterns of a living
            world shared with every other player.
          </p>
          <div className="actions">
            <Link to={play} className="button">
              Play free now
            </Link>
            <Link to="/hiscores" search={{ skill: undefined }} className="button button-ghost">
              View hiscores
            </Link>
          </div>
        </div>
      </section>

      <section className="facts" aria-label="Siamscape in numbers">
        {FACTS.map(([value, label]) => (
          <div key={label}>
            <strong>{value}</strong>
            <span>{label}</span>
          </div>
        ))}
      </section>

      <section className="page features">
        <header className="section-head">
          <p className="eyebrow">The world</p>
          <h2>One world, every player in it</h2>
          <p>Siamscape runs on a single shared world server. The people you pass on the bridge are real players, and the market moves with them.</p>
        </header>
        <div className="feature-grid">
          {FEATURES.map((feature) => (
            <article className="card feature" key={feature.title}>
              <img src={feature.icon} alt="" width={48} height={48} />
              <h3>{feature.title}</h3>
              <p>{feature.text}</p>
            </article>
          ))}
        </div>
      </section>

      <TopPlayers />

      <section className="page browser-play">
        <div className="card wide">
          <div>
            <p className="eyebrow">No download</p>
            <h2>Play in your browser, fullscreen</h2>
            <p>
              Siamscape runs on WebGL 2 in any modern browser. Sign in, pick a character and step straight into the world.
              Go fullscreen with one click, and your progress saves to your account as you play.
            </p>
          </div>
          <Link to={play} className="button">
            {session?.username ? 'Choose a character' : 'Create your account'}
          </Link>
        </div>
      </section>
    </main>
  )
}

function TopPlayers() {
  const [board, setBoard] = useState<Hiscores>()

  useEffect(() => {
    api<Hiscores>('hiscores').then(setBoard).catch(() => undefined)
  }, [])

  return (
    <section className="page top-players">
      <header className="section-head">
        <p className="eyebrow">Hall of fame</p>
        <h2>Top adventurers</h2>
      </header>
      <div className="card">
        {!board ? (
          <p className="muted">Loading the hiscores…</p>
        ) : board.rows.length === 0 ? (
          <p className="muted">No one has trained yet. The first name on the board could be yours.</p>
        ) : (
          <ol className="podium">
            {board.rows.slice(0, 5).map((row) => (
              <li key={row.rank}>
                <span className="rank">{row.rank}</span>
                <span className="name">{row.name}</span>
                <span className="muted">Total level {row.level.toLocaleString()}</span>
              </li>
            ))}
          </ol>
        )}
        <Link to="/hiscores" search={{ skill: undefined }} className="text-link">
          See the full hiscores ›
        </Link>
      </div>
    </section>
  )
}
