export type User = {
  id: string
  name: string
  full_name: string
  email: string
  role: 'admin' | 'staff'
  created_at: number
  updated_at: number
}
export type Task = {
  id: string
  title: string
  description: string
  created_by: string
  created_by_id: string
  assigned_to: string | null
  assigned_to_id: string | null
  status: 'todo' | 'in_progress' | 'done'
  priority: 'high' | 'medium' | 'low'
  created_at: number
  updated_at: number
}
export type Session = { access_token: string; user: User; expires_in: number; token_type: string }
export type Challenge = { login_challenge_id: string; expires_in: number }
export type MyTasks = {
  user: { email: string; role: 'admin' | 'staff' }
  summary: { total_assigned_tasks: number }
  tasks: Task[]
  total: number
  cache: { hit: boolean }
}
export class ApiError extends Error {
  constructor(
    public status: number,
    public code: string,
    message: string,
  ) {
    super(message)
  }
}
export function createApi(token?: string, onUnauthorized?: () => void) {
  async function request<T>(path: string, body?: unknown): Promise<T> {
    let response: Response
    try {
      response = await fetch(`/api${path}`, {
        method: body === undefined ? 'GET' : 'POST',
        headers: {
          ...(body !== undefined ? { 'Content-Type': 'application/json' } : {}),
          ...(token ? { Authorization: `Bearer ${token}` } : {}),
        },
        ...(body !== undefined ? { body: JSON.stringify(body) } : {}),
        cache: 'no-store',
        signal: AbortSignal.timeout(35000),
      })
    } catch {
      throw new ApiError(0, 'NETWORK_ERROR', 'Cannot reach the server. Please try again.')
    }
    const data = await response.json().catch(() => null)
    if (!response.ok) {
      if (response.status === 401 && token) onUnauthorized?.()
      throw new ApiError(
        response.status,
        data?.error?.code ?? 'REQUEST_FAILED',
        data?.error?.message ?? `Request failed (${response.status}).`,
      )
    }
    return data as T
  }
  return {
    seed: () => request<{ users: User[] }>('/seed/users', {}),
    login: (email: string, password: string) =>
      request<Challenge>('/auth/login', { email, password }),
    verify: (login_challenge_id: string, code: string) =>
      request<Session>('/auth/verify-2fa', { login_challenge_id, code }),
    skipVerification: (login_challenge_id: string) =>
      request<Session>('/dev/auth/skip-2fa', { login_challenge_id }),
    email: (id: string) =>
      request<{ code: string; to: string }>(
        `/dev/email-logs/latest?login_challenge_id=${encodeURIComponent(id)}`,
      ),
    allTasks: () => request<{ tasks: Task[] }>('/tasks'),
    staff: () => request<{ users: User[] }>('/users?role=staff'),
    createTask: (title: string, description: string, priority: Task['priority'] = 'medium') =>
      request<Task>('/tasks', { title, description, priority }),
    assign: (task_ids: string[], assignee_id: string) =>
      request<{ message: string }>('/tasks/assign', { task_ids, assignee_id }),
    myTasks: () => request<MyTasks>('/tasks/view-my-tasks'),
  }
}
export type Api = ReturnType<typeof createApi>
export function messageOf(error: unknown) {
  return error instanceof Error ? error.message : 'Something went wrong. Please try again.'
}
