import { render, screen } from '@testing-library/react'
import userEvent from '@testing-library/user-event'
import { describe, it, expect, vi } from 'vitest'
import { Login } from '../src/pages/Login'
import { MyTasks } from '../src/pages/MyTasks'
import { createApi } from '../src/api/client'
import { TaskList } from '../src/components/TaskList'
const json = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status })
describe('screens', () => {
  it('requires the email code before completing login', async () => {
    const user = userEvent.setup(),
      onLogin = vi.fn()
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(json({ login_challenge_id: 'challenge', expires_in: 300 }))
        .mockResolvedValueOnce(
          json({ access_token: 'token', user: { name: 'Admin', role: 'admin' } }),
        ),
    )
    render(<Login onLogin={onLogin} />)
    await user.type(screen.getByLabelText('Email address'), 'admin@example.com')
    await user.type(screen.getByLabelText('Password'), 'AdminDemo!2026')
    await user.click(screen.getByRole('button', { name: 'Continue' }))
    expect(await screen.findByLabelText('Verification code')).toBeInTheDocument()
    expect(onLogin).not.toHaveBeenCalled()
    await user.type(screen.getByLabelText('Verification code'), '123456')
    await user.click(screen.getByRole('button', { name: 'Verify and sign in' }))
    expect(onLogin).toHaveBeenCalledWith(expect.objectContaining({ access_token: 'token' }))
  })
  it('can skip verification in local development after password login', async () => {
    const user = userEvent.setup()
    const onLogin = vi.fn()
    const fetch = vi
      .fn()
      .mockResolvedValueOnce(json({ login_challenge_id: 'challenge', expires_in: 300 }))
      .mockResolvedValueOnce(
        json({ access_token: 'dev-token', user: { name: 'Admin', role: 'admin' } }),
      )
    vi.stubGlobal('fetch', fetch)
    render(<Login onLogin={onLogin} />)
    await user.type(screen.getByLabelText('Email address'), 'admin@example.com')
    await user.type(screen.getByLabelText('Password'), 'AdminDemo!2026')
    await user.click(screen.getByRole('button', { name: 'Continue' }))
    await user.click(await screen.findByRole('button', { name: 'Skip verification for now' }))
    expect(fetch).toHaveBeenLastCalledWith(
      '/api/dev/auth/skip-2fa',
      expect.objectContaining({
        method: 'POST',
        body: JSON.stringify({ login_challenge_id: 'challenge' }),
      }),
    )
    expect(onLogin).toHaveBeenCalledWith(expect.objectContaining({ access_token: 'dev-token' }))
  })
  it('shows empty, cached and server-denied states', async () => {
    const user = userEvent.setup()
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(json({ tasks: [], total: 0, cache: { hit: false } }))
        .mockResolvedValueOnce(json({ tasks: [], total: 0, cache: { hit: true } }))
        .mockResolvedValueOnce(json({ error: { code: 'FORBIDDEN', message: 'Admin only' } }, 403)),
    )
    render(<MyTasks api={createApi('staff')} name="James Bond" />)
    expect(await screen.findByText('No tasks here yet')).toBeInTheDocument()
    await user.click(screen.getByRole('button', { name: 'Refresh tasks' }))
    expect(await screen.findByText('cache.hit = true')).toBeInTheDocument()
    await user.click(screen.getByRole('button', { name: 'Test create permission' }))
    expect(
      await screen.findByText(/403 Forbidden: Your staff account cannot create tasks/),
    ).toBeInTheDocument()
  })
  it('renders task text safely rather than interpreting HTML', () => {
    const { container } = render(
      <TaskList
        tasks={[
          {
            id: '1',
            title: '<script>alert(1)</script>',
            description: '',
            created_by: '1',
            created_by_id: '1',
            assigned_to: null,
            assigned_to_id: null,
            status: 'todo',
            priority: 'medium',
            created_at: 0,
            updated_at: 0,
          },
        ]}
      />,
    )
    expect(screen.getByText('<script>alert(1)</script>')).toBeInTheDocument()
    expect(container.querySelector('script')).toBeNull()
  })
})
