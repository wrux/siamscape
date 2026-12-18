import { Link } from '@tanstack/react-router'

// The Siamscape mark: a lotus bud that is also a temple spire, lit over its own reflection
// on the river, inside a redented lozenge like the corners of a chedi.
export function Mark({ className, title }: { className?: string; title?: string }) {
  return (
    <svg className={className} viewBox="0 0 64 64" role={title ? 'img' : undefined} aria-label={title} aria-hidden={title ? undefined : true}>
      <path
        fill="none"
        stroke="currentColor"
        strokeWidth="2.5"
        strokeLinejoin="miter"
        d="M32 3 37 8h5v5l14 14 5 5-5 5-14 14v5h-5l-5 5-5-5h-5v-5L8 37l-5-5 5-5 14-14V8h5Z"
      />
      <path fill="currentColor" d="M32 11c6 8 8 15 0 26-8-11-6-18 0-26Z" />
      <path fill="currentColor" opacity=".72" d="M32 39c-9-1-14-8-13-17 6 3 11 9 13 17Zm0 0c9-1 14-8 13-17-6 3-11 9-13 17Z" />
      <path fill="currentColor" opacity=".45" d="M32 40c-9 2-16-1-20-8 8-1 15 2 20 8Zm0 0c9 2 16-1 20-8-8-1-15 2-20 8Z" />
      <path stroke="currentColor" strokeWidth="2" strokeLinecap="round" d="M23 44.5h18M26.5 48.5h11M30 52.5h4" />
    </svg>
  )
}

/** The mark beside the wordmark, as the header, footer and game bar show it. */
export function Lockup({ className = '' }: { className?: string }) {
  return (
    <Link to="/" className={'lockup ' + className} aria-label="Siamscape home">
      <Mark className="lockup-mark" />
      <span className="lockup-name">
        Siamscape
        <span lang="th" aria-hidden="true">
          สยามสเคป
        </span>
      </span>
    </Link>
  )
}

/** A band of woven lozenges, after the hem of a pha sin. */
export function Weave({ className = '' }: { className?: string }) {
  return <div className={'weave ' + className} aria-hidden="true" />
}

export type JourneyStep = 'account' | 'code' | 'character' | 'play'

const STEPS: [JourneyStep, string][] = [
  ['account', 'Account'],
  ['code', 'Recovery code'],
  ['character', 'Character'],
  ['play', 'Play'],
]

/** Where a new player is between the landing page and the world. */
export function Journey({ at }: { at: JourneyStep }) {
  const current = STEPS.findIndex(([step]) => step === at)

  return (
    <ol className="journey" aria-label="Getting started">
      {STEPS.map(([step, label], index) => (
        <li key={step} className={index < current ? 'done' : index === current ? 'current' : ''} aria-current={index === current ? 'step' : undefined}>
          <span className="journey-pip">{index < current ? '✓' : index + 1}</span>
          {label}
        </li>
      ))}
    </ol>
  )
}
