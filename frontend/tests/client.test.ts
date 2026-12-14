import { describe, it, expect, vi } from 'vitest'
import { createApi, ApiError } from '../src/api/client'
describe('API client', () => {
  it('sends JWT authorization and JSON contracts', async () => {
    const fetch = vi
      .fn()
      .mockResolvedValue(new Response(JSON.stringify({ id: 'task' }), { status: 201 }))
    vi.stubGlobal('fetch', fetch)
    await createApi('access-token').createTask('Test', 'Description')
    expect(fetch).toHaveBeenCalledWith(
      '/api/tasks',
      expect.objectContaining({
        method: 'POST',
        headers: { 'Content-Type': 'application/json', Authorization: 'Bearer access-token' },
        body: JSON.stringify({ title: 'Test', description: 'Description', priority: 'medium' }),
      }),
    )
  })
  it('clears expired sessions but preserves forbidden responses', async () => {
    const expired = vi.fn()
    vi.stubGlobal(
      'fetch',
      vi
        .fn()
        .mockResolvedValueOnce(
          new Response(JSON.stringify({ error: { code: 'FORBIDDEN', message: 'Admin only' } }), {
            status: 403,
          }),
        )
        .mockResolvedValueOnce(new Response('{}', { status: 401 })),
    )
    const api = createApi('token', expired)
    await expect(api.myTasks()).rejects.toMatchObject({ status: 403, message: 'Admin only' })
    expect(expired).not.toHaveBeenCalled()
    await expect(api.myTasks()).rejects.toBeInstanceOf(ApiError)
    expect(expired).toHaveBeenCalledOnce()
  })
  it('handles network failure with useful feedback', async () => {
    vi.stubGlobal('fetch', vi.fn().mockRejectedValue(new TypeError('offline')))
    await expect(createApi().login('email', 'password')).rejects.toMatchObject({
      code: 'NETWORK_ERROR',
    })
  })
})
