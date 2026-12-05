import { expect, test } from '@playwright/test'

// battle-basic: party #0-#2 (warrior, mage, cleric), enemies #3-#5. Wait is
// the sandbox default: time stands still until every hero has a command.
const SCENARIO = '/sandbox/battle-basic'

test('the player attacks an enemy and sees the result over its avatar', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42&time=active`)

  const attack = page.getByTestId('command-menu').getByRole('button', { name: 'Attack' })
  await expect(attack).toBeEnabled({ timeout: 15_000 })
  await attack.click()
  await page.getByTestId('combatant-3').click()

  // Damage number or "Miss": either way the hit was resolved on that enemy,
  // once the hero's gauge filled.
  await expect(page.getByTestId('combatant-3').getByTestId('popup')).toBeVisible({
    timeout: 15_000,
  })
})

test('the player commands every hero with the keyboard alone', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42`)

  const attack = page.getByTestId('command-menu').getByRole('button', { name: 'Attack' })
  await expect(attack).toBeEnabled({ timeout: 15_000 })
  // The cursor starts on Attack, then on the first living enemy; the menu
  // then moves on to the next hero. Time stands still until all three chose.
  const menu = page.getByTestId('command-menu')
  for (const hero of [0, 1, 2]) {
    await expect(page.getByTestId(`combatant-${hero}`)).toHaveClass(/combatant--choosing/)
    await expect(menu.getByRole('button', { name: '▶ Attack' })).toBeVisible()
    await page.keyboard.press('Enter')
    await expect(page.getByTestId('combatant-3')).toHaveClass(/combatant--cursor/)
    await page.keyboard.press('Enter')
  }

  await expect(page.getByTestId('command-menu')).toContainText('Every hero has an action')
  await expect(page.getByTestId('combatant-3').getByTestId('popup')).toBeVisible({
    timeout: 15_000,
  })
})

test('a hero whose gauge fills waits while another is being commanded', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42&time=active`)
  const attack = page.getByTestId('command-menu').getByRole('button', { name: 'Attack' })
  await expect(attack).toBeEnabled({ timeout: 15_000 })
  const warrior = page.getByTestId('combatant-0')
  const mage = page.getByTestId('combatant-1')
  await expect(warrior).toHaveClass(/combatant--choosing/)
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  await expect(mage).toHaveClass(/combatant--choosing/)

  // The warrior acts at once and is ready for a new command: the menu stays
  // with the mage all the same.
  await page.getByTestId('fill-gauge-0').click()
  await expect(warrior.getByTestId('intent')).toHaveCount(0)
  await expect(page.getByTestId('combatant-3').getByTestId('popup')).toBeVisible()
  await expect(mage).toHaveClass(/combatant--choosing/)
  await expect(warrior).not.toHaveClass(/combatant--choosing/)
})

test('T switches the battle time between Active and Wait', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42`)
  const mode = page.getByTestId('debug-panel').getByTestId('time-mode')
  await expect(mode).toHaveValue('wait')
  await expect(page.getByTestId('combatant-3')).toBeVisible()

  await page.keyboard.press('t')
  await expect(mode).toHaveValue('active')
  await page.keyboard.press('t')
  await expect(mode).toHaveValue('wait')
})

test('C takes back a command before the gauge fills', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42`)
  const hero = page.getByTestId('combatant-0')
  await expect(
    page.getByTestId('command-menu').getByRole('button', { name: 'Attack' }),
  ).toBeEnabled({
    timeout: 15_000,
  })
  await expect(hero).toHaveClass(/combatant--choosing/)
  await page.keyboard.press('Enter')
  await page.keyboard.press('Enter')
  await expect(hero.getByTestId('intent')).toHaveText('Attack')

  await page.keyboard.press('c')
  await expect(page.getByTestId('withdraw-prompt')).toContainText('Attack')
  await page.keyboard.press('c')

  await expect(hero.getByTestId('intent')).toHaveCount(0)
  await expect(page.getByTestId('withdraw-prompt')).toHaveCount(0)
})

test('the setup screen puts a chosen party against chosen monsters', async ({ page }) => {
  await page.goto('/sandbox?seed=7')

  // Aldren (first of the list) and one monster come checked; Tauryen joins.
  await page.getByTestId('setup-hero-tauryen').check()
  await page.getByTestId('setup-level-tauryen').selectOption('5')
  await page.getByTestId('setup-monster').selectOption('goblin')
  await page.getByTestId('setup-add-monster').click()
  await page.getByTestId('setup-start').click()

  await expect(page.getByTestId('combatant-0')).toHaveAccessibleName('Aldren')
  await expect(page.getByTestId('ambush')).toHaveCount(0)
  await expect(page.getByTestId('combatant-1')).toHaveAccessibleName('Tauryen')
  await expect(page.getByTestId('combatant-3')).toHaveAccessibleName('Goblin')
  await page.getByTestId('setup-again').click()
  await expect(page.getByTestId('setup-hero-tauryen')).toBeChecked()
})

test('M switches the action memory and the browser keeps the choice', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42`)
  const toggle = page.getByTestId('action-memory')
  await expect(toggle).toHaveAttribute('aria-pressed', 'false')
  // The keys answer once the battle is on screen.
  await expect(page.getByTestId('combatant-3')).toBeVisible()

  await page.keyboard.press('m')
  await expect(toggle).toHaveAttribute('aria-pressed', 'true')
  await page.reload()

  await expect(page.getByTestId('action-memory')).toHaveAttribute('aria-pressed', 'true')
})

test('auto-battle plays the scenario to victory', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42&auto=1&speed=800`)

  await expect(page.getByTestId('outcome')).toContainText('Victory', { timeout: 30_000 })
})

test('the interface switches to Portuguese', async ({ page }) => {
  await page.goto(`${SCENARIO}?seed=42`)

  await page.getByTestId('language').selectOption('pt-BR')

  await expect(
    page.getByTestId('debug-panel').getByRole('button', { name: 'Pausar' }),
  ).toBeVisible()
  await expect(page.getByTestId('combatant-3')).toHaveAccessibleName('Lobo da Floresta')
})

test('an ambush is announced as the battle starts', async ({ page }) => {
  await page.goto('/sandbox?seed=7')
  await page.getByTestId('setup-opening').selectOption('enemy_ambush')
  await page.getByTestId('setup-start').click()

  await expect(page.getByTestId('ambush')).toContainText('Ambush!')
})

test('the wiki lists the monsters as the content has them', async ({ page }) => {
  await page.goto('/sandbox/wiki')

  await expect(page.getByTestId('wiki-monster-silver-harpy')).toContainText('Silver Harpy')
  await page.getByTestId('wiki-filter').fill('goblin')
  await expect(page.getByTestId('wiki-monster-silver-harpy')).toHaveCount(0)
  await page.getByTestId('wiki-nav-actions').click()
  await expect(page.getByTestId('wiki-action-heavy-strike')).toBeVisible()
  // Abilities are technics and spells: no plain attack, no item.
  await expect(page.getByTestId('wiki-action-attack')).toHaveCount(0)

  // Each monster has its own page: its data, and what each element does.
  await page.goto('/sandbox/wiki')
  await page.getByRole('link', { name: 'Silver Harpy' }).click()
  await expect(page.getByTestId('wiki-infobox')).toContainText('Wind')
  await expect(page.getByTestId('wiki-damage-taken')).toContainText('Immune')
  // Fire beats Wind: 200% against its level 2.
  await expect(page.getByTestId('wiki-damage-taken')).toContainText('200%')

  // The search looks through every section.
  await page.getByTestId('wiki-search').fill('potion')
  await page.getByTestId('wiki-search').press('Enter')
  await expect(page.getByTestId('wiki-results')).toContainText('Strong Health Potion')

  // Loot has its own list: what a shop pays, who leaves it.
  await page.getByTestId('wiki-nav-loot').click()
  await expect(page.getByTestId('wiki-loot-goblin-ear')).toContainText('Goblin')
})

test('the equipment list splits into tabs by slot, and a long page leads back to the top', async ({
  page,
}) => {
  await page.goto('/sandbox/wiki/equipment')
  await expect(page.getByTestId('wiki-equipment-ash-bow')).toBeVisible()
  await expect(page.getByTestId('wiki-equipment-cotton-trousers')).toBeVisible()

  await page.getByTestId('wiki-equipment-tab-legs').click()
  await expect(page).toHaveURL(/\?slot=legs$/)
  await expect(page.getByTestId('wiki-equipment-cotton-trousers')).toBeVisible()
  await expect(page.getByTestId('wiki-equipment-ash-bow')).toHaveCount(0)

  await expect(page.getByTestId('wiki-back-to-top')).toHaveCount(0)
  await page.mouse.wheel(0, 3000)
  await page.getByTestId('wiki-back-to-top').click()
  await expect.poll(() => page.evaluate('window.scrollY')).toBe(0)
})

test('every battle rule shows in the wiki, and a player’s own wiki asks for a login', async ({
  page,
}) => {
  await page.goto('/sandbox/wiki/statuses')
  await expect(page.getByTestId('wiki-status-paralyze')).toContainText('Paralysis')
  await page.getByTestId('wiki-nav-elements').click()
  await expect(page.getByTestId('wiki-elements')).toContainText('Water')
  await expect(page.getByTestId('wiki-chart')).toContainText('Immune')
  // A dense (level 4) element softens its weakness to 150%.
  await expect(page.getByTestId('wiki-chart')).toContainText('200%')
  await page.getByTestId('wiki-level-4').click()
  await expect(page.getByTestId('wiki-chart')).not.toContainText('200%')
  await expect(page.getByTestId('wiki-chart')).toContainText('150%')

  // Places: every point of an instance, with what is there.
  await page.getByTestId('wiki-nav-instances').click()
  await page.getByTestId('wiki-instance-burrowood').getByRole('link').click()
  await expect(page.getByTestId('wiki-node-camp')).toContainText('Goblin')
  await expect(page.getByTestId('wiki-node-hollow')).toContainText('Chest')

  await page.goto('/wiki')
  await expect(page.getByTestId('wiki-login')).toBeVisible()
})

test("the wiki calculator shows a build's blow step by step, back and against all", async ({
  page,
}) => {
  await page.goto('/sandbox/wiki/calculator')
  await page.getByTestId('calc-class').selectOption('warrior')
  await page.getByTestId('calc-gear-right_hand').selectOption('steel-greatsword')
  await page.getByTestId('calc-monster').selectOption('river-crocodile')
  await expect(page.getByTestId('calc-step-damage')).toBeVisible()
  await expect(page.getByTestId('calc-step-hit')).toBeVisible()
  await expect(page.locator('[data-testid^="calc-taken-"]').first()).toBeVisible()
  await expect(page.getByTestId('calc-against-river-crocodile')).toBeVisible()
  // A skill is used once the build has it.
  await page.getByTestId('calc-path-combat').click()
  await page.getByTestId('calc-skill-level-heavy-strike').selectOption('3')
  await expect(page.getByTestId('calc-mastery-spent')).toContainText(/4\W+of\W+90/)
  await page.getByTestId('calc-skill').selectOption('heavy-strike')
  await expect(page.getByTestId('calc-step-power')).toBeVisible()
})
