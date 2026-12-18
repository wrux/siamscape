import { Link, createFileRoute, useNavigate } from '@tanstack/react-router'
import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'

import { Journey } from '#/components/Brand'
import { CHARACTER_NAME, api } from '#/lib/api'
import type { HiscoreSkill, Roster, Standing } from '#/lib/api'
import { useSession } from '#/lib/session'

export const Route = createFileRoute('/account/')({ component: Characters })

function Characters() {
  const { session } = useSession()
  const [roster, setRoster] = useState<Roster>()
  const [error, setError] = useState('')

  useEffect(() => {
    api<Roster>('characters').then(setRoster, (e: Error) => setError(e.message))
  }, [])

  if (!roster) return <p className="muted">{error || 'Gathering your characters…'}</p>

  const [latest, ...others] = roster.characters
  const taken = roster.characters.map((c) => c.name.toLowerCase())

  if (!latest) {
    return (
      <section className="panel" style={{ maxWidth: '36rem' }}>
        <Journey at="character" />
        <h2 style={{ marginTop: '1.5rem' }}>Name your first character</h2>
        <p className="muted">This is the name other players see in the world and on the hiscores. You can make more characters later.</p>
        <NewCharacter taken={taken} action="Enter the world" />
      </section>
    )
  }

  return (
    <>
      <section className="panel resume" aria-label="Continue playing">
        <div>
          <p className="eyebrow">{latest.started ? 'Pick up where you left off' : 'Ready to begin'}</p>
          <h2>{latest.name}</h2>
          <p>{describe(latest)}</p>
        </div>
        <Link to="/play" search={{ character: latest.name }} className="button button-large">
          {latest.started ? 'Continue playing' : 'Enter the world'}
        </Link>
      </section>

      <div className="roster">
        {[latest, ...others].map((character) => (
          <CharacterCard key={character.name} character={character} skills={roster.skills} />
        ))}
        {!session?.demo && (
          <section className="panel quiet">
            <h3>New character</h3>
            <p className="muted">A fresh start with its own skills, pack and quests.</p>
            <NewCharacter taken={taken} action="Create and play" />
          </section>
        )}
      </div>
      <p className="fine-print">Levels and ranks are recorded each time a character signs out of the world, so a character in play shows its last visit.</p>
    </>
  )
}

function CharacterCard({ character, skills }: { character: Standing; skills: HiscoreSkill[] }) {
  const levels = new Map(character.skills.map((skill) => [skill.id, skill.level]))
  const recorded = character.recorded_at != null

  return (
    <article className="panel quiet character">
      <div className="character-top">
        <div>
          <h3>{character.name}</h3>
          <small>{describe(character)}</small>
        </div>
        <Link to="/play" search={{ character: character.name }} className="button button-small">
          Play
        </Link>
      </div>
      <dl className="figures">
        <div>
          <dt>Level</dt>
          <dd>{recorded ? character.total_level.toLocaleString() : '–'}</dd>
        </div>
        <div>
          <dt>XP</dt>
          <dd>{recorded ? compact(character.total_xp) : '–'}</dd>
        </div>
        <div>
          <dt>Rank</dt>
          <dd>{character.rank ? '#' + character.rank.toLocaleString() : '–'}</dd>
        </div>
      </dl>
      {recorded && (
        <details>
          <summary>Skills</summary>
          <div className="skill-grid">
            {skills.map((skill) => (
              <span key={skill.id} className={levels.has(skill.id) ? '' : 'untrained'} title={skill.name}>
                {skill.icon && <img src={'/assets/' + skill.icon} alt="" />}
                <span className="sr">{skill.name} </span>
                {levels.get(skill.id) ?? 1}
              </span>
            ))}
          </div>
        </details>
      )}
    </article>
  )
}

function NewCharacter({ taken, action }: { taken: string[]; action: string }) {
  const navigate = useNavigate()
  const [error, setError] = useState('')

  // The world creates the character when it first arrives, so naming it is enough here.
  function create(event: FormEvent<HTMLFormElement>) {
    event.preventDefault()
    const name = String(new FormData(event.currentTarget).get('name')).trim()
    if (!CHARACTER_NAME.test(name)) return setError('Use 1–24 letters, numbers, spaces, underscores or hyphens.')
    if (taken.includes(name.toLowerCase())) return setError('You already have that character. Choose Play on its card.')
    navigate({ to: '/play', search: { character: name } })
  }

  return (
    <form onSubmit={create}>
      <label>
        Character name
        <input name="name" required maxLength={24} autoComplete="off" spellCheck={false} placeholder="Wayfarer" />
      </label>
      <p role="alert" className="error">
        {error}
      </p>
      <button className="button wide">{action}</button>
    </form>
  )
}

function describe(character: Standing) {
  return character.started ? 'Last played ' + formatSaved(character.updated_at) : 'New journey, not yet begun'
}

function compact(value: number) {
  return new Intl.NumberFormat(undefined, { notation: 'compact', maximumFractionDigits: 1 }).format(value)
}

function formatSaved(value: string | null) {
  if (!value) return 'recently'
  const date = new Date(value.replace(' ', 'T') + 'Z')
  return Number.isNaN(date.getTime()) ? value : date.toLocaleString(undefined, { dateStyle: 'medium', timeStyle: 'short' })
}
