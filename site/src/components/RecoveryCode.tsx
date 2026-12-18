export function RecoveryCode({ code, onDone }: { code: string; onDone: () => void }) {
  return (
    <div className="card auth-card">
      <p className="eyebrow">Important</p>
      <h1>Save your recovery code</h1>
      <p>
        This code is the only way to reset your password. It is shown once, and any previous code has stopped working. Keep
        it somewhere safe and private.
      </p>
      <code className="recovery">{code}</code>
      <button className="button wide" onClick={onDone}>
        I’ve saved my code
      </button>
    </div>
  )
}
