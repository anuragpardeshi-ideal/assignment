import { useCallback, useMemo, useState } from 'react'
import { createApi, type Session } from './api/client'
import { Login } from './pages/Login'
import { Admin } from './pages/Admin'
import { MyTasks } from './pages/MyTasks'
export default function App() {
  const [session, setSession] = useState<Session | null>(null)
  const [expired, setExpired] = useState(false)
  const unauthorized = useCallback(() => {
    setSession(null)
    setExpired(true)
  }, [])
  const api = useMemo(
    () => createApi(session?.access_token, unauthorized),
    [session?.access_token, unauthorized],
  )
  return (
    <>
      <header className="topbar">
        <a href="/" className="brand">
          <span className="brand-mark">t.</span>taskflow
          <span className="brand-sub">WORK, CLEARLY ASSIGNED</span>
        </a>
        <nav>
          <a href="/docs/" target="_blank" rel="noreferrer">
            Project guide
          </a>
          {session && (
            <>
              <span className="identity">
                {session.user.name}
                <span className="badge">{session.user.role}</span>
              </span>
              <button
                className="secondary"
                onClick={() => {
                  setSession(null)
                  setExpired(false)
                }}
              >
                Sign out
              </button>
            </>
          )}
        </nav>
      </header>
      {!session ? (
        <>
          {expired && (
            <div className="session-notice" role="alert">
              Your session has expired. Please sign in again.
            </div>
          )}
          <Login
            onLogin={(value) => {
              setExpired(false)
              setSession(value)
            }}
          />
        </>
      ) : session.user.role === 'admin' ? (
        <Admin api={api} />
      ) : (
        <MyTasks api={api} name={session.user.name} />
      )}
      <footer>
        Taskflow <span>Small steps. Clear ownership.</span>
      </footer>
    </>
  )
}
