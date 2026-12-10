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
ui-preview-revive = Back with { $hp } HP
ui-preview-status = { $status } { $percent }%
ui-item-count = ×{ $count }
ui-popup-combo = { $hits }x COMBO { $amount }
ui-popup-miss = Miss
ui-popup-dodge = Perfect dodge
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
ui-status-well_rested = Well Rested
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
ui-log-mp-drained = { $target } loses { $amount } MP
ui-log-revive = { $target } is revived with { $hp } HP
ui-log-poison = { $target } loses { $amount } HP to poison
ui-log-burn = { $target } loses { $amount } HP to its burn
ui-log-regen = { $target } regenerates { $amount } HP
ui-log-miss = Miss on { $target }
ui-log-dodge = { $target } dodges perfectly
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
ui-log-set-off = { $actor }'s gear sets off { $action } on { $target }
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
ui-map-keys = Arrows walk · Tab pick a destination · Enter/Z use · L look around · B missions · A ambush · Esc or M menu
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
ui-node-temple = Rest: heals the party, saves, and you return here if you fall
ui-shop-buy = Buy
ui-shop-sell = Sell
ui-shop-nothing = Nothing to sell.
ui-shop-keys = ↑↓ choose · ←/→ kind · Enter/Z buy or sell one · Tab buy or sell · Esc leave
ui-shop-leave = Leave
ui-victory-title = Victory!
ui-victory-xp = { $xp } experience
ui-victory-kalds = { $amount } { $amount ->
        [one] Kald
       *[other] Kalds
    }
ui-found-item = { $name } ×{ $count }
ui-level-up = { $name } reached level { $level }!
ui-mastery-up = { $name } reached Mastery { $level }!
ui-defeat-title = Defeated…
ui-defeat-text = The party wakes up at the last temple, healed.
ui-rested-title = Rested
ui-notice-title = Not yet
ui-rested-text = The party is healed and the game is saved. If you fall, you will return here.
ui-slept-title = Well Rested
ui-slept-text = The party is healed and well rested: Barrier, Magic Barrier and Haste for { $seconds } s of battle, carried from fight to fight.
ui-found-title = Found
ui-party-xp = { $xp } / { $next } experience
ui-party-right_hand = Right hand
ui-party-left_hand = Left hand
ui-party-head = Head
ui-party-chest = Chest
ui-party-legs = Legs
ui-party-feet = Feet
ui-party-cape = Cape
ui-party-accessory = Accessory
ui-party-none = (none)
ui-party-no-actions = No technics or spells yet
ui-stat-attack = Attack
ui-stat-defense = Defense
ui-stat-magic-attack = Magic
ui-stat-magic-defense = Magic Def.
ui-stat-precision = Precision
ui-stat-evasion = Evasion
ui-stat-defense-cut = Physical cut
ui-stat-magic-defense-cut = Magical cut
ui-stat-perfect-dodge = Perfect dodge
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
ui-node-inn = Sleep ({ $price } { $price ->
        [one] Kald
       *[other] Kalds
    } per member): heals HP and MP, and Well Rested
ui-node-board = See the missions
ui-node-gather = Gather ({ $quest })
ui-node-look = Look around
ui-node-sealed = Closed for now.
ui-board-title = Mission board
ui-board-empty = No missions posted.
ui-board-accept = Take
ui-board-active = Under way
ui-board-hand-in = Hand in
ui-board-keys = ↑↓ choose · Enter/Z take or hand in · Esc close
ui-board-bring = Bring { $count } × { $item }
ui-board-dropped-by = Dropped by
ui-board-where = Where
ui-board-progress = Progress
ui-board-reward = Reward
ui-quest-done = Mission complete: { $name }
ui-paid-title = Mission handed in
ui-game-over-title = Game Over
ui-game-over-text = The party has fallen. Continue goes back to the last save.
ui-game-error-not_on_board = That mission is not on this board.
ui-game-error-rank_too_low = Your Guild rank is too low for that.
ui-game-error-quest_taken = You already took that mission.
ui-game-error-unknown_skill = That is not a skill of this hero.
ui-game-error-skill_at_max = That skill is at its highest level.
ui-game-error-prerequisites = Another skill must be raised first.
ui-game-error-no_points = Not enough Mastery points.
ui-game-error-not_trained_here = This trainer trains other classes.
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
ui-wiki-rare-spawn = Rare spawn
ui-wiki-rare-spawn-text = { $place }: { $spots } ({ $chance } on arrival); back { $low }–{ $high } h after it falls, for everyone
ui-foe-common = Common
ui-foe-elite = Elite
ui-foe-miniboss = Miniboss
ui-foe-boss = Boss
ui-foe-summon = Summon
ui-wiki-stat-strength = Strength
ui-wiki-stat-dexterity = Dexterity
ui-wiki-stat-agility = Agility
ui-wiki-col-power = Power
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
ui-wiki-stat-weaponMagicAttack = Weapon (magic)
ui-wiki-stat-armorDefense = Armor
ui-wiki-stat-armorMagicDefense = Magic armor
ui-wiki-stat-attack = Attack
ui-wiki-stat-magicAttack = Magic Attack
ui-wiki-stat-defense = Defense
ui-wiki-stat-magicDefense = Magic Def.
ui-wiki-stat-accuracy = Base hit
ui-wiki-sizes = Damage by size
ui-wiki-sizes-value = Small { $small }% · Medium { $medium }% · Large { $large }%
ui-wiki-stat-criticalChance = Critical Chance
ui-wiki-stat-evasion = Evasion
ui-wiki-stat-perfectDodge = Perfect Dodge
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
ui-wiki-slot-right_hand = Right hand
ui-wiki-slot-left_hand = Left hand
ui-wiki-slot-head = Head
ui-wiki-slot-chest = Chest
ui-wiki-slot-legs = Legs
ui-wiki-slot-feet = Feet
ui-wiki-slot-cape = Cape
ui-wiki-any-class = Any
ui-wiki-tag-campaign = campaign
ui-wiki-tab-all = All
ui-wiki-tab-right_hand = Weapons
ui-wiki-tab-left_hand = Shields
ui-wiki-back-to-top = Back to top
ui-wiki-slot-accessory = Accessory
ui-wiki-title-whole = Whole wiki (sandbox)
ui-wiki-login = Log in to see your wiki.
ui-wiki-discovered-only = Only what you have discovered shows here: monsters after the first fight, items and equipment you held or saw in a shop, your party’s actions, and the places you stood on.
ui-wiki-status-about-poison = Every 2 s, 5 + half the level + 3× the Magic of whoever poisoned, in damage that no element or defense changes.
ui-wiki-status-about-regen = Recovers 5% of max HP every 3 s.
ui-wiki-status-about-sleep = The ATB gauge stops until it takes damage or the status ends.
ui-wiki-status-about-silence = Cannot cast spells.
ui-wiki-status-about-exhaust = Cannot use technics.
ui-wiki-status-about-haste = The ATB gauge fills twice as fast. Replaces Slow.
ui-wiki-status-about-slow = The ATB gauge fills at half speed. Replaces Haste.
ui-wiki-status-about-barrier = Physical damage taken is halved.
ui-wiki-status-about-magic_barrier = Magical damage taken is halved.
ui-wiki-status-about-well_rested = A night at the inn: works as a Barrier, a Magic Barrier and a Haste together. It goes from battle to battle; its time runs only in battle.
ui-wiki-status-about-distracted = The next hit taken deals 150% and cannot be dodged. Ends on that hit or when its own ATB gauge fills.
ui-wiki-status-about-cover = Guards the allies: a single-target attack on one of them has a 70% chance to hit the guardian instead.
ui-wiki-status-about-guard = On guard: each physical hit has a chance (15%) to deal only half.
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
ui-wiki-element-rule-undermines = Minor weakness (Lava → Death, Shadow → Life, Ice → Plasma, Lightning → Gravity): 150 / 150 / 125 / 125%, so every tier 3 foe has a counter.
ui-wiki-element-about-ghost = beats Ghost itself (instead of being absorbed), and no Neutral attack hurts it
ui-wiki-element-about-life = each blow gives its striker back 100% of the damage dealt per level of the striker’s element (up to 400%), past the 9999 cap
ui-wiki-element-about-gravity = each blow takes Agility for the rest of the battle (a point every 120/100/80/60 damage, by the striker’s level); with none left, the target is Timeless
ui-wiki-element-about-plasma = each blow tries 1 to 4 statuses (by the striker’s level) among Poison, Slow, Silence and Sleep; both Lucks count
ui-wiki-element-about-death = each blow takes MP and max MP for the rest of the battle (a point every 60/50/40/30 damage, by the striker’s level); max MP 0 is Death
ui-wiki-element-rules = Rules
ui-wiki-element-rule-levels = Level: a combatant’s element goes from 1 to 4; blows have no level. The higher the target’s level, the denser its element: less hurt by what beats it, more resistant to lower tiers. Relations move in steps of 25% and tiers in steps of 10%, so any relation outweighs any tier; nothing goes above 200%.
ui-wiki-element-rule-relations = Beating the target’s element: 200 / 200 / 175 / 150% (target level 1 to 4). A pair: 200 / 175 / 150 / 150%. If the target’s element beats the blow’s, the target is immune, whatever the level. Lava, Ice, Lightning and Shadow also beat what their tier 1 relative beats (Lava → Wind, Ice → Fire, Lightning → Earth, Shadow → Water), but that tier 1 element is not immune back: it strikes them a tier below.
ui-wiki-element-rule-tiers = One tier above the target: 120 / 120 / 110 / 110%; two: 140 / 130 / 120 / 120%. One tier below: 90 / 80 / 70 / 60%; two: 80 / 70 / 60 / 50%.
ui-wiki-element-rule-same = The same element is absorbed: the target recovers 25 / 50 / 75 / 100% of the damage. Except Ghost against Ghost, which beats it.
ui-wiki-element-rule-neutral = Neutral (no element) defends from no element: every elemental blow lands whole; a blow without an element deals 100 / 75 / 50 / 50% to it (Neutral 1 to 4). A blow without an element strikes as tier 1 with no relation, and does not hurt a Ghost.
ui-popup-weak = Weak
ui-popup-status-resisted = Resist { $status }
ui-popup-status-immune = Immune { $status }
ui-status-timeless = Timeless
ui-status-death = Death
ui-wiki-status-about-timeless = No Agility left (Gravity): the ATB gauge freezes and the chosen action stays frozen mid-move. It can still be hurt and healed. Lasts the whole battle, even after falling; a whole party Timeless loses.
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
ui-wiki-path-bow = Bow
ui-wiki-path-crossbow = Crossbow
ui-wiki-path-blowpipe = Blowpipe
ui-wiki-path-bulwark = Bulwark
ui-wiki-path-light = Holy Light
ui-wiki-path-grace = Grace
ui-wiki-path-fire = Fire and Lava
ui-wiki-path-water = Water and Ice
ui-wiki-path-wind = Wind and Lightning
ui-wiki-path-earth = Earth and Shadow
ui-wiki-path-arcane = Arcane

## Statuses of the Mastery Tree skills

ui-status-stun = Stun
ui-wiki-status-about-stun = The ATB gauge empties and stands still until it ends; a hit does not wake it.
ui-status-provoked = Provoked
ui-wiki-status-about-provoked = Its attacks and technics go only at whoever provoked it, past any Cover.
ui-status-break = Break
ui-wiki-status-about-break = Defense 6% lower for each stack, up to 5, until the battle ends.
ui-status-bleeding = Bleeding
ui-wiki-status-about-bleeding = Loses 10% of max HP every 3 s (at most 50 each time), and healing received is halved.
ui-status-disease = Disease
ui-wiki-status-about-disease = Its Luck no longer resists statuses, and statuses it is immune to still take hold, for a share of their time. Passes to a nearby ally when it falls.
ui-status-blind = Blind
ui-wiki-status-about-blind = Its attacks and technics lose a quarter of their Precision. Spells are not hindered.
ui-status-burn = Burn
ui-wiki-status-about-burn = Every 3 s, Fire damage of 200 + 2× the level + 3× the Magic of whoever lit it (more with Combustion and Fire boosts), softened by Magic Defense (elemental weaknesses and resistances and a Magic Barrier count); Magic Defense 20% lower.
ui-status-freeze = Freeze
ui-wiki-status-about-freeze = The ATB gauge stands still; the next hit taken deals triple damage and breaks the ice.
ui-status-electrified = Electrified
ui-wiki-status-about-electrified = Every hit taken sends a Lightning strike at another foe of its side.
ui-status-shadow_bind = Shadow Bind
ui-wiki-status-about-shadow_bind = Damage dealt to it reaches every other bound one at a share, less with each later blow of the same action.
ui-status-weakened = Weakened
ui-wiki-status-about-weakened = Physical damage it deals is 20% lower.
ui-status-redemption = Redemption
ui-wiki-status-about-redemption = Damage it takes goes to the Paladin who redeemed it.
ui-status-reflect_shield = Reflecting Shield
ui-wiki-status-about-reflect_shield = A share of the damage aimed at it goes back to the attacker as Neutral damage.
ui-status-aegis = Aegis
ui-wiki-status-about-aegis = Spares a killing blow once (1 HP left) at the cost of 40% of the starting max MP. Drains MP; never ends on its own.
ui-status-blessing = Blessing
ui-wiki-status-about-blessing = Vitality and Spirit raised, with everything they give.
ui-status-mind_elevation = Mind Elevation
ui-wiki-status-about-mind_elevation = Magic raised.
ui-status-fortress = Fortress
ui-wiki-status-about-fortress = Defense and Magic Defense raised.
ui-status-eagle_eye = Eagle Eye
ui-wiki-status-about-eagle_eye = Critical chance and Precision raised.
ui-status-quick_reload = Quick Reload
ui-wiki-status-about-quick_reload = The ATB gauge fills faster.
ui-status-steady_aim = Steady Aim
ui-wiki-status-about-steady_aim = Damage dealt raised.
ui-status-light_step = Light Step
ui-wiki-status-about-light_step = Evasion raised.
ui-status-camouflage = Camouflage
ui-wiki-status-about-camouflage = Foes pick it less often (never below 20% of the usual).
ui-status-battle_cry = Battle Cry
ui-wiki-status-about-battle_cry = Physical damage dealt raised.
ui-status-sacred_weapon = Sacred Weapon
ui-wiki-status-about-sacred_weapon = Its plain blows become Holy, and stronger.
ui-status-arcane_barrier = Arcane Barrier
ui-wiki-status-about-arcane_barrier = Damage taken 50% lower; drains MP.
ui-status-unbreakable_oath = Unbreakable Oath
ui-wiki-status-about-unbreakable_oath = No hostile status takes hold, and damage taken is lower.
ui-status-elemental_seal = Elemental Seal
ui-wiki-status-about-elemental_seal = Blows of one element hit it harder, from anyone.
ui-status-sacred_veil = Sacred Veil
ui-wiki-status-about-sacred_veil = Charges that each stop the next hostile status outright.
ui-status-element_aura = Element Aura
ui-wiki-status-about-element_aura = Defends and strikes with its element, and that element's spells hit harder.
ui-status-serenity = Serenity
ui-wiki-status-about-serenity = Recovers a share of max MP every 3 s.
ui-status-studied = Studied
ui-wiki-status-about-studied = Damage from anyone hits it harder.
ui-status-marked = Marked
ui-wiki-status-about-marked = Damage from afar hits it harder.
ui-status-steadfast = Steadfast
ui-wiki-status-about-steadfast = Higher Defense and Magic Defense, and hostile statuses take hold less often.
ui-status-impetus = Impetus
ui-wiki-status-about-impetus = Charges: each makes the next ATB fill, from an empty gauge, twice as fast.

## Mastery and trainers

ui-mastery-level = Lv. { $level }/5
ui-trainer-title = Trainer
ui-trainer-nobody = No one in the party trains here.
ui-trainer-spent = { $points } points spent
ui-trainer-reset = Reset the tree ({ $price } kalds)
ui-node-trainer = Train

ui-wiki-tree-hint = Point at a skill: what it needs lights up in orange, with the level asked; what it opens, in green.
ui-wiki-tree-opens = opens

## Mastery Tree choices: a short tag, and the numbers (on hover)

ui-wiki-trait-tag-unlock = learn
ui-wiki-trait-tag-damage = +dmg
ui-wiki-trait-tag-more_damage = ++dmg
ui-wiki-trait-tag-most_damage = +++dmg
ui-wiki-trait-tag-heal = +heal
ui-wiki-trait-tag-more_heal = ++heal
ui-wiki-trait-tag-most_heal = +++heal
ui-wiki-trait-tag-effect = +effect
ui-wiki-trait-tag-more_effect = ++effect
ui-wiki-trait-tag-status = +status
ui-wiki-trait-tag-more_status = ++status
ui-wiki-trait-tag-duration = +dur
ui-wiki-trait-tag-more_duration = ++dur
ui-wiki-trait-tag-target = +target
ui-wiki-trait-tag-more_target = ++target
ui-wiki-trait-tag-hit = +blow
ui-wiki-trait-tag-more_hits = ++blow
ui-wiki-trait-tag-critical = +crit
ui-wiki-trait-tag-echo = +echo
ui-wiki-trait-tag-more_critical = ++crit
ui-wiki-trait-tag-more_echo = ++echo
ui-wiki-trait-tag-less_mp = −MP
ui-wiki-trait-tag-much_less_mp = −−MP
ui-wiki-trait-unlock = Learns the skill.
ui-wiki-skill-power = Power { $power }
ui-wiki-skill-mp = { $mp } MP
ui-wiki-trait-damage = +{ $power } power
ui-wiki-trait-more_damage = +{ $power } power
ui-wiki-trait-most_damage = +{ $power } power
ui-wiki-trait-target = +1 target, +{ $mp } MP
ui-wiki-trait-more_target = +2 targets, +{ $mp } MP
ui-wiki-trait-critical = +{ $percent }% critical chance
ui-wiki-trait-echo = +{ $percent }% echo
ui-wiki-trait-more_critical = +{ $percent }% critical chance
ui-wiki-trait-more_echo = +{ $percent }% echo
ui-wiki-trait-less_mp = −{ $mp } MP
ui-wiki-trait-much_less_mp = −{ $mp } MP
ui-wiki-trait-status = +{ $percent }% chance
ui-wiki-trait-more_status = +{ $percent }% chance
ui-wiki-trait-duration = +{ $seconds } s
ui-wiki-trait-more_duration = +{ $seconds } s
ui-wiki-trait-hit = +{ $hits } { $hits ->
    [one] blow
   *[other] blows
}, +{ $mp } MP
ui-wiki-trait-more_hits = +{ $hits } { $hits ->
    [one] blow
   *[other] blows
}, +{ $mp } MP

## Equipment slots and loot

ui-game-error-level_too_low = The hero's level is too low for that.
ui-game-error-hands_full = A two-handed weapon leaves no hand for a shield.

## Equipment kinds and loot in the wiki

ui-wiki-kind-dagger = Dagger
ui-wiki-kind-sword = Sword
ui-wiki-kind-greatsword = Greatsword
ui-wiki-kind-spear = Spear
ui-wiki-kind-axe = Axe
ui-wiki-kind-mace = Mace
ui-wiki-kind-staff = Staff
ui-wiki-kind-knuckle = Knuckles
ui-wiki-kind-katar = Katar
ui-wiki-kind-bow = Bow
ui-wiki-kind-crossbow = Crossbow
ui-wiki-kind-blowpipe = Blowpipe
ui-wiki-kind-unarmed = Unarmed
ui-wiki-kind-metal = Metal
ui-wiki-kind-leather = Leather
ui-wiki-kind-fabric = Fabric
ui-wiki-kind-heavy = Heavy shield
ui-wiki-kind-sturdy = Sturdy shield
ui-wiki-kind-light = Light shield
ui-wiki-col-kind = Kind
ui-wiki-col-buy = Buy
ui-wiki-col-sell = Sell
ui-wiki-not-sold = Not sold: only drops
ui-wiki-kalds-range = { $low }–{ $high } Kalds
ui-wiki-col-sells-for = A shop pays
ui-wiki-loot-about = Monster parts and trinkets: only worth selling, at any shop.
ui-wiki-quest-drop = { $name } (only during its mission)

## The game menu

ui-menu = Menu (M)
ui-menu-items = Items
ui-menu-skills = Skills
ui-menu-equip = Equip
ui-menu-status = Status
ui-menu-world = World map
ui-menu-wiki = Wiki
ui-menu-config = Config
ui-menu-close = Close
ui-menu-back = Back
ui-menu-level = Lv. { $level }
ui-menu-next-level = Next level
ui-menu-mastery-level = Mastery { $level }
ui-menu-pick-hero = Whose? Choose a hero.
ui-menu-switch-hint = Q / E: another hero
ui-menu-items-items = Items
ui-menu-items-loot = Loot
ui-menu-items-key = Key items
ui-menu-items-hint = ←/→ change the tab. Choose an item, then whom to use it on.
ui-menu-use-on = { $item } ({ $count }): on whom? Esc when done.
ui-menu-items-none = Nothing here.
ui-menu-equip-hint = Choose a slot to see what fits there.
ui-menu-take-off = (take it off)
ui-menu-attributes = Attributes
ui-menu-battle-stats = In battle
ui-menu-gear = Gear
ui-menu-abilities = Technics and spells
ui-game-error-guest = A guest keeps its own gear and skills.
ui-menu-guest-skills = A guest's skills, at the levels it came with: fixed while it travels with the party.
ui-menu-guest-gear = A guest wears its own gear: it cannot be changed.
ui-menu-to-go = { $percent }% - { $amount } to go
ui-menu-class = Class
ui-mp-short = { $cost } MP
ui-power = Power { $power }
ui-power-hits = Power { $power } × { $hits }
ui-skills-show-needs = Show prerequisites (L)
ui-skills-needs-hint = The skills it needs are lit, with the level each asks; walk them with the arrows. L goes back.
ui-skills-points = Mastery { $level } · { $points } points
ui-skills-keys = Arrows choose · Enter pick a level · Tab apply · C undo
ui-skills-undo = Undo
ui-skills-apply = Apply
ui-skills-hide-needs = Hide prerequisites (L)
ui-config-credits = Credits
ui-credit-game-icons = Skill icons
    .by = By Lorc, Delapouite and the other authors of
ui-credit-generaluser-gs = Instruments of the music and sound effects (GeneralUser GS)
    .by = By S. Christian Collins,
ui-volume-music = Music
ui-volume-effects = Sound effects
ui-volume-off = Off
ui-volume-percent = { $percent }%
ui-menu-vs-size = Damage vs { $size }
ui-size-small = small
ui-size-medium = medium
ui-size-large = large
ui-menu-items-equipment = Equipment
ui-menu-loot-about = Only worth selling: a shop pays { $price } Kalds for one.
ui-menu-guest = Guest
ui-menu-gear-effects = Gear effects
ui-menu-gear-effects-none = No bonus or effect.
ui-menu-size-damage = Damage by the foe's size
ui-battle-size = Size: { $size }
ui-wiki-section-instances = Places
ui-wiki-col-nodes = Points
ui-wiki-node-path = Path
ui-wiki-node-exit = Exit
ui-wiki-node-battle = Fight
ui-wiki-node-chest = Chest
ui-wiki-node-npc = Someone to talk to
ui-wiki-node-shop = Shop
ui-wiki-node-temple = Temple
ui-wiki-node-trainer = Trainer
ui-wiki-node-inn = Inn
ui-wiki-node-sealed = Closed for now
ui-wiki-node-gather = Gathering spot
ui-wiki-node-leads-to = Leads to
ui-wiki-node-scenes = Story scenes
ui-wiki-node-talks = { $name } ({ $count ->
    [one] 1 talk
   *[other] { $count } talks
})
ui-wiki-node-quests = Missions
ui-wiki-node-banter = Party conversations
ui-wiki-node-monsters = Monsters
ui-wiki-node-boss = Boss fight
ui-wiki-node-unknown = { $count ->
    [one] 1 not met yet
   *[other] { $count } not met yet
}
ui-wiki-monster-level = { $name } (Lv. { $level })
ui-wiki-node-thoughts = Look around
ui-wiki-node-unseen = { $count } not seen yet
ui-modifier-power = { $value } Power
ui-modifier-targets = { $value } Targets
ui-modifier-hits = { $value } Hits
ui-modifier-mp = { $value } MP
ui-modifier-critical = { $value }% Critical Chance
ui-modifier-echo = { $value }% Echo
ui-modifier-percent = { $value }% Effect
ui-modifier-seconds = { $value } s Duration
ui-modifier-amount = { $value } Amount
ui-modifier-statuses = { $value } Statuses
ui-shop-category-items = Items
ui-shop-category-armor = Armor
ui-shop-category-accessories = Accessories
ui-shop-category-tools = Tools
ui-shop-category-loot = Loot
ui-shop-costs = Costs { $price } Kalds
ui-shop-pays = The shop pays { $price } Kalds
ui-shop-owned = You have { $owned }
ui-shop-wearers = Can wear it: { $heroes }
ui-shop-nobody-wears = Nobody in the party can wear it.
ui-shop-loot-about = Only worth selling.
ui-shop-category-weapon-dagger = Daggers
ui-shop-category-weapon-sword = Swords
ui-shop-category-weapon-greatsword = Greatswords
ui-shop-category-weapon-spear = Spears
ui-shop-category-weapon-axe = Axes
ui-shop-category-weapon-mace = Maces
ui-shop-category-weapon-staff = Staves
ui-shop-category-weapon-knuckle = Knuckles
ui-shop-category-weapon-katar = Katars
ui-shop-category-weapon-bow = Bows
ui-shop-category-weapon-crossbow = Crossbows
ui-shop-category-weapon-blowpipe = Blowpipes
ui-shop-category-armor-metal = Metal armor
ui-shop-category-armor-leather = Leather armor
ui-shop-category-armor-fabric = Cloth armor
ui-shop-category-shield-heavy = Heavy shields
ui-shop-category-shield-sturdy = Sturdy shields
ui-shop-category-shield-light = Light shields
ui-shop-group-weapons = Weapons
ui-shop-group-armor = Armor
ui-shop-group-shields = Shields
ui-shop-group-other = Other

# Damage calculator (wiki)
ui-wiki-section-calculator = Damage calculator
ui-calc-about = What a hero of a class deals and takes, by the battle's own numbers: each step of the formula, with the roll's range, the chance to land and a critical (or an echo) apart. The monster is fresh: no buffs, no statuses.
ui-calc-class = Class
ui-calc-level = Level
ui-calc-skill = Skill used
ui-calc-basic-attack = Basic attack
ui-calc-monster = Monster
ui-calc-no-monster = Plain target (no Defense, medium)
ui-calc-gear = Equipment
ui-calc-none = —
ui-calc-attributes = Attributes
ui-calc-attributes-auto = The class's own growth
ui-calc-attributes-manual = Placed by hand
ui-calc-points-left = { $left } of { $points } points left to place
ui-calc-mastery = Mastery build
ui-calc-mastery-spent = { $spent } of { $points } Mastery points spent
ui-calc-learned = { $learned }/{ $skills }
ui-calc-skill-level = Level of { $skill }
ui-calc-level-short = Lv { $level }
ui-calc-damage = Damage
ui-calc-range = { $min }–{ $max }
ui-calc-blows = { $blows } { $blows ->
        [one] use
       *[other] uses
    }
ui-calc-never = Never
ui-calc-absorbs = Drinks it in: heals { $percent }%
ui-calc-extra = { $percent }% chance, { $damage }% damage: { $min }–{ $max }
ui-calc-steps = Step by step
ui-calc-step-attack = Attack
ui-calc-step-magic-attack = Magic Attack
ui-calc-step-power = Power
ui-calc-step-defense = Target's Defense
ui-calc-step-magic-defense = Target's Magic Defense
ui-calc-step-after = Through the defense
ui-calc-step-bonus = Bonuses (boosts, buffs, passives)
ui-calc-step-secondary = Secondary attribute
ui-calc-step-unlit = No Burn to take in
ui-calc-step-size = Weapon × size
ui-calc-step-weakness = Weakness bonus
ui-calc-step-element = Element
ui-calc-step-barrier = Barrier
ui-calc-step-cut = Spared (wards, auras, each on what is left)
ui-calc-step-damage = Damage a blow (roll ±15%)
ui-calc-step-hits = Blows
ui-calc-step-hit = Chance to land
ui-calc-step-dodge = Perfect dodge
ui-calc-step-critical = Critical
ui-calc-step-echo = Echo
ui-calc-step-to-fall = To bring it down
ui-calc-taken = What it does to you
ui-calc-taken-about = The monster's attacks against this hero, with this gear and these attributes ({ $hp } HP).
ui-calc-taken-none = It has no attack that deals damage.
ui-calc-against = Against every monster
ui-calc-against-none = No monster to show.
ui-calc-col-hp = HP
ui-calc-col-hit = Hit
ui-calc-col-critical = Critical / echo
ui-calc-col-to-fall = To bring down
ui-calc-problem-unknown = No hero of that class, or no such monster.
ui-calc-problem-skill_does_not_fit = The skill is not in the build, or does not fit this gear (a weapon kind, a shield).
ui-calc-problem-no_damage = This skill deals no damage.

# Gear effects (engine passives) and races
ui-passive-guard = Guard Chance +{ $percent }%
ui-passive-size_reading = Size Penalty −{ $points }
ui-passive-counterattack = Counterattack Chance +{ $percent }%
ui-passive-toughness = Defense +{ $defense }%, Magic Defense +{ $magicDefense }%
ui-passive-element_ward = { $element } Damage Taken −{ $percent }%
ui-passive-status_chance = Status Chance +{ $percent }%
ui-passive-status_resist = Status Resistance +{ $percent }%
ui-passive-damage_vs_afflicted = Damage on Afflicted Foes +{ $percent }%
ui-passive-damage_vs_element = Damage on { $element } Foes +{ $percent }%
ui-passive-heal_received = Healing Received +{ $percent }%
ui-passive-protective_aura = Allies' Damage Taken −{ $percent }%
ui-passive-martyrdom = Defenses Below Half HP +{ $percent }%
ui-passive-echo_chance = Echo Chance +{ $percent }%
ui-passive-status_boost = { $kind ->
        [burn] { $status } Damage +{ $percent }%
       *[other] Damage on Foes with { $status } +{ $percent }%
    }
ui-passive-damage_vs_race = Damage on { $race } +{ $percent }%
ui-passive-damage_vs_size = Damage on { $size } Foes +{ $percent }%
ui-passive-damage_vs_boss = Damage on Bosses +{ $percent }%
ui-passive-race_ward = Damage Taken from { $race } −{ $percent }%
ui-passive-ranged_ward = Ranged Damage Taken −{ $percent }%
ui-passive-auto_cast = Casts { $action } When Attacking ({ $percent }%)
ui-passive-cast_when_hit = Casts { $action } When Hit ({ $percent }%)
ui-passive-drain = { $mp ->
        [0] HP Drain { $hp }%
       *[other] { $hp ->
            [0] MP Drain { $mp }%
           *[other] HP Drain { $hp }%, MP Drain { $mp }%
        }
    }
ui-passive-thorns = Melee Damage Returned { $percent }%
ui-passive-thrift = MP Cost −{ $percent }%
ui-passive-channel = Half MP Cost Chance { $percent }%
ui-passive-triumph = { $mp ->
        [0] HP per Knockout { $hp }%
       *[other] { $hp ->
            [0] MP per Knockout { $mp }%
           *[other] HP per Knockout { $hp }%, MP { $mp }%
        }
    }
ui-passive-frailty = Damage Taken +{ $percent }%
ui-passive-misfortune = Falls into { $status } After Acting ({ $percent }%)
ui-passive-full_revival = Revived with Full HP and MP
ui-bounty = { $item } from { $race } ({ $chance })
race-humanoid = Humanoids
race-beast = Beasts
race-winged_beast = Winged Beasts
race-reptile = Reptiles
race-aquatic = Aquatics
race-insect = Insects
race-plant = Plants
race-amorphous = Amorphous
race-undead = Undead
race-spirit = Spirits
race-demon = Demons
race-celestial = Celestials
race-dragon = Dragons
race-elemental = Elementals
race-construct = Constructs
ui-wiki-stat-hpPercent = Max HP
ui-wiki-stat-mpPercent = Max MP
ui-wiki-stat-criticalDamage = Critical Damage
ui-wiki-stat-precision = Precision
ui-wiki-col-race = Race
ui-wiki-col-size = Size
ui-piece-classes = Worn by: { $classes }
ui-gear-effects = Effects
ui-gear-set = Set: { $name }
ui-gear-set-bonus = All pieces worn:
