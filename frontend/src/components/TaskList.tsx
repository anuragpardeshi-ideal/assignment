import type { Task, User } from '../api/client'
export function TaskList({
  tasks,
  users = [],
  selected,
  onToggle,
}: {
  tasks: Task[]
  users?: User[]
  selected?: string[]
  onToggle?: (id: string) => void
}) {
  if (!tasks.length)
    return (
      <div className="empty">
        <span className="empty-icon">☷</span>
        <h3>No tasks here yet</h3>
        <p>
          {onToggle
            ? 'Create your first task to get started.'
            : 'Your assigned work will appear here.'}
        </p>
      </div>
    )
  return (
    <ul className="task-list">
      {tasks.map((task) => (
        <li key={task.id} className={selected?.includes(task.id) ? 'selected' : ''}>
          {onToggle && (
            <input
              type="checkbox"
              aria-label={`Select ${task.title}`}
              checked={selected?.includes(task.id) ?? false}
              onChange={() => onToggle(task.id)}
            />
          )}
          <div className="task-content">
            <h3>{task.title}</h3>
            <span className="task-meta">
              {task.status.replace('_', ' ')} · {task.priority} priority
            </span>
            {task.description && <p>{task.description}</p>}
            <span className="task-meta">
              Created {new Date(task.created_at * 1000).toLocaleDateString()}
            </span>
          </div>
          <span className={`badge ${task.assigned_to ? 'assigned' : ''}`}>
            {task.assigned_to
              ? (users.find((u) => u.id === task.assigned_to_id)?.name ?? 'Assigned to you')
              : 'Unassigned'}
          </span>
        </li>
      ))}
    </ul>
  )
}
