import { Link, createFileRoute } from '@tanstack/react-router'

import { Mark } from '#/components/Brand'
import { api } from '#/lib/api'
import type { Hiscores as Board } from '#/lib/api'
import { useSession } from '#/lib/session'
import { Leaf } from './index'

export const Route = createFileRoute('/hiscores')({
  validateSearch: (search): { skill?: string } => ({
    skill: typeof search.skill === 'string' && search.skill !== 'overall' ? search.skill : undefined,
  }),
  loaderDeps: ({ search }) => ({ skill: search.skill }),
  // The board comes from the account API through the gateway, which only accepts browser requests...
  ssr: false,
  loader: ({ deps }) => api<Board>('hiscores', { skill: deps.skill ?? 'overall' }),
  head: () => ({ meta: [{ title: 'Hiscores · Siamscape' }] }),
  pendingComponent: () => (
    <main className="page narrow">
      <p className="muted">Counting everyone’s XP…</p>
    </main>
  ),
  errorComponent: ({ error }) => (
    <main className="page narrow">
      <h1>Hiscores unavailable</h1>
      <p className="muted">{error instanceof Error ? error.message : String(error)}</p>
    </main>
  ),
  component: Hiscores,
})

function Hiscores() {
  const board = Route.useLoaderData()
  const { session } = useSession()
  const mine = new Set(session?.characters.map((c) => c.name) ?? [])
  const current = board.skills.find((skill) => skill.id === board.skill)
  const overall = board.skill === 'overall'

  return (
    <main className="page hiscores">
      <header className="section-head left">
        <p className="eyebrow">Hiscores</p>
        <h1>{overall ? 'Overall' : current?.name}</h1>
        <p>
          {overall ? 'Ranked by total level across all 21 skills, then by total XP.' : 'Ranked by level, then by XP.'}{' '}
          {board.ranked.toLocaleString()} {board.ranked === 1 ? 'adventurer' : 'adventurers'} ranked. Standings update
          when a character signs out of the world.
        </p>
      </header>

      <div className="hiscores-grid">
        <nav className="panel quiet skill-list" aria-label="Skills">
          <Link to="/hiscores" search={{ skill: undefined }} className={overall ? 'active' : ''}>
            <Mark className="mini-mark" />
            Overall
          </Link>
          {board.skills.map((skill) => (
            <Link key={skill.id} to="/hiscores" search={{ skill: skill.id }} className={skill.id === board.skill ? 'active' : ''}>
              {skill.icon && <img src={'/assets/' + skill.icon} alt="" />}
              {skill.name}
            </Link>
          ))}
        </nav>

        <section className="panel table-card">
          {board.rows.length === 0 ? (
            <p className="muted">No one has trained {overall ? 'yet' : current?.name + ' yet'}. Be the first on the board.</p>
          ) : (
            <table>
              <thead>
                <tr>
                  <th scope="col">Rank</th>
                  <th scope="col">Name</th>
                  <th scope="col" className="number">
                    {overall ? 'Total level' : 'Level'}
                  </th>
                  <th scope="col" className="number">
                    XP
                  </th>
                </tr>
              </thead>
              <tbody>
                {board.rows.map((row) => (
                  <tr key={row.rank} className={mine.has(row.name) ? 'mine' : undefined}>
                    <td>
                      <Leaf rank={row.rank} />
                    </td>
                    <td>
                      {row.name}
                      {mine.has(row.name) && <span className="tag">You</span>}
                    </td>
                    <td className="number">{row.level.toLocaleString()}</td>
                    <td className="number">{row.xp.toLocaleString()}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          )}
        </section>
      </div>
    </main>
  )
}
