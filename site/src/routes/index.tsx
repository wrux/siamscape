import { Link, createFileRoute } from '@tanstack/react-router'
import { useEffect, useState } from 'react'

import { Mark, Weave } from '#/components/Brand'
import { Landscape } from '#/components/Landscape'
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

const STEPS = [
  {
    title: 'Create a free account',
    text: 'Pick an account name and a passphrase. You get a recovery code to keep, and there’s no email to confirm.',
  },
  {
    title: 'Name your character',
    text: 'Each character keeps its own skills, pack and quests. Make as many as you like on one account.',
  },
  {
    title: 'Arrive at Chatuchak Market',
    text: 'The world opens in your browser. Talk to the stallholders, cast a line from the pier and follow your journal.',
  },
]

const FEATURES = [
  {
    icon: '/assets/ui/hud-globe.png',
    title: 'Travel the river kingdoms',
    text: 'Walk from Chatuchak Market to the temples of Bagan, the paper workshops of Chiang Mai and the old capital of Luang Prabang.',
  },
  {
    icon: '/assets/ui/fish.png',
    title: 'Train at your own pace',
    text: 'Fish from the piers, cook street wok on the hearths, mine the regional seams and craft from what you gather.',
  },
  {
    icon: '/assets/ui/quests.png',
    title: 'Quest with friends',
    text: 'Feed the golden carp at Carp Landing, chase the Seven Feathers and trace runes across Bagan. Your journal pins the next step on the map.',
  },
  {
    icon: '/assets/ui/baht.png',
    title: 'Trade at the exchange',
    text: 'Haggle face to face or list your goods at the Chatuchak Exchange. Sales complete while you’re offline.',
  },
]

function Home() {
  const { session } = useSession()
  const signedIn = Boolean(session?.username)
  const [board, setBoard] = useState<Hiscores>()

  useEffect(() => {
    api<Hiscores>('hiscores').then(setBoard).catch(() => undefined)
  }, [])

  const start = signedIn ? (
    <Link to="/account" className="button button-large">
      Choose a character
    </Link>
  ) : (
    <Link to="/signin" search={{ mode: 'register' }} className="button button-large">
      Play free now
    </Link>
  )

  return (
    <main>
      <section className="hero">
        <Landscape className="hero-art" />
        <div className="hero-copy">
          <Mark className="hero-mark" />
          <p className="hero-thai" lang="th" aria-hidden="true">
            สยามสเคป
          </p>
          <h1>Siamscape</h1>
          <p className="lede">
            An old-school adventure on the rivers of Siam. Fish at dawn, trade at dusk and light the lanterns of one world
            shared with every other player.
          </p>
          <div className="actions">
            {start}
            {!signedIn && (
              <Link to="/signin" search={{ mode: undefined }} className="button button-large button-ghost">
                Sign in
              </Link>
            )}
          </div>
          <p className="hero-note">Free. No download. Runs in your browser.</p>
        </div>
      </section>

      <section className="facts panel" aria-label="Siamscape in numbers">
        {FACTS.map(([value, label]) => (
          <div key={label}>
            <strong>{value}</strong>
            <span>{label}</span>
          </div>
        ))}
      </section>

      <section className="page">
        <header className="section-head">
          <p className="eyebrow">Your first five minutes</p>
          <h2>From this page to the pier</h2>
        </header>
        <ol className="steps">
          {STEPS.map((step) => (
            <li key={step.title}>
              <h3>{step.title}</h3>
              <p>{step.text}</p>
            </li>
          ))}
        </ol>
        <div className="center">{start}</div>
      </section>

      <Weave />

      <section className="page showcase">
        <div>
          <p className="eyebrow">Where you land</p>
          <h2>Chatuchak Market, at lantern hour</h2>
          <p>
            Every journey starts among the stalls of Chatuchak Market, between the shoppers, the stallholders and the Lotus
            Chest, with a minimap full of places to go.
          </p>
          <p>This is the game as it runs in your browser, with nothing to install.</p>
        </div>
        <figure>
          <img src="/chatuchak-market.jpg" alt="The game in play: a character stands among striped market stalls strung with paper lanterns, with the minimap, skills panel and chat box around the view." width={1211} height={852} loading="lazy" />
        </figure>
      </section>

      <section className="page" style={{ paddingTop: 0 }}>
        <header className="section-head">
          <p className="eyebrow">The world</p>
          <h2>One world, every player in it</h2>
          <p>The people you pass on the bridge are real players, and the market moves with them.</p>
        </header>
        <div className="feature-grid">
          {FEATURES.map((feature) => (
            <article className="panel quiet feature" key={feature.title}>
              <img src={feature.icon} alt="" width={48} height={48} />
              <h3>{feature.title}</h3>
              <p>{feature.text}</p>
            </article>
          ))}
        </div>
      </section>

      {board && (
        <section className="page" style={{ paddingTop: 0 }}>
          <header className="section-head">
            <p className="eyebrow">Skills</p>
            <h2>Twenty-one skills, each to level 99</h2>
            <p>Pick a skill to see who leads it.</p>
          </header>
          <div className="skill-wall">
            {board.skills.map((skill) => (
              <Link key={skill.id} to="/hiscores" search={{ skill: skill.id }}>
                {skill.icon && <img src={'/assets/' + skill.icon} alt="" />}
                {skill.name}
              </Link>
            ))}
          </div>
        </section>
      )}

      {board && board.rows.length > 0 && (
        <section className="page" style={{ paddingTop: 0 }}>
          <header className="section-head">
            <p className="eyebrow">Hall of fame</p>
            <h2>Top adventurers</h2>
          </header>
          <ol className="podium">
            {board.rows.slice(0, 5).map((row) => (
              <li key={row.rank}>
                <Leaf rank={row.rank} />
                <span className="name">{row.name}</span>
                <span className="muted">Total level {row.level.toLocaleString()}</span>
              </li>
            ))}
          </ol>
          <div className="center">
            <Link to="/hiscores" search={{ skill: undefined }} className="button button-ghost">
              See the full hiscores
            </Link>
          </div>
        </section>
      )}

      <section className="closing">
        <Weave />
        <p className="eyebrow">The lanterns are lit</p>
        <h2>Your boat is waiting</h2>
        <p>Siamscape runs on WebGL 2 in any modern browser. Go fullscreen with one click, and your progress saves to your account as you play.</p>
        {start}
      </section>
    </main>
  )
}

export function Leaf({ rank }: { rank: number }) {
  const place = ['first', 'second', 'third'][rank - 1] ?? ''

  return (
    <span className={'leaf ' + place}>
      <span>{rank}</span>
    </span>
  )
}
