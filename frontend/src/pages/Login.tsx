import { useState } from 'react'
import type { FormEvent } from 'react'
import { createApi, messageOf, type Challenge, type Session } from '../api/client'
import { Feedback, type Notice } from '../components/Feedback'
const api = createApi()
export function Login({ onLogin }: { onLogin: (session: Session) => void }) {
  const [email, setEmail] = useState('')
  const [password, setPassword] = useState('')
  const [code, setCode] = useState('')
  const [challenge, setChallenge] = useState<Challenge | null>(null)
  const [busy, setBusy] = useState(false)
  const [notice, setNotice] = useState<Notice | null>(null)
  async function submit(event: FormEvent) {
    event.preventDefault()
    setBusy(true)
    setNotice(null)
    try {
      if (challenge) onLogin(await api.verify(challenge.login_challenge_id, code))
      else {
        setChallenge(await api.login(email, password))
        setPassword('')
        setNotice({ kind: 'success', message: 'Code sent. Check your email to finish signing in.' })
      }
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setBusy(false)
    }
  }
  async function devAction(action: 'seed' | 'email') {
    setBusy(true)
    setNotice(null)
    try {
      if (action === 'seed') {
        await api.seed()
        setNotice({
          kind: 'success',
          message: 'Admin and James Bond are ready. Use the development credentials in the guide.',
        })
      } else if (challenge) {
        const mail = await api.email(challenge.login_challenge_id)
        setNotice({ kind: 'info', message: `Development email to ${mail.to}: ${mail.code}` })
      }
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setBusy(false)
    }
  }
  async function skipVerification() {
    if (!challenge) return
    setBusy(true)
    setNotice(null)
    try {
      onLogin(await api.skipVerification(challenge.login_challenge_id))
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setBusy(false)
    }
  }
  return (
    <main className="login-layout">
      <section className="intro">
        <span className="eyebrow">A LITTLE MORE CLARITY</span>
        <h1>
          Good work starts
          <br />
          with a clear task.
        </h1>
        <p>
          A simple space to organize responsibilities,
          <br />
          assign work, and keep your day in focus.
        </p>
        <div className="intro-note">
          <span>01 /</span> Create with purpose.
          <br />
          <span>02 /</span> Assign with clarity.
          <br />
          <span>03 /</span> Get to work.
        </div>
      </section>
      <section className="card login-card">
        <span className="eyebrow">YOUR WORKSPACE</span>
        <h2>{challenge ? 'One more step' : 'Welcome back'}</h2>
        <p className="muted">
          {challenge
            ? 'Enter the six-digit email code. It expires in five minutes.'
            : 'Sign in to see what’s next.'}
        </p>
        <Feedback notice={notice} />
        <form onSubmit={submit}>
          {challenge ? (
            <label>
              Verification code
              <input
                name="code"
                inputMode="numeric"
                autoComplete="one-time-code"
                pattern="[0-9]{6}"
                maxLength={6}
                required
                value={code}
                onChange={(e) => setCode(e.target.value)}
                autoFocus
              />
            </label>
          ) : (
            <>
              <label>
                Email address
                <input
                  name="email"
                  type="email"
                  autoComplete="username"
                  maxLength={254}
                  required
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                />
              </label>
              <label>
                Password
                <input
                  name="password"
                  type="password"
                  autoComplete="current-password"
                  maxLength={1024}
                  required
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                />
              </label>
            </>
          )}
          <button disabled={busy} className="primary" type="submit">
            {busy ? 'Please wait…' : challenge ? 'Verify and sign in' : 'Continue'}
          </button>
        </form>
        {challenge && (
          <button
            className="text-button"
            disabled={busy}
            onClick={() => {
              setChallenge(null)
              setCode('')
              setNotice(null)
            }}
          >
            Start again
          </button>
        )}
        {import.meta.env.DEV && (
          <div className="dev-tools">
            <span className="eyebrow">LOCAL DEVELOPMENT</span>
            <button
              className="secondary"
              disabled={busy}
              onClick={() => void devAction(challenge ? 'email' : 'seed')}
            >
              {challenge ? 'View development email' : 'Create demo users'}
            </button>
            {challenge && (
              <button
                className="text-button"
                type="button"
                disabled={busy}
                onClick={() => void skipVerification()}
              >
                Skip verification for now
              </button>
            )}
            <a href="/docs/" target="_blank" rel="noreferrer">
              Setup guide and demo credentials
            </a>
          </div>
        )}
      </section>
    </main>
  )
}
