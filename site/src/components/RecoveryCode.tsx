import { useEffect, useState } from 'react'

import { Journey } from './Brand'

export function RecoveryCode({ code, onDone, firstTime = false }: { code: string; onDone: () => void; firstTime?: boolean }) {
  const [copied, setCopied] = useState(false)

  useEffect(() => window.scrollTo(0, 0), [])

  async function copy() {
    await navigator.clipboard.writeText(code).then(() => setCopied(true), () => undefined)
  }

  return (
    <main>
      <div className="gate single">
        <div className="gate-form">
          {firstTime && <Journey at="code" />}
          <p className="eyebrow" style={{ marginTop: firstTime ? '1.5rem' : 0 }}>
            Shown once
          </p>
          <h1>Save your recovery code</h1>
          <p>
            This code is the only way to reset your password. Any earlier code has stopped working. Keep it somewhere safe
            and private, such as a password manager.
          </p>
          <code className="recovery">{code}</code>
          <div className="recovery-tools">
            <button type="button" className="button button-small button-ghost" onClick={copy}>
              Copy code
            </button>
            <span role="status">{copied ? 'Copied to your clipboard.' : ''}</span>
          </div>
          <button className="button wide" onClick={onDone}>
            {firstTime ? 'I’ve saved it. Name my character' : 'I’ve saved my code'}
          </button>
        </div>
      </div>
    </main>
  )
}
