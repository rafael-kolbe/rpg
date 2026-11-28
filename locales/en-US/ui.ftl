# Interface text (menus, settings, status). Game content lives in its own files.

ui-game-title = RPG

ui-server-status = { $status ->
    [ok] Server online
    [checking] Checking server…
   *[unavailable] Server unavailable
}

ui-language = Language
ui-language-en-US = English
ui-language-pt-BR = Português

## Sandbox

ui-sandbox-title = Sandbox
ui-sandbox-scenarios = Sandbox scenarios

## Battle

ui-battle-connecting = Connecting…
ui-battle-disconnected = Connection lost. Reload the page.
ui-command-attack = Attack
ui-command-magic = Magic
    .description = Spells that cost MP. Silence blocks them.
ui-command-technic = Technic
    .description = Class techniques that cost MP. Exhaust blocks them.
ui-command-item = Item
    .description = Use an item from the bag.
ui-command-back = Back
ui-command-choose-target = Choose a target
ui-command-waiting = Every hero has an action. C takes one back.
ui-command-description = Description
ui-command-withdraw = Take back { $action }? C confirms · Tab switches hero · Esc returns
ui-battle-keys = ←→↑↓ choose · Enter/Z confirm (hold: repeat last) · Esc/X back · Tab switch hero · C take back an action · M memory · T Active/Wait
ui-battle-sound = Sound: { $state ->
    [on] on
   *[off] off
}
ui-battle-memory = Action memory: { $state ->
    [on] on
   *[off] off
}
ui-stat-hp = HP
ui-stat-mp = MP
ui-mp-cost = { $cost } MP
ui-mp-cost-per-target = { $cost } MP × target
ui-preview-damage = { $min }~{ $max }
ui-preview-damage-exact = { $amount }
ui-preview-hit = { $range } · { $percent }% hit
ui-preview-heal = +{ $amount } HP
ui-preview-mp = +{ $amount } MP
ui-preview-revive = Back with { $hp } HP
ui-preview-status = { $status } { $percent }%
ui-item-count = ×{ $count }
ui-popup-miss = Miss
ui-popup-resist = Resist
ui-popup-immune = Immune
ui-popup-stolen = Stolen: { $item }
ui-popup-paralyzed = Paralyzed!
ui-popup-echo = Echo!
ui-popup-recovered = Recovered: { $item }
ui-outcome-victory = Victory!
ui-outcome-defeat = Defeat…
ui-outcome-escaped = You got away!
ui-outcome-restart = Fight again

## Statuses

ui-status-poison = Poison
ui-status-regen = Regen
ui-status-sleep = Sleep
ui-status-silence = Silence
ui-status-exhaust = Exhaust
ui-status-haste = Haste
ui-status-slow = Slow
ui-status-paralyze = Paralysis
ui-status-flight = Flight
ui-status-focus = Focus
ui-status-barrier = Barrier
ui-status-magic_barrier = Magic Barrier
ui-status-distracted = Distracted
ui-status-cover = Cover
ui-status-guard = Guard
ui-status-analyzed = Analyzed

## Refused commands and errors

ui-reject-no-battle = There is no battle running.
ui-reject-not-player-controlled = That character is not yours.
ui-reject-cannot-command = That hero already has an action (C takes it back) or is acting.
ui-reject-nothing-to-withdraw = No action to take back.
ui-reject-unknown-action = That character does not know this action.
ui-reject-no-escape = There is no chance to run.
ui-reject-no-line = There is nothing to read.
ui-reject-silenced = Silenced: no magic.
ui-reject-exhausted = Exhausted: no technics.
ui-reject-not-enough-mp = Not enough MP.
ui-reject-out-of-item = None left.
ui-reject-invalid-target = Invalid target.
ui-error-bad-message = The server did not understand the request.
ui-error-sandbox-disabled = The sandbox is not available on this server.
ui-error-unknown-scenario = Scenario not found.
ui-error-invalid-speed = Speed not allowed.

## Debug panel

ui-debug-title = Debug
ui-debug-tick = Tick { $tick }
ui-debug-seed = Seed
ui-debug-pause = Pause
ui-debug-resume = Resume
ui-debug-step = Step
ui-debug-speed = Speed
ui-debug-time-mode = Time
ui-time-active = Active
ui-time-wait = Wait
ui-debug-auto = Auto-battle
ui-debug-restart = Restart
ui-debug-fill = ATB
ui-debug-knock-out = KO
ui-debug-apply-status = Status
ui-debug-status = Status to apply
ui-debug-log = Event log

## Event log

ui-log-action = { $actor } uses { $action } on { $targets }
ui-log-damage = { $target } takes { $amount }{ $tags }
ui-log-tag-critical = critical
ui-log-tag-distracted = distracted
ui-log-tag-guarded = guarded
ui-log-tag-weak = weak
ui-log-tag-resist = resisted
ui-log-tag-immune = immune
ui-log-heal = { $target } recovers { $amount } HP
ui-log-mp = { $target } recovers { $amount } MP
ui-log-revive = { $target } is revived with { $hp } HP
ui-log-poison = { $target } loses { $amount } HP to poison
ui-log-regen = { $target } regenerates { $amount } HP
ui-log-miss = Miss on { $target }
ui-log-cover = { $protector } covers { $target }
ui-log-escape-offered = The party may run for { $seconds } s
ui-log-escape-closed = The chance to run is gone
ui-log-line = { $actor }: “{ $line }”
ui-log-summon = { $actor } calls { $target } into the battle
ui-log-stole = { $actor } steals { $item } from { $target }
ui-log-echoed = { $actor }’s spell echoes on { $targets }
ui-log-fled = { $actor } runs off with the loot
ui-log-recovered = { $actor } drops { $item }
ui-log-status-gain = { $target } gains { $status }
ui-log-status-lose = { $target } loses { $status }
ui-log-resist = { $target } resists { $status }
ui-log-immune = { $target } is immune to { $status }
ui-log-knocked-out = { $target } is knocked out
ui-log-failed = { $actor } fails { $action }
ui-log-cancelled = { $actor } cancels { $action }

## Account

ui-account-sign-up = Create account
ui-account-log-in = Log in
ui-account-log-out = Log out
ui-account-recover = Change password with the recovery key
ui-account-forgot = Forgot your password?
ui-account-have-account = Already have an account? Log in
ui-account-logged-in = Logged in as { $username }
ui-account-username = Username
ui-account-username-rule = 8 to 20 letters and numbers, no spaces or symbols.
ui-account-password-current = Password
ui-account-password-new = New password
ui-account-password-confirm = Repeat the password
ui-account-password-rule = 8 to 64 characters.
ui-account-recovery-key = Recovery key
ui-account-error-mismatch = The two passwords are different.
ui-account-error-invalid_username = The username needs 8 to 20 letters and numbers, nothing else.
ui-account-error-invalid_password = The password needs 8 to 64 characters.
ui-account-error-username_taken = That username is taken.
ui-account-error-wrong_credentials = Wrong username or password.
ui-account-error-wrong_recovery_key = Wrong username or recovery key.
ui-account-error-too_many_attempts = Too many failed attempts. Wait 15 minutes and try again.
ui-account-error-not_logged_in = You are not logged in.
ui-account-error-unavailable = The server is unavailable. Try again later.
ui-recovery-key-title = Your recovery key
ui-recovery-key-explain = This key is the only way to change your password if you forget it. It is shown only now.
ui-recovery-key-copy = Copy
ui-recovery-key-copied = Copied
ui-recovery-key-warning = Keep it somewhere safe (a password manager, a note on paper). Without it, a forgotten password means a lost account. Never share it.
ui-recovery-key-saved = I saved my recovery key
ui-recovery-key-continue = Continue
ui-error-not-logged-in = Log in to play.
ui-error-mode-locked = The story has not opened this mode yet.
ui-error-no-game = No game is open.
ui-error-unavailable = The server could not load or save the game. Try again later.
ui-error-opened-elsewhere = The game was opened in another tab or device. Reload to play here.
ui-error-too-many-messages = Too many messages: slow down.

## Game

ui-play = Play
ui-mode-campaign = Campaign
ui-mode-multiplayer = Multiplayer
ui-mode-new = New game
ui-mode-continue = Continue
ui-mode-locked = Locked
ui-mode-locked-hint = The Multiplayer opens later in the Campaign's story.
ui-kalds = { $amount } { $amount ->
        [one] Kald
       *[other] Kalds
    }
ui-continue = Continue
ui-close = Close
ui-world-map = World map
ui-time-mode = Battle time
ui-map-keys = Arrows walk · Tab pick a destination · Enter/Z use · L look around · B missions · A ambush · Esc party · M world map
ui-opening-enemy_ambush = Ambush! The monsters strike first.
ui-opening-party_ambush = Surprise attack!
ui-move = Move
ui-move-keys = Arrows choose · Enter/Z go · Esc/X or Tab back
ui-move-path = Path
ui-move-target = { $arrow } { $name }
ui-node-exit = Go to { $place }
ui-node-battle = Fight
ui-node-boss = Face the boss
ui-node-ambush = Ambush
ui-node-chest = Open the chest
ui-node-npc = Talk to { $name }
ui-node-shop = Shop
ui-node-temple = Rest and save here
ui-shop-title = Shop
ui-shop-buy = Buy
ui-shop-sell = Sell
ui-shop-nothing = Nothing to sell.
ui-shop-line = { $price } · owned { $owned }
ui-shop-keys = ↑↓ choose · Enter/Z buy or sell one · ←/→ buy or sell · Esc leave
ui-shop-leave = Leave
ui-victory-title = Victory!
ui-victory-xp = { $xp } experience
ui-victory-kalds = { $amount } { $amount ->
        [one] Kald
       *[other] Kalds
    }
ui-found-item = { $name } ×{ $count }
ui-level-up = { $name } reached level { $level }!
ui-learned = Learned { $action }
ui-defeat-title = Defeated…
ui-defeat-text = The party wakes up at the last temple, healed.
ui-rested-title = Rested
ui-notice-title = Not yet
ui-rested-text = The party is healed. If you fall, you will return here.
ui-found-title = Found
ui-party-title = Party
ui-party-level = Level { $level }
ui-party-xp = { $xp } / { $next } experience
ui-party-weapon = Weapon
ui-party-armor = Armor
ui-party-accessory = Accessory
ui-party-none = (none)
ui-party-no-actions = No technics or spells yet
ui-party-use = { $item } ({ $count })
ui-party-tools = Tools: { $names }
ui-party-quest-items = Quest items: { $names }
ui-stat-attack = Attack
ui-stat-defense = Defense
ui-stat-magic-attack = Magic
ui-stat-magic-defense = Magic Def.
ui-stat-agility = Agility
ui-stat-luck = Luck
ui-game-error-busy = Not now.
ui-game-error-no_such_node = You can't go there.
ui-game-error-no_trail = There's no path that way.
ui-game-error-barrier = The Campaign has not opened this way yet.
ui-game-error-nothing_here = Nothing to do here.
ui-game-error-no_monsters = No monsters roam around here.
ui-game-error-no_such_choice = That answer doesn't exist.
ui-game-error-not_for_sale = The shop doesn't trade that.
ui-game-error-not_enough_kalds = Not enough Kalds.
ui-game-error-not_owned = You don't have that.
ui-game-error-cannot_equip = That hero can't use it.
ui-game-error-not_usable_here = It won't do anything now.
ui-game-error-no_such_hero = No such hero.
ui-game-error-bag_full = You can't carry more of that.

# Missions, ranks, Game Over
ui-node-inn = Rest ({ $price } { $price ->
        [one] Kald
       *[other] Kalds
    })
ui-node-board = See the missions
ui-node-gather = Gather ({ $quest })
ui-node-look = Look around
ui-node-sealed = Closed for now.
ui-board-title = Mission board
ui-board-empty = No missions posted.
ui-board-accept = Take
ui-board-locked = Rank too low
ui-board-taken = Under way
ui-board-done = Done
ui-quest-done = Mission complete: { $name }
ui-game-over-title = Game Over
ui-game-over-text = The party has fallen. Continue goes back to the last save.
ui-game-error-not_on_board = That mission is not on this board.
ui-game-error-rank_too_low = Your Guild rank is too low for that.
ui-game-error-quest_taken = You already took that mission.
ui-game-error-sealed = Closed for now.
ui-rank-bronze = Bronze
ui-rank-silver = Silver
ui-rank-gold = Gold
ui-rank-platinum = Platinum
ui-rank-diamond = Diamond
ui-rank-orichalcum = Orichalcum
ui-rank-dracite = Dracite

## Battle setup (sandbox)

ui-setup-title = Set up a battle
ui-setup-party = Heroes ({ $count }/{ $max })
ui-setup-level = Level
ui-setup-guest = Guest (fights on its own)
ui-setup-enemies = Monsters ({ $count }/{ $max })
ui-setup-monster = Monster
ui-setup-monster-level = { $name } (Lv { $level })
ui-setup-add = Add
ui-setup-remove = Remove
ui-setup-bag = Bag
ui-setup-opening = Opening
ui-setup-opening-normal = Normal
ui-setup-opening-party_ambush = Heroes ambush
ui-setup-opening-enemy_ambush = Monsters ambush
ui-setup-start = Start the battle
ui-setup-again = Change fighters

## Wiki (sandbox)

ui-wiki-title = Game wiki
ui-wiki-loading = Loading the wiki…
ui-wiki-unavailable = The whole wiki is only on sandbox builds.
ui-wiki-search = Search monsters, items, abilities…
ui-wiki-boss = Boss
ui-wiki-stat-strength = Strength
ui-wiki-stat-dexterity = Dexterity
ui-wiki-stat-agility = Agility
ui-wiki-col-secondary = Secondary attribute
ui-wiki-secondary = { $attribute }: +1% { $boosts } every 5 points
ui-wiki-boosts-damage = damage
ui-wiki-boosts-healing = healing
ui-wiki-boosts-chance = chance
ui-wiki-boosts-duration = duration
ui-wiki-stat-vitality = Vitality
ui-wiki-stat-magic = Magic
ui-wiki-stat-spirit = Spirit
ui-wiki-stat-luck = Luck
ui-wiki-stat-weaponAttack = Weapon
ui-wiki-stat-armorDefense = Armor
ui-wiki-stat-armorMagicDefense = Magic armor
ui-wiki-stat-attack = Attack
ui-wiki-stat-defense = Defense
ui-wiki-stat-magicDefense = Magic Def.
ui-wiki-stat-accuracy = Accuracy %
ui-wiki-stat-criticalChance = Critical %
ui-wiki-stat-evasion = Evasion %
ui-wiki-nowhere = nowhere yet
ui-wiki-carries = Carries { $item } ×{ $count }
ui-wiki-melee = Melee
ui-wiki-category-attack = Attack
ui-wiki-category-magic = Spell
ui-wiki-category-technic = Technic
ui-wiki-category-item = Item
ui-wiki-target-single_enemy = One foe
ui-wiki-target-all_enemies = Every foe
ui-wiki-target-random_enemies = Random foes
ui-wiki-target-single_ally = One ally
ui-wiki-target-all_allies = Every ally
ui-wiki-target-user = Self
ui-wiki-known-by = Used by:
ui-wiki-slot-weapon = Weapon
ui-wiki-slot-armor = Armor
ui-wiki-slot-accessory = Accessory
ui-wiki-title-whole = Whole wiki (sandbox)
ui-wiki-login = Log in to see your wiki.
ui-wiki-discovered-only = Only what you have discovered shows here: monsters after the first fight, items and equipment you held or saw in a shop, and your party’s actions.
ui-wiki-status-about-poison = Loses 5% of max HP every 3 s.
ui-wiki-status-about-regen = Recovers 5% of max HP every 3 s.
ui-wiki-status-about-sleep = The ATB gauge stops until it takes damage or the status ends.
ui-wiki-status-about-silence = Cannot cast spells.
ui-wiki-status-about-exhaust = Cannot use technics.
ui-wiki-status-about-haste = The ATB gauge fills twice as fast. Replaces Slow.
ui-wiki-status-about-slow = The ATB gauge fills at half speed. Replaces Haste.
ui-wiki-status-about-barrier = Physical damage taken is halved.
ui-wiki-status-about-magic_barrier = Magical damage taken is halved.
ui-wiki-status-about-distracted = The next hit taken deals 150% and cannot be dodged. Ends on that hit or when its own ATB gauge fills.
ui-wiki-status-about-cover = Guards the allies: a single-target attack on one of them has a 70% chance to hit the guardian instead.
ui-wiki-status-about-guard = On guard: each physical hit has a chance (15%, more with Luck) to deal only half.
ui-wiki-status-about-paralyze = The ATB gauge empties when it takes hold and fills 25% slower; each action has a 70% chance to fail, 0.2% less per point of Vitality.
ui-wiki-status-about-focus = Magical damage dealt is 30% higher.
ui-wiki-status-about-flight = In the air: melee actions cannot reach it.
ui-wiki-status-about-analyzed = Its attributes, weaknesses, resistances and immunities are known to the other side until the battle ends.
ui-element-fire = Fire
ui-element-water = Water
ui-element-wind = Wind
ui-element-earth = Earth
ui-element-lava = Lava
ui-element-ice = Ice
ui-element-lightning = Lightning
ui-element-shadow = Shadow
ui-element-holy = Holy
ui-element-dark = Dark
ui-element-ghost = Ghost
ui-element-life = Life
ui-element-gravity = Gravity
ui-element-plasma = Plasma
ui-element-death = Death
ui-element-neutral = Neutral
ui-wiki-attunement = { $element } { $level }
ui-wiki-beats = beats { $element }
ui-wiki-pair = strong against { $element }, and the other way round
ui-wiki-undermined-by = minor weakness: { $element }
ui-wiki-undermines = hits { $element } harder (minor weakness)
ui-wiki-defense-level = Target level:
ui-wiki-element-rule-bonuses = Equipment and buff bonuses add up among themselves and multiply the value of this table.
ui-wiki-element-rule-undermines = Minor weakness (Holy → Death, Shadow → Life, Ice → Plasma, Lightning → Gravity): 150 / 150 / 125 / 125%, so every tier 3 foe has a counter.
ui-wiki-element-about-ghost = beats Ghost itself (instead of being absorbed), and no Neutral attack hurts it
ui-wiki-element-about-life = each blow gives its striker back 100% of the damage dealt per level of the striker’s element (up to 400%), past the 9999 cap
ui-wiki-element-about-gravity = each blow takes Dexterity for the rest of the battle (a point every 120/100/80/60 damage, by the striker’s level); with none left, the target is Timeless
ui-wiki-element-about-plasma = each blow tries 1 to 4 statuses (by the striker’s level) among Poison, Slow, Silence and Sleep; both Lucks count
ui-wiki-element-about-death = each blow takes MP and max MP for the rest of the battle (a point every 60/50/40/30 damage, by the striker’s level); max MP 0 is Death
ui-wiki-element-rules = Rules
ui-wiki-element-rule-levels = Level: a combatant’s element goes from 1 to 4; blows have no level. The higher the target’s level, the denser its element: less hurt by what beats it, more resistant to lower tiers. Relations move in steps of 25% and tiers in steps of 10%, so any relation outweighs any tier; nothing goes above 200%.
ui-wiki-element-rule-relations = Beating the target’s element: 200 / 200 / 175 / 150% (target level 1 to 4). A pair: 200 / 175 / 150 / 150%. If the target’s element beats the blow’s, the target is immune, whatever the level.
ui-wiki-element-rule-tiers = One tier above the target: 120 / 120 / 110 / 110%; two: 140 / 130 / 120 / 120%. One tier below: 90 / 80 / 70 / 60%; two: 80 / 70 / 60 / 50%.
ui-wiki-element-rule-same = The same element is absorbed: the target recovers 25 / 50 / 75 / 100% of the damage. Except Ghost against Ghost, which beats it.
ui-wiki-element-rule-neutral = Neutral (no element) defends from no element: every elemental blow lands whole; a blow without an element deals 100 / 75 / 50 / 50% to it (Neutral 1 to 4). A blow without an element strikes as tier 1 with no relation, and does not hurt a Ghost.
ui-popup-weak = Weak
ui-popup-status-resisted = Resist { $status }
ui-popup-status-immune = Immune { $status }
ui-status-timeless = Timeless
ui-status-death = Death
ui-wiki-status-about-timeless = No Dexterity left (Gravity): the ATB gauge freezes and the chosen action stays frozen mid-move. It can still be hurt and healed. Lasts the whole battle, even after falling; a whole party Timeless loses.
ui-wiki-status-about-death = Max MP down to 0 (Death): the spirit is spent. It falls and cannot be revived in this battle.
ui-log-agility-lost = { $target } loses { $amount } Agility
ui-log-max-mp-lost = { $target } loses { $amount } max MP
ui-wiki-col-name = Name
ui-wiki-col-level = Level
ui-wiki-col-rank = Rank
ui-wiki-col-xp = XP
ui-wiki-col-element = Element
ui-wiki-col-kalds = Kalds
ui-wiki-not-found = That monster is not in the wiki (yet).
ui-wiki-section-damage = Damage taken by element
ui-wiki-damage-note = Damage of a blow of each element against this monster, at its element level; 100% is the plain damage. Green: more damage; red: less.
ui-wiki-damage-immune = Immune
ui-wiki-damage-absorbs = Absorbs { $percent }%
ui-wiki-section-immunities = Immunities
ui-wiki-shrugs-off = Shrugs off { $category }
ui-wiki-section-abilities = Abilities
ui-wiki-section-behavior = Behavior
ui-wiki-no-script = Attacks whoever is in front of it.
ui-wiki-section-where = Where it lives
ui-wiki-section-loot = Loot
ui-wiki-no-loot = Leaves no items.
ui-wiki-loot-item = Item
ui-wiki-loot-chance = Chance
ui-wiki-loot-count = Amount
ui-wiki-loot-band = Frequency
ui-wiki-band-common = Common
ui-wiki-band-uncommon = Uncommon
ui-wiki-band-semi_rare = Semi-rare
ui-wiki-band-rare = Rare
ui-wiki-band-very_rare = Very rare
ui-rarity-common = Common
ui-rarity-rare = Rare
ui-rarity-epic = Epic
ui-rarity-legendary = Legendary
ui-rarity-unique = Unique
ui-wiki-any-element = Any element
ui-wiki-chart = Full chart
ui-wiki-chart-corner = Attack ↓ / Target →
ui-wiki-chart-note = Damage of a blow of each element (rows) against a target of each element (columns) at the chosen level; 100% is the plain damage. Green: more damage; red: less.
ui-wiki-col-action = Action
ui-wiki-col-category = Category
ui-wiki-col-classes = Classes
ui-wiki-col-data = Data
ui-wiki-col-duration = Duration
ui-wiki-col-effect = Effect
ui-wiki-col-monster = Monster
ui-wiki-col-rarity = Rarity
ui-wiki-col-relations = Relations
ui-wiki-col-slot = Type
ui-wiki-col-status = Status
ui-wiki-col-target = Target
ui-wiki-col-tier = Tier
ui-wiki-database = Database
ui-wiki-dropped-by = Dropped by
ui-wiki-dropped-by-none = No monster drops this.
ui-wiki-filter = Filter this list
ui-wiki-none = Nothing found.
ui-wiki-results = Results for “{ $query }”
ui-wiki-rules = Battle rules
ui-wiki-search-go = Search
ui-wiki-section-actions = Abilities
ui-wiki-section-elements = Elements
ui-wiki-section-equipment = Equipment
ui-wiki-section-items = Items
ui-wiki-section-monsters = Monsters
ui-wiki-sections = Wiki sections
ui-wiki-section-statuses = Statuses
ui-wiki-used-by-items = Used by the items
ui-wiki-xp-per-hp = XP/HP
ui-wiki-yes = Yes
ui-wiki-no = No
ui-wiki-behavior-note = In each phase the monster uses the first rule (top to bottom) whose condition holds; when none does, it draws among the “Otherwise” ones, by chance.
ui-wiki-phase-start = From the start of the fight
ui-wiki-phase-from = At { $percent }% HP or less
ui-wiki-col-when = When
ui-wiki-col-does = Uses
ui-wiki-when-otherwise = Otherwise, drawn
ui-wiki-when-and = and
ui-wiki-when-user_hp_below = Below { $percent }% HP
ui-wiki-when-ally_hp_below = An ally below { $percent }% HP
ui-wiki-when-ally_knocked_out = An ally is down
ui-wiki-when-opponent_has_status = A foe has { $status }
ui-wiki-when-user_lacks_status = Without { $status }
ui-wiki-when-ally_named_fell = When { $name } falls
ui-wiki-when-allies_named_all_down = Every { $name } is down
ui-wiki-when-every_n_actions = Every { $actions } actions
ui-wiki-when-every_few_actions = Every { $min }–{ $max } actions
ui-wiki-when-alone = Alone on the field
ui-wiki-when-holds_loot = Holding a stolen item
ui-wiki-when-used_once = Once per fight
ui-wiki-when-used_fewer_than = Up to { $times } times per fight
ui-wiki-when-user_has_status = With { $status }
ui-wiki-when-lacks_status_for = Without { $status } for { $actions } actions
ui-wiki-pick-random_opponent = Random foe
ui-wiki-pick-lowest_hp_opponent = The most hurt foe
ui-wiki-pick-opponent_with_status = A foe with { $status }
ui-wiki-pick-user = Itself
ui-wiki-pick-random_ally = Random ally
ui-wiki-pick-lowest_hp_ally = The most hurt ally
ui-wiki-pick-knocked_out_ally = A fallen ally
ui-wiki-pick-ally_named = { $name }
ui-wiki-pick-knocked_out_ally_named = A fallen { $name }
ui-wiki-link = Game wiki
ui-escape-run = Run (F)
ui-escape-stay = Keep fighting
ui-escape-seconds = { $seconds } s left
ui-gathered = +{ $count } gathered for { $quest }

## Wiki: classes and Mastery Trees

ui-wiki-section-classes = Classes
ui-wiki-class-tree = Mastery Tree
ui-wiki-class-skills = Skills
ui-wiki-class-budget = Learning every skill takes { $learnAll } of { $points } points; every main skill at level 5 takes { $maxCores }.
ui-wiki-path-arms = Weapon Master
ui-wiki-path-combat = Combat
ui-wiki-path-elemental = Elemental Blade
ui-wiki-skill-kind-technic = Technic
ui-wiki-skill-kind-magic = Spell
ui-wiki-skill-kind-passive = Passive
ui-wiki-skill-core = Main skill
ui-wiki-skill-requires = Needs
ui-wiki-skill-level = Lv. { $level }
ui-wiki-skill-cost = { $points ->
    [one] 1 point
   *[other] { $points } points
}
ui-wiki-or = or
ui-wiki-trait-unlock = Learned{ $power ->
    [0] {""}
   *[other] : power { $power }
}, { $mp } MP
ui-wiki-trait-damage = +damage: +{ $power } power
ui-wiki-trait-more_damage = ++damage: +{ $power } power
ui-wiki-trait-more_effect = ++effect: { $text }
ui-wiki-trait-most_damage = +++damage: +{ $power } power
ui-wiki-trait-target = +1 target (+{ $mp } MP)
ui-wiki-trait-critical = +{ $percent }% critical
ui-wiki-trait-echo = +{ $percent }% echo
ui-wiki-trait-less_mp = −{ $mp } MP
ui-wiki-trait-much_less_mp = −−MP: −{ $mp } MP
ui-wiki-trait-status = +status: +{ $percent }% chance
ui-wiki-trait-more_status = ++status: +{ $percent }% chance
ui-wiki-trait-duration = +duration: +{ $seconds } s
ui-wiki-trait-more_duration = ++duration: +{ $seconds } s
ui-wiki-path-bow = Bow
ui-wiki-path-crossbow = Crossbow
ui-wiki-path-blowpipe = Blowpipe
ui-wiki-trait-heal = +healing: +{ $power } power
ui-wiki-trait-more_heal = ++healing: +{ $power } power
ui-wiki-trait-most_heal = +++healing: +{ $power } power
ui-wiki-path-bulwark = Bulwark
ui-wiki-path-light = Holy Light
ui-wiki-path-grace = Grace
ui-wiki-trait-hit = +{ $hits } blow (+{ $mp } MP)
ui-wiki-trait-more_hits = ++blow: +{ $hits } blows (+{ $mp } MP)
ui-wiki-path-fire = Fire and Lava
ui-wiki-path-water = Water and Ice
ui-wiki-path-wind = Wind and Lightning
ui-wiki-path-earth = Earth and Shadow
ui-wiki-path-arcane = Arcane
