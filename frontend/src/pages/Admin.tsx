import { useEffect, useState } from 'react'
import type { FormEvent } from 'react'
import { messageOf, type Api, type Task, type User } from '../api/client'
import { Feedback, type Notice } from '../components/Feedback'
import { TaskList } from '../components/TaskList'
export function Admin({ api }: { api: Api }) {
  const [tasks, setTasks] = useState<Task[]>([])
  const [users, setUsers] = useState<User[]>([])
  const [selected, setSelected] = useState<string[]>([])
  const [assignee, setAssignee] = useState('')
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [priority, setPriority] = useState<Task['priority']>('medium')
  const [loading, setLoading] = useState(true)
  const [busy, setBusy] = useState(false)
  const [notice, setNotice] = useState<Notice | null>(null)
  useEffect(() => {
    let active = true
    Promise.all([api.allTasks(), api.staff()])
      .then(([list, staff]) => {
        if (active) {
          setTasks(list.tasks)
          setUsers(staff.users)
          setAssignee(staff.users[0]?.id ?? '')
        }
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
  async function create(event: FormEvent) {
    event.preventDefault()
    setBusy(true)
    setNotice(null)
    try {
      const task = await api.createTask(title, description, priority)
      setTasks((previous) => [...previous, task])
      setTitle('')
      setDescription('')
      setPriority('medium')
      setNotice({ kind: 'success', message: 'Task created. Select it below to assign it.' })
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setBusy(false)
    }
  }
  async function assign() {
    setBusy(true)
    setNotice(null)
    try {
      await api.assign(selected, assignee)
      setTasks((previous) =>
        previous.map((task) =>
          selected.includes(task.id)
            ? {
                ...task,
                assigned_to: users.find((user) => user.id === assignee)?.email ?? null,
                assigned_to_id: assignee,
              }
            : task,
        ),
      )
      setNotice({ kind: 'success', message: `${selected.length} tasks assigned successfully.` })
      setSelected([])
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setBusy(false)
    }
  }
  async function refresh() {
    setLoading(true)
    setNotice(null)
    try {
      const [list, staff] = await Promise.all([api.allTasks(), api.staff()])
      setTasks(list.tasks)
      setUsers(staff.users)
      setSelected([])
      setAssignee(staff.users[0]?.id ?? '')
    } catch (error) {
      setNotice({ kind: 'error', message: messageOf(error) })
    } finally {
      setLoading(false)
    }
  }
  return (
    <main className="workspace">
      <div className="page-heading">
        <div>
          <span className="eyebrow">ADMIN WORKSPACE</span>
          <h1>Make room for progress.</h1>
          <p className="muted">Create a task, choose an owner, and keep work moving.</p>
        </div>
        <div className="stat">
          <strong>{tasks.length}</strong>
          <span>Total tasks</span>
        </div>
      </div>
      <Feedback notice={notice} />
      <div className="admin-grid">
        <section className="card create-panel">
          <h2>Create a task</h2>
          <form onSubmit={create}>
            <label>
              Task title
              <input
                required
                maxLength={200}
                value={title}
                onChange={(e) => setTitle(e.target.value)}
                placeholder="What needs to be done?"
              />
            </label>
            <label>
              Description <span className="muted">(optional)</span>
              <textarea
                maxLength={2000}
                rows={4}
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Add a little context…"
              />
            </label>
            <label>
              Priority
              <select
                value={priority}
                onChange={(e) => setPriority(e.target.value as Task['priority'])}
              >
                <option value="high">High</option>
                <option value="medium">Medium</option>
                <option value="low">Low</option>
              </select>
            </label>
            <button className="primary" disabled={busy || loading || !title.trim()}>
              {busy ? 'Saving…' : 'Create task'}
            </button>
          </form>
        </section>
        <section className="card tasks-panel">
          <div className="section-heading">
            <h2>
              All tasks <span className="count">{tasks.length}</span>
            </h2>
            <button
              className="text-button"
              disabled={loading || busy}
              onClick={() => void refresh()}
            >
              Refresh
            </button>
          </div>
          <div className="assignment-bar">
            <label>
              Assign to
              <select
                value={assignee}
                onChange={(e) => setAssignee(e.target.value)}
                disabled={busy || loading}
              >
                {!users.length && <option value="">No staff available</option>}
                {users.map((user) => (
                  <option key={user.id} value={user.id}>
                    {user.name}
                  </option>
                ))}
              </select>
            </label>
            <button
              className="secondary"
              disabled={busy || loading || !selected.length || !assignee}
              onClick={() => void assign()}
            >
              Assign selected ({selected.length})
            </button>
          </div>
          {loading ? (
            <p role="status" className="loading">
              Loading tasks…
            </p>
          ) : (
            <TaskList
              tasks={tasks}
              users={users}
              selected={selected}
              onToggle={(id) => {
                if (!busy)
                  setSelected((previous) =>
                    previous.includes(id)
                      ? previous.filter((item) => item !== id)
                      : [...previous, id],
                  )
              }}
            />
          )}
        </section>
      </div>
    </main>
  )
}
