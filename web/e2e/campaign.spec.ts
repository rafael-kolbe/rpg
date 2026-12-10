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
  // The village's own music starts with the game.
  const music = page.waitForRequest((request) =>
    request.url().endsWith('/music/wheatfield-dawn.ogg'),
  )
  await modes.getByRole('button', { name: /Campaign/ }).click()
  await music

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

  // One Menu button: the party on the left, the commands on the right.
  await page.getByTestId('open-menu').click()
  await expect(page.getByTestId('menu-party')).toContainText('Tauryen')
  // Skills: Tauryen's Mastery level and points and his Heavy Strike (a party
  // of one skips choosing the hero).
  await page.getByTestId('menu-commands-skills').click()
  // Fluent wraps each number in isolation marks.
  await expect(page.getByTestId('skill-points')).toContainText(/Mastery\W*1\W/)
  await expect(page.getByTestId('skill-cell-heavy-strike')).toContainText('1/5')
  // Takedown's prerequisites light up in the tree, with the level asked.
  await page.getByTestId('skill-cell-takedown').click()
  await page.getByTestId('skill-show-needs').click()
  await expect(page.getByTestId('skill-cell-heavy-strike')).toContainText(/Lv\W*2/)
  // The cursor walks to a prerequisite while they stay lit; only L leaves.
  await page.keyboard.press('Escape')
  await expect(page.getByTestId('skill-cell-heavy-strike')).toContainText(/Lv\W*2/)
  await page.keyboard.press('l')
  await expect(page.getByTestId('skill-cell-heavy-strike')).toContainText('1/5')
  await page.keyboard.press('Escape')
  // Equip: the piece in the slot under the cursor is described; choosing
  // a slot lists what fits, with the numbers compared.
  await page.getByTestId('menu-commands-equip').click()
  await expect(page.getByTestId('equip-worn')).toContainText('Worn by')
  await page.getByTestId('equip-slots-right_hand').click()
  await expect(page.getByTestId('equip-compare')).toBeVisible()
  await page.keyboard.press('Escape')
  await page.keyboard.press('Escape')
  // Status: all the worn gear does, the weapon's damage by size first.
  await page.getByTestId('menu-commands-status').click()
  await expect(page.getByTestId('status-gear-effects')).toContainText('Base hit')
  await page.keyboard.press('Escape')
  // World map: a square per place above ground; only Brookhollow is known.
  await page.getByTestId('menu-commands-world').click()
  await expect(page.getByTestId('world-map-brookhollow')).toContainText('Brookhollow')
  await page.keyboard.press('Escape')
  // Items: the light potions Tauryen starts with.
  await page.getByTestId('menu-commands-items').click()
  await expect(page.getByTestId('items-items')).toContainText('Light Health Potion')
  // The item under the cursor is described below the list.
  await expect(page.getByTestId('item-about')).toContainText('Restores')
  await page.getByTestId('items-tab-equipment').click()
  await page.getByTestId('items-tab-items').click()
  await page.keyboard.press('Escape')
  // Config: the music's volume is kept in the browser. Credits names the
  // icons' and the instruments' authors; Esc steps back one screen.
  await page.getByTestId('menu-commands-config').click()
  await page.getByTestId('volume-music').selectOption('25')
  await expect.poll(() => page.evaluate(() => localStorage.getItem('rpg.musicVolume'))).toBe('25')
  await page.getByTestId('config-credits').click()
  await expect(page.getByTestId('credit-game-icons')).toContainText('game-icons.net')
  await expect(page.getByTestId('credit-generaluser-gs')).toContainText('S. Christian Collins')
  await page.keyboard.press('Escape')
  await expect(page.getByTestId('config-screen')).toBeVisible()
  await page.keyboard.press('Escape')
  await page.keyboard.press('Escape')
  await expect(page.getByTestId('game-menu')).toHaveCount(0)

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
  // Places: only the village, its minimap and the points stood on.
  await page.goto('/wiki/instances/brookhollow')
  await expect(page.getByTestId('wiki-minimap')).toBeVisible()
  await expect(page.getByTestId('wiki-node-square')).toBeVisible()
  await expect(page.getByTestId('wiki-node-mill')).toHaveCount(0)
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
