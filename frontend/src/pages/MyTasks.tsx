import { useEffect, useState } from 'react'
import { ApiError, messageOf, type Api, type MyTasks as MyTasksData } from '../api/client'
import { Feedback, type Notice } from '../components/Feedback'
import { TaskList } from '../components/TaskList'
export function MyTasks({ api, name }: { api: Api; name: string }) {
  const [data, setData] = useState<MyTasksData | null>(null)
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [notice, setNotice] = useState<Notice | null>(null)
  useEffect(() => {
    let active = true
    api
      .myTasks()
      .then((result) => {
        if (active) setData(result)
      })
      .catch((error) => {
        if (active) setNotice({ kind: 'error', message: messageOf(error) })
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => {
      active = false
    }
  }, [api])
  async function refresh() {
    setLoading(true)
    setNotice(null)
    try {
      setData(await api.myTasks())
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setLoading(false)
    }
  }
  async function testPermission() {
    setBusy(true)
    setNotice(null)
    try {
      await api.createTask('Permission check', 'This request should be forbidden for staff.')
      setNotice({ kind: 'error', message: 'Unexpected result: task creation was allowed.' })
    } catch (error) {
      setNotice({
        kind: error instanceof ApiError && error.status === 403 ? 'info' : 'error',
        message:
          error instanceof ApiError && error.status === 403
            ? '403 Forbidden: Your staff account cannot create tasks. Only administrators can create tasks.'
            : messageOf(error),
      })
    } finally {
      setBusy(false)
    }
  }
  return (
    <main className="workspace">
      <div className="page-heading">
        <div>
          <span className="eyebrow">YOUR WORKSPACE</span>
          <h1>A clear view of your day.</h1>
          <p className="muted">Here’s what’s assigned to you, {name}.</p>
        </div>
        <div className="stat">
          <strong>{data?.total ?? '—'}</strong>
          <span>Assigned tasks</span>
        </div>
      </div>
      <Feedback notice={notice} />
      <section className="card">
        <div className="section-heading">
          <h2>
            My tasks <span className="count">{data?.total ?? 0}</span>
          </h2>
          <div className="inline-controls">
            {data && <span className="cache-label">cache.hit = {String(data.cache.hit)}</span>}
            <button className="secondary" disabled={loading} onClick={() => void refresh()}>
              {loading ? 'Loading…' : 'Refresh tasks'}
            </button>
          </div>
        </div>
        {loading && !data ? (
          <p role="status" className="loading">
            Loading your tasks…
          </p>
        ) : (
          data && <TaskList tasks={data.tasks} />
        )}
      </section>
      <section className="permission-note">
        <div>
          <strong>Staff permissions</strong>
          <p>You can view assigned work. Task creation is reserved for administrators.</p>
        </div>
        <button className="text-button" disabled={busy} onClick={() => void testPermission()}>
          {busy ? 'Checking…' : 'Test create permission'}
        </button>
      </section>
    </main>
  )
}
