import { test, expect, type Page } from '@playwright/test'
async function signIn(page: Page, email: string, password: string) {
  await page.getByLabel('Email address').fill(email)
  await page.getByLabel('Password', { exact: true }).fill(password)
  const loginResponse = page.waitForResponse((response) => response.url().endsWith('/auth/login'))
  await page.getByRole('button', { name: 'Continue', exact: true }).click()
  const challenge = await (await loginResponse).json()
  expect(challenge.login_challenge_id).toBeTruthy()
  expect(challenge.access_token).toBeUndefined()
  await page.getByRole('button', { name: 'View development email' }).click()
  const mail = await page
    .getByRole('status')
    .filter({ hasText: 'Development email to' })
    .innerText()
  const code = mail.match(/: (\d{6})$/)?.[1]
  expect(code).toBeTruthy()
  await page.getByLabel('Verification code').fill(code!)
  await page.getByRole('button', { name: 'Verify and sign in' }).click()
}
test('complete assessment through the React UI and Rust API', async ({ page }, testInfo) => {
  const errors: string[] = []
  page.on('pageerror', (error) => errors.push(error.message))
  await page.goto('/')
  await page.screenshot({ path: testInfo.outputPath('login.png'), fullPage: true })
  const seeded = page.waitForResponse((response) => response.url().endsWith('/seed/users'))
  await page.getByRole('button', { name: 'Create demo users' }).click()
  expect((await seeded).status()).toBe(200)
  await expect(page.getByRole('status')).toContainText('Admin and James Bond are ready')
  await signIn(page, 'admin@example.com', 'AdminDemo!2026')
  await expect(page.getByRole('heading', { name: 'Make room for progress.' })).toBeVisible()
  for (let index = 1; index <= 5; index++) {
    await page.getByLabel('Task title').fill(`Assessment task ${index}`)
    await page.getByLabel('Description').fill(`Task ${index} created through the Rust API.`)
    await page
      .getByLabel('Priority')
      .selectOption(['high', 'medium', 'low', 'medium', 'low'][index - 1])
    await page.getByRole('button', { name: 'Create task', exact: true }).click()
    await expect(
      page.getByRole('heading', { name: `Assessment task ${index}`, exact: true }),
    ).toBeVisible()
  }
  await expect(page.locator('.task-list li')).toHaveCount(5)
  for (let index = 1; index <= 3; index++)
    await page.getByRole('checkbox', { name: `Select Assessment task ${index}` }).check()
  await page.getByRole('button', { name: 'Assign selected (3)' }).click()
  await expect(page.getByRole('status')).toContainText('3 tasks assigned successfully')
  await page.screenshot({ path: testInfo.outputPath('admin.png'), fullPage: true })
  await page.getByRole('button', { name: 'Sign out' }).click()
  await signIn(page, 'jamesbond@example.com', 'BondDemo!2026')
  await expect(page.locator('.task-list li')).toHaveCount(3)
  await expect(page.getByText('cache.hit = false', { exact: true })).toBeVisible()
  const forbidden = page.waitForResponse(
    (response) => response.url().endsWith('/tasks') && response.request().method() === 'POST',
  )
  await page.getByRole('button', { name: 'Test create permission' }).click()
  expect((await forbidden).status()).toBe(403)
  await expect(page.getByRole('status')).toContainText('403 Forbidden')
  await page.getByRole('button', { name: 'Refresh tasks' }).click()
  await expect(page.getByText('cache.hit = true', { exact: true })).toBeVisible()
  await expect(page.locator('.task-list li')).toHaveCount(3)
  await page.screenshot({ path: testInfo.outputPath('staff.png'), fullPage: true })
  await page.setViewportSize({ width: 390, height: 844 })
  await expect(page.getByRole('heading', { name: 'My tasks 3' })).toBeVisible()
  expect(await page.evaluate(() => document.documentElement.scrollWidth <= window.innerWidth)).toBe(
    true,
  )
  await page.screenshot({ path: testInfo.outputPath('staff-mobile.png'), fullPage: true })
  expect(errors).toEqual([])
  await page.reload()
  await expect(page.getByRole('heading', { name: 'Welcome back' })).toBeVisible()
  await page.getByLabel('Email address').fill('admin@example.com')
  await page.getByLabel('Password', { exact: true }).fill('AdminDemo!2026')
  await page.getByRole('button', { name: 'Continue', exact: true }).click()
  await page.getByRole('button', { name: 'Skip verification for now' }).click()
  await expect(page.getByRole('heading', { name: 'Make room for progress.' })).toBeVisible()
  await page.getByRole('button', { name: 'Sign out' }).click()
  await page.setViewportSize({ width: 1440, height: 1000 })
  const guide = await page.goto('/docs/')
  expect(guide?.status()).toBe(200)
  await expect(
    page.getByRole('heading', { name: 'Simple to use. Built to be understood.' }),
  ).toBeVisible()
  await page.screenshot({ path: testInfo.outputPath('guide.png') })
  const contract = await page.request.get('/docs/openapi.json')
  expect((await contract.json()).openapi).toBe('3.1.0')
})
