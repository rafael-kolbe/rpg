import { expect, test, type Page } from '@playwright/test'

/** Signs a new account up; ends on the mode choice. */
async function signUp(page: Page) {
  const username = `camp${Date.now().toString(36)}${Math.floor(Math.random() * 1e4)}`.slice(0, 20)
  await page.goto('/signup')
  await page.getByTestId('account-username').fill(username)
  await page.getByTestId('account-password-new').fill('campaign1')
  await page.getByTestId('account-password-confirm').fill('campaign1')
  await page.getByTestId('account-submit').click()
  await page.getByTestId('recovery-key-saved').check()
  await page.getByTestId('recovery-key-continue').click()
}

test('a new player starts the Campaign, walks and talks, and the game is saved', async ({
  page,
}) => {
  await signUp(page)
  const modes = page.getByTestId('mode-select')
  await expect(modes.getByRole('button', { name: /Multiplayer/ })).toBeDisabled()
  await modes.getByRole('button', { name: /Campaign/ }).click()

  // The farewell at home, line by line.
  const dialogue = page.getByTestId('dialogue')
  await expect(dialogue).toContainText('Brookhollow')
  while (await dialogue.isVisible()) {
    const line = await dialogue.textContent()
    await page.keyboard.press('Enter')
    // The next line, or no dialogue at all.
    await expect
      .poll(async () => ((await dialogue.isVisible()) ? await dialogue.textContent() : null))
      .not.toBe(line)
  }
  await expect(page.getByTestId('objective')).toContainText('north road')

  // L looks around anywhere, even at home: Tauryen's thoughts there, in
  // order, then the window closes.
  await page.keyboard.press('l')
  await expect(page.getByTestId('notice-thought')).toContainText('smaller')
  await page.keyboard.press('Enter')
  await expect(page.getByTestId('notice-thought')).toContainText('Jory')
  await page.keyboard.press('Enter')
  await expect(page.getByTestId('notice-thought')).toHaveCount(0)

  // Jory waits at the well square, east of home. Tab lists every place one
  // step away; the one under the cursor lights up on the map.
  await page.keyboard.press('Tab')
  const moves = page.getByTestId('move-list')
  await expect(moves).toBeVisible()
  await expect(page.locator('.map-node--aimed')).toHaveCount(1)
  const cursor = moves.getByRole('button', { name: /▶/ })
  for (let step = 0; step < 8 && !((await cursor.textContent()) ?? '').includes('→'); step++) {
    await page.keyboard.press('ArrowRight')
  }
  await expect(cursor).toContainText('→')
  await page.keyboard.press('Enter')
  await expect(page.getByTestId('interact')).toContainText('Jory')
  // Each place says what is there, under the map.
  await expect(page.getByTestId('place-description')).toContainText('well square')
  await page.getByTestId('interact').click()
  await expect(dialogue).toContainText('north road')

  // Saved on the server: a reload continues at the square, scene over.
  await page.reload()
  await expect(modes.getByRole('button', { name: /Continue/ })).toBeVisible()
  await modes.getByRole('button', { name: /Campaign/ }).click()
  await expect(page.getByTestId('interact')).toContainText('Jory')

  // The player's wiki: no monster fought yet, the battle rules already there.
  await page.goto('/wiki')
  await expect(page.getByTestId('wiki-nav-monsters')).toBeVisible()
  await expect(page.locator('[data-testid^="wiki-monster-"]')).toHaveCount(0)
  await page.getByTestId('wiki-nav-statuses').click()
  await expect(page.getByTestId('wiki-status-poison')).toBeVisible()
})

test('opening the game in a second tab closes the first one', async ({ page, context }) => {
  await signUp(page)
  await page
    .getByTestId('mode-select')
    .getByRole('button', { name: /Campaign/ })
    .click()
  await expect(page.getByTestId('dialogue')).toBeVisible()

  const second = await context.newPage()
  await second.goto('/play')
  await second
    .getByTestId('mode-select')
    .getByRole('button', { name: /Campaign/ })
    .click()
  await expect(second.getByTestId('dialogue')).toBeVisible()

  await expect(page.getByTestId('game-closed')).toContainText('another tab')
  await expect(second.getByTestId('game-closed')).toHaveCount(0)
})
