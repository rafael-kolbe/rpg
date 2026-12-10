# Mastery Tree skills: names, what each is in the game world (`.description`,
# no numbers), its numbers and rules one per line (`.stats`, in green) and,
# for the skills whose levels raise an effect, that effect.

## Warrior

skill-blade-mastery = Blade Mastery
    .description = Years with dagger and sword make every cut land truer and bite deeper.
    .stats =
        Only daggers and swords
        Damage +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% damage, +{ $accuracy } Precision
skill-polearm-mastery = Polearm Mastery
    .description = Long drills with the spear teach the body its reach and the timing of the thrust.
    .stats =
        Only spears
        Damage +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% damage, +{ $accuracy } Precision
skill-axe-mastery = Axe Mastery
    .description = Swinging the axe until its weight becomes part of the arm.
    .stats =
        Only axes
        Damage +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% damage, +{ $accuracy } Precision
skill-impact-mastery = Impact Mastery
    .description = Trains the arm to put the whole body behind every crushing blow.
    .stats =
        Only maces, knuckles, plain staves
        Damage +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% damage, +{ $accuracy } Precision
skill-true-strike = True Strike
    .description = A blow aimed so true that no foe can slip aside from it.
    .stats =
        Never misses
        Ignores Evasion
skill-size-reading = Size Reading
    .description = Teaches the eye to fit any weapon to any foe, big or small.
    .stats =
        Any weapon, any foe
        Size penalty −{ $points } points
    .effect = size penalties { $points } points smaller
skill-smashing-blow = Smashing Blow
    .description = A heavy, crushing blow that can leave the foe reeling.
    .stats =
        Stun chance { $percent }%
        Stun { $seconds } s
    .effect = +{ $seconds } s of stun
skill-master-art = Master's Art
    .description = The weapon master's blow, where every year spent with the weapon in hand shows.
    .stats =
        Power +{ $per } per mastery level
        Mastery of the weapon held
        Ignores the foe's size
skill-heavy-strike = Heavy Strike
    .description = A strong, plain blow.
skill-provoke = Provoke
    .description = Taunts a foe until it has eyes only for the Warrior.
    .stats =
        Provoke chance { $percent }%
        Provoked { $seconds } s
        Goes past a Cover
    .effect = +{ $seconds } s
skill-iron-skin = Iron Skin
    .description = Toughens the body until blows glance off hardened skin.
    .stats =
        Defense +{ $percent }%
    .effect = +{ $percent }% Defense
skill-twin-cleave = Twin Cleave
    .description = Two quick cuts on the same foe, one right after the other.
skill-armor-break = Armor Break
    .description = A blow aimed at the foe's armor, cracking it so later blows sink deeper.
    .stats =
        Break chance { $percent }%
        Break −6% Defense per stack
        Up to 5 stacks
        Lasts the whole battle
skill-battle-cry = Battle Cry
    .description = A war shout that fires up the fighting spirit.
    .stats =
        Physical damage +{ $percent }%
        Lasts { $seconds } s
    .effect = +{ $percent }% more physical damage
skill-devastating-blow = Devastating Blow
    .description = The Warrior's heaviest blow, thrown with the whole body behind it.
    .stats =
        Ignores Guard and Barrier
skill-elemental-cut = Elemental Cut
    .description = A cut that carries the element of the weapon.
    .stats =
        Magic adds to its power
        Needs an elemental weapon
skill-elemental-affinity = Elemental Affinity
    .description = Attunes the body to the weapon's element, so it flows stronger through each blow.
    .stats =
        Weapon's element damage +{ $percent }%
    .effect = +{ $percent }% damage of the weapon's element
skill-elemental-charge = Elemental Charge
    .description = A strong charge wrapped in the element of the weapon.
    .stats =
        Magic adds to its power
        Needs an elemental weapon
skill-elemental-ward = Elemental Ward
    .description = Living with the weapon's element teaches the body to shrug it off.
    .stats =
        Damage taken of weapon's element −{ $percent }%
    .effect = −{ $percent }% damage taken of the weapon's element
skill-discipline = Discipline
    .description = Steady training of the mind deepens the well of inner energy.
    .stats =
        Max MP +{ $percent }%
    .effect = +{ $percent }% max MP
skill-cutting-wave = Cutting Wave
    .description = Swings the weapon to send a wave of its element through the air at a distant foe.
    .stats =
        Reaches flying foes
        Needs an elemental weapon
skill-resonant-blade = Resonant Blade
    .description = A blow whose element rings out against a foe weak to it.
    .stats =
        Damage on a weakness +{ $percent }%
        Needs an elemental weapon
    .effect = +{ $percent }% more on a weakness
skill-elemental-tempest = Elemental Tempest
    .description = A storm of blows of the weapon's element, falling on foes at random.
    .stats =
        Random foes, maybe one twice
        Needs an elemental weapon
skill-disarm = Disarm
    .description = A blow at the foe's weapon hand that saps the strength of its attacks.
    .stats =
        Weaken chance { $percent }%
        Foe's physical damage −20%
        Weakened { $seconds } s
    .effect = +{ $seconds } s weakened
skill-onslaught = Onslaught
    .description = A rushing blow that leaves the Warrior already moving toward the next.
    .stats =
        Gauge restarts at { $percent }%
    .effect = gauge starts +{ $percent }% fuller
skill-battle-vigor = Battle Vigor
    .description = Hard training builds a body that takes more punishment before falling.
    .stats =
        Max HP +{ $percent }%
    .effect = +{ $percent }% max HP
skill-counterattack = Counterattack
    .description = Conditions the mind to always repay an attacker with a blow when struck.
    .stats =
        Counter +{ $percent }%
    .effect = { $percent }% chance
skill-elemental-seal = Elemental Seal
    .description = Marks a foe so the element of the Warrior's weapon cuts deeper into it, whoever strikes.
    .stats =
        Weapon's element damage +{ $percent }%
        From any attacker
        Mark { $seconds } s
        Needs an elemental weapon
    .effect = +{ $percent }% from that element

skill-sundering-blow = Sundering Blow
    .description = A blow that finds the gaps in the foe's armor.
    .stats =
        Defense ignored { $percent }%
    .effect = +{ $percent }% of Defense ignored
skill-spellbreaker = Spellbreaker
    .description = A blow that shatters the magic shielding the foe.
    .stats =
        Strip a buff chance { $percent }%
skill-study-foe = Study the Foe
    .description = Watches a foe closely and lays bare the gaps in its guard for everyone.
    .stats =
        Damage taken +{ $percent }%
        From any attacker
        Lasts { $seconds } s
    .effect = +{ $percent }% damage taken
skill-takedown = Takedown
    .description = A leaping blow that reaches a foe in the air and brings it crashing down.
    .stats =
        Reaches flying foes
        Ends Flight
skill-sweeping-blow = Sweeping Blow
    .description = A wide swing that strikes every foe within reach.
skill-second-wind = Second Wind
    .description = Each foe that falls fills the Warrior with fresh breath.
    .stats =
        Heal on a knockout { $percent }% max HP
    .effect = { $percent }% of max HP on a knockout
skill-steadfast-cry = Steadfast Cry
    .description = A rallying shout that steels the whole party against blows and ill effects.
    .stats =
        Whole party
        Defense +{ $percent }%
        Magic Defense +{ $percent }%
        Hostile status chance −{ $percent }%
        Lasts { $seconds } s
    .effect = +{ $percent }% Defense and status resistance
skill-ethereal-cut = Ethereal Cut
    .description = A cut that slips through whichever guard is weaker, armor or ward against magic.
    .stats =
        Hits lower of Def. and Magic Def.

## Archer

skill-precise-shot = Precise Shot
    .description = Draws slowly and looses one well-aimed arrow at a single foe.
    .stats =
        Critical chance +15%
        Element of the arrow
skill-bow-mastery = Bow Mastery
    .description = Years at the bow train the hand to draw harder and the eye to find the mark.
    .stats =
        Only bows
        Damage +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% damage, +{ $accuracy } Precision
skill-double-arrow = Double Arrow
    .description = Nocks two arrows at once and looses them together at the same foe.
    .stats =
        All arrows on one foe
skill-arrow-rain = Arrow Rain
    .description = Looses a fan of arrows into the sky that come down among the foes.
    .stats =
        Random foes
        Each extra target: +1 arrow
skill-piercing-arrow = Piercing Arrow
    .description = A shot drawn so hard the arrow passes through its target and into the foe beside it.
    .stats =
        Defense ignored 30%
        Hits the foe beside the target
skill-eagle-eye = Eagle Eye
    .description = Steadies the breath and narrows the gaze until every weak spot stands out.
    .stats =
        Only the Archer
        Critical chance +{ $percent }%
        Precision +{ $accuracy }
        Duration { $seconds } s
        Any weapon
    .effect = +{ $percent }% critical chance, +{ $accuracy } Precision
skill-celestial-rain = Celestial Rain
    .description = Empties the quiver into the sky; the arrows fall like stars on the foes below.
    .stats =
        Element of the arrow
        Random foes, may repeat
skill-heavy-bolt = Heavy Bolt
    .description = Cranks the crossbow to its limit and fires a heavy bolt.
skill-crossbow-mastery = Crossbow Mastery
    .description = Practice with the crossbow makes loading quick and the aim steady.
    .stats =
        Only crossbows
        Damage +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% damage, +{ $accuracy } Precision
skill-double-bolt = Double Bolt
    .description = Loads two bolts side by side and fires both at once at the same foe.
    .stats =
        All bolts on one foe
skill-quick-reload = Quick Reload
    .description = Falls into a rhythm where the hands reload without thinking.
    .stats =
        Only the Archer
        ATB speed +{ $percent }%
        Duration { $seconds } s
        Any weapon
    .effect = gauge +{ $percent }% faster
skill-piercing-bolt = Piercing Bolt
    .description = A bolt with a hardened tip that cracks the foe's armor.
    .stats =
        Break chance { $percent }%
skill-steady-aim = Steady Aim
    .description = Plants the feet and lets the world go still before each shot.
    .stats =
        Only the Archer
        Damage +{ $percent }%
        Duration { $seconds } s
        Any weapon
    .effect = +{ $percent }% damage
skill-triple-volley = Triple Volley
    .description = Fires bolt after bolt into the same foe without lowering the crossbow.
    .stats =
        All bolts on one foe
skill-ballista = Ballista
    .description = Fires the heaviest bolt, one that punches through armor.
    .stats =
        Ignores { $percent }% of Defense
skill-poison-dart = Poison Dart
    .description = Blows a dart dipped in venom.
    .stats =
        Poison chance { $percent }%
        Poison { $seconds } s
    .effect = poison +{ $seconds } s
skill-blowpipe-mastery = Blowpipe Mastery
    .description = Practice with the blowpipe trains the breath to send each dart true and deep.
    .stats =
        Only blowpipes
        Status chance +{ $percent }%
        Precision +{ $accuracy }
    .effect = +{ $percent }% status chance, +{ $accuracy } Precision
skill-sleep-dart = Sleep Dart
    .description = Blows a dart laced with a drowsy sap.
    .stats =
        Sleep chance { $percent }%
        Sleep { $seconds } s
    .effect = sleep +{ $seconds } s
skill-silence-dart = Silence Dart
    .description = Blows a dart whose venom numbs the throat.
    .stats =
        Silence chance { $percent }%
        Silence { $seconds } s
    .effect = silence +{ $seconds } s
skill-paralysis-dart = Paralysis Dart
    .description = Blows a dart whose venom locks the muscles.
    .stats =
        Paralysis chance { $percent }%
        Paralysis { $seconds } s
    .effect = paralysis +{ $seconds } s
skill-exhaust-dart = Exhaust Dart
    .description = Blows a dart whose venom drains the foe's strength.
    .stats =
        Exhaust chance { $percent }%
        Exhaust { $seconds } s
    .effect = exhaust +{ $seconds } s
skill-camouflage = Camouflage
    .description = Blends into the surroundings so foes lose track of the Archer.
    .stats =
        Only the Archer
        Chance to be picked { $percent }%
        Duration { $seconds } s
        Any weapon
    .effect = picked at { $fewer } points less of the usual chance
skill-toxic-cocktail = Toxic Cocktail
    .description = Blows a dart soaked in a mix of every venom in the pouch.
    .stats =
        Statuses tried { $statuses }
        Chance each { $percent }%
        Drawn from the blowpipe's
        (poison, sleep, silence,
        paralysis, exhaust)
    .effect = +{ $statuses } status
skill-explosive-arrow = Explosive Arrow
    .description = Looses an arrow that bursts on impact, catching the foes nearby.
    .stats =
        Element of the arrow
        Each extra target: +1 foe beside
skill-light-step = Light Step
    .description = Moves on the balls of the feet, ready to slip aside from any blow.
    .stats =
        Only the Archer
        Evasion +{ $percent }
        Duration { $seconds } s
        Any weapon
    .effect = +{ $percent } Evasion
skill-serrated-bolt = Serrated Bolt
    .description = Fires a bolt with a barbed head that tears the wound open.
    .stats =
        Bleeding chance { $percent }%
        Bleeding { $seconds } s
    .effect = +{ $seconds } s of bleeding
skill-plague-dart = Plague Dart
    .description = Blows a dart carrying a sickness that breaks the foe's natural defenses.
    .stats =
        Disease chance { $percent }%
        Disease { $seconds } s
        Luck no longer resists statuses
        Immunities still take { $share }%
    .effect = +{ $percent }% of the time against an immunity
skill-patient-hunter = Patient Hunter
    .description = Trains the hunter to wait for the prey to weaken, then strike harder.
    .stats =
        Damage vs. hostile status +{ $percent }%
    .effect = +{ $percent }% damage

skill-homing-arrow = Homing Arrow
    .description = Looses an arrow that bends in flight toward its mark.
    .stats =
        Never misses
        Ignores Guard and Barrier
skill-mark-prey = Mark the Prey
    .description = Marks a foe so the whole party knows where to aim from afar.
    .stats =
        Ranged damage taken +{ $percent }%
        From anyone
        Mark { $seconds } s
        Any weapon
    .effect = +{ $percent }% damage taken from afar
skill-keen-eye = Keen Eye
    .description = Trains the eye to catch the gap in a foe's guard.
    .stats =
        Critical chance +{ $percent }%
        Any weapon
    .effect = +{ $percent }% critical chance
skill-stunning-bolt = Stunning Bolt
    .description = Fires a heavy bolt that knocks the breath out of the foe.
    .stats =
        Stun chance { $percent }%
        Stun 3 s
skill-corrosive-dart = Corrosive Dart
    .description = Blows a dart of acid that eats away at the foe's armor.
    .stats =
        Break chance { $percent }%
        Defense −6% per stack
        Up to 5 stacks
        Lasts the whole battle

## Paladin

skill-shield-mastery = Shield Mastery
    .description = Years behind a shield teach the Paladin to meet every blow with it, steel or spell.
    .stats =
        Defense +{ $percent }%
        Magic Defense +{ $percent }%
        Needs a shield
    .effect = +{ $percent }% Defense and Magic Defense
skill-cover = Cover
    .description = The Paladin watches over the party and steps in front of blows meant for an ally.
    .stats =
        Cover { $seconds } s
        Chance to take the blow { $percent }%
    .effect = +{ $seconds } s
skill-heavy-armor = Heavy Armor
    .description = The body grows used to the weight of plate and holds up under far more punishment.
    .stats =
        Max HP +{ $percent }%
    .effect = +{ $percent }% max HP
skill-shield-block = Shield Block
    .description = The Paladin raises the shield just in time to turn part of a blow aside.
    .stats =
        Block chance { $percent }%
        Blocked blow: half damage
        Physical blows only
        Needs a shield
    .effect = { $percent }% chance
skill-shield-bash = Shield Bash
    .description = The Paladin slams the shield into a foe, hard enough to leave it reeling.
    .stats =
        Stun chance { $percent }%
        Stun { $seconds } s
        Vitality adds to the blow
    .effect = +{ $seconds } s of stun
skill-fortress = Fortress
    .description = The Paladin plants the feet and closes every gap in the guard.
    .stats =
        Defense +{ $percent }%
        Magic Defense +{ $percent }%
        Duration { $seconds } s
        Self only
    .effect = +{ $percent }% Defense and Magic Defense
skill-redemption = Redemption
    .description = The Paladin swears to bear an ally's wounds, and every blow the ally takes lands on the Paladin instead.
    .stats =
        Duration { $seconds } s
        Ally's damage goes to the Paladin
        As the ally's Defense lets through
        One ally, never the Paladin
        Does not stack
    .effect = the Paladin takes { $percent }% less of it
skill-holy-light = Holy Light
    .description = The Paladin calls down a beam of Holy light on a foe.
skill-devotion = Devotion
    .description = Faith sharpens every prayer and every strike made in the light's name.
    .stats =
        Holy damage +{ $percent }%
    .effect = +{ $percent }% Holy damage
skill-sacred-weapon = Sacred Weapon
    .description = The Paladin consecrates the weapon, and every strike it lands burns with Holy light.
    .stats =
        Attack and technics: Holy
        Holy damage +{ $percent }%
        Duration { $seconds } s
        Self only
    .effect = +{ $percent }% Holy damage
skill-holy-blade = Holy Blade
    .description = The Paladin strikes with a blade wreathed in Holy light.
    .stats =
        Magic adds to the blow
skill-judgment = Judgment
    .description = The Paladin passes Holy judgment on a foe, and the light strikes it down.
    .stats =
        Damage on a weakness +30%
skill-consecration = Consecration
    .description = The Paladin hallows the ground under a foe, and the Holy light chokes its voice.
    .stats =
        Silence chance { $percent }%
        Silence { $seconds } s
    .effect = +{ $seconds } s of silence
skill-divine-judgment = Divine Judgment
    .description = The Paladin brings down the full weight of Holy judgment, the heaviest strike the light knows.
skill-grace = Grace
    .description = The Paladin prays over its own wounds, and the light mends them deeply.
    .stats =
        Self only
skill-blessed-vigor = Blessed Vigor
    .description = A body blessed by faith takes in every cure more fully, whoever gives it.
    .stats =
        Healing received +{ $percent }%
        From any source
    .effect = +{ $percent }% healing received
skill-resolve = Resolve
    .description = A will tempered by faith shrugs off whatever tries to poison, bind or break it.
    .stats =
        Hostile status chance −{ $percent }%
    .effect = −{ $percent }% chance of hostile statuses
skill-mending = Mending
    .description = A simple prayer that closes an ally's lighter wounds, for when nothing else is left.
skill-blessing = Blessing
    .description = The Paladin's blessing hardens body and spirit beyond their natural limits.
    .stats =
        Vitality +{ $points }
        Spirit +{ $points }
        Can go past 255
        Duration { $seconds } s
    .effect = +{ $points } Vitality and Spirit
skill-reflect-shield = Reflecting Shield
    .description = A ward of light around the Paladin throws part of every blow back at whoever struck.
    .stats =
        Damage reflected { $percent }%
        Reflected as Neutral damage
        Duration { $seconds } s
        Self only
    .effect = +{ $percent }% reflected
skill-aegis = Aegis
    .description = The Paladin's last vow: when death comes, the light holds it back, at a price paid in strength of mind.
    .stats =
        MP drain −{ $drain } every 5 s
        Lasts until it saves the Paladin
        Cannot be ended
        Self only
        Killing blow leaves 1 HP
        The rest of that action deals 0
        Per save: starting max MP −{ $percent }%
        Lost for the rest of the battle
        Third save: no max MP, Death
    .effect = −{ $drain } MP drained every 5 s
skill-protective-aura = Protective Aura
    .description = The Paladin's presence steadies the party, and blows land softer on those at its side.
    .stats =
        Allies' damage taken −{ $percent }%
        While the Paladin stands
    .effect = allies take −{ $percent }% damage
skill-unbreakable-oath = Unbreakable Oath
    .description = The Paladin swears an oath nothing can bend, and body and will hold firm against all.
    .stats =
        Immune to hostile statuses
        Damage taken −{ $percent }%
        Duration { $seconds } s
        Self only
    .effect = −{ $percent }% damage taken
skill-martyrdom = Martyrdom
    .description = The closer the Paladin comes to falling, the harder faith holds the guard.
    .stats =
        Defense +{ $percent }%
        Magic Defense +{ $percent }%
        Below half HP
    .effect = +{ $percent }% Defense and Magic Defense
skill-purifying-strike = Purifying Strike
    .description = A Holy strike that burns away the blessings a foe hides behind.
    .stats =
        Chance to remove a buff { $percent }%
skill-light-lance = Light Lance
    .description = The Paladin hurls a lance of Holy light that pierces through the foes behind.
    .stats =
        Ignores Guard and Barrier
        Each extra target: one foe behind
skill-blinding-flash = Blinding Flash
    .description = The Paladin lets loose a burst of Holy light that sears a foe's eyes.
    .stats =
        Blind chance { $percent }%
        Blindness { $seconds } s
        Attacks and technics miss far more
        Spells are not hindered
    .effect = +{ $seconds } s of blindness
skill-bane-of-darkness = Bane of Darkness
    .description = The Paladin's faith burns hottest against creatures of darkness.
    .stats =
        Damage vs Dark foes +{ $percent }%
    .effect = +{ $percent }% damage on Dark foes

skill-meditation = Meditation
    .description = The Paladin steadies the breath and gathers the mind's strength back.
    .stats =
        MP +{ $amount }
    .effect = +{ $amount } MP
skill-merciful-blade = Merciful Blade
    .description = Every wound the Paladin's blade opens gives a little life back to the Paladin.
    .stats =
        Physical damage as HP { $percent }%
    .effect = { $percent }% of the damage as HP
skill-serene-prayer = Serene Prayer
    .description = A quiet prayer settles the whole party's minds and slowly renews their strength.
    .stats =
        Max MP per pulse +{ $percent }%
        Pulse every 3 s
        Duration { $seconds } s
        Whole party
    .effect = +{ $percent }% of max MP a pulse
skill-purification = Purification
    .description = The Paladin's touch drives out what afflicts an ally and soothes the wound left behind.
    .stats =
        Cures hostile statuses
        Except Break and Death
        Heals a little
skill-balm = Balm
    .description = A gentle light spreads over the party and eases everyone's wounds.
    .stats =
        Heals every ally
skill-restoring-light = Restoring Light
    .description = A warm light lingers over the party, closing wounds little by little.
    .stats =
        Regen { $seconds } s
        Max HP every 3 s +5%
        Whole party
    .effect = +{ $seconds } s
skill-sacred-veil = Sacred Veil
    .description = A veil of light wraps an ally and turns aside the curses meant for it.
    .stats =
        Charges +{ $charges }
        Each stops one hostile status
        Up to 4 charges
    .effect = +{ $charges } { $charges ->
        [one] charge
       *[other] charges
    }

## Mage

skill-fire-bolt = Fire Bolt
    .description = The mage hurls a bolt of fire at a foe.
    .stats =
        Element: Fire
skill-fire-mastery = Fire Mastery
    .description = Trains the mind to shape fire and lava with more force.
    .stats =
        Fire and Lava damage +{ $percent }%
    .effect = +{ $percent }% Fire and Lava damage
skill-fire-burst = Fire Burst
    .description = Bursts of fire go off one after another on a single foe.
    .stats =
        Element: Fire
skill-explosion = Explosion
    .description = A heavy blast of fire that can catch the foes standing beside the target.
    .stats =
        Also hits a foe beside it
        Element: Fire
        Each extra target: a foe beside it
skill-eruption = Eruption
    .description = Lava bursts up from the ground under a foe and can set it burning.
    .stats =
        Burn chance { $percent }%
        Burn { $seconds } s
        Burn every 3 s: { $burn }% of (200 + 2× level + 3× Magic) Fire
        Foe's Magic Defense softens Burn
        Burn lowers Magic Defense
    .effect = +{ $burn } burn damage each time
skill-combustion = Combustion
    .description = The mage's flames cling and eat deeper into whatever they burn.
    .stats =
        Burn damage +{ $percent }%
        Burn lowers Magic Defense more
    .effect = +{ $percent }% burn
skill-volcano = Volcano
    .description = The ground opens and blasts of lava rain down across the battlefield.
    .stats =
        Element: Lava
        Each hit strikes a random foe
        Burn chance { $percent }%
        Burn { $seconds } s
skill-water-bolt = Water Bolt
    .description = The mage fires a jet of water at a foe.
    .stats =
        Element: Water
skill-water-mastery = Water Mastery
    .description = Trains the mind to shape water and ice with more force.
    .stats =
        Water and Ice damage +{ $percent }%
    .effect = +{ $percent }% Water and Ice damage
skill-tidal-pulse = Tidal Pulse
    .description = Wave after wave crashes over a single foe.
skill-torrent = Torrent
    .description = A torrent of water slams a foe and can drag at its steps, catching those beside it.
    .stats =
        Element: Water
        Slow chance { $percent }%
        Slow { $seconds } s
        Each extra target: a foe beside it
skill-ice-shard = Ice Shard
    .description = A shard of ice pierces a foe and can lock it in frost, brittle to the next blow.
    .stats =
        Element: Ice
        Freeze chance { $percent }%
        Freeze 20 s
        Frozen: the gauge stops
        Next blow taken: triple damage
skill-glacial-heart = Glacial Heart
    .description = Trains the mind to strike hardest at the moment the ice shatters.
    .stats =
        Blow that breaks a freeze +{ $percent }%
    .effect = +{ $percent }% on a frozen foe
skill-blizzard = Blizzard
    .description = A howling storm of ice sweeps across the battlefield.
    .stats =
        Element: Ice
        Each hit strikes a random foe
        Freeze chance { $percent }%
skill-wind-bolt = Wind Bolt
    .description = The mage cuts a foe with a blade of wind.
    .stats =
        Element: Wind
skill-wind-mastery = Wind Mastery
    .description = Trains the mind to shape wind and lightning with more force.
    .stats =
        Wind and Lightning damage +{ $percent }%
    .effect = +{ $percent }% Wind and Lightning damage
skill-cyclone = Cyclone
    .description = Gust after gust batters a single foe.
skill-gale = Gale
    .description = A gale tears into a foe and can catch those beside it.
    .stats =
        Gauge restarts at 30%
        Each extra target: a foe beside it
skill-thunderbolt = Thunderbolt
    .description = A bolt of lightning strikes a foe and can leave it charged, lashing its allies whenever it is hit.
    .stats =
        Element: Lightning
        Electrify chance { $percent }%
        Electrified 60 s
        Each blow it takes: a strike on another foe at random
        Strike uses the Mage's Magic
skill-conductivity = Conductivity
    .description = Trains the mind to drive more force through the lightning a charged foe sheds.
    .stats =
        Electrified strikes +{ $percent }%
    .effect = +{ $percent }% on electrified strikes
skill-thunderstorm = Thunderstorm
    .description = A storm breaks overhead and lightning falls across the battlefield.
    .stats =
        Element: Lightning
        Each hit strikes a random foe
        Electrify chance { $percent }%
skill-stone-bolt = Stone Bolt
    .description = The mage hurls a stone torn from the earth at a foe.
    .stats =
        Element: Earth
skill-earth-mastery = Earth Mastery
    .description = Trains the mind to shape earth and shadow with more force.
    .stats =
        Earth and Shadow damage +{ $percent }%
    .effect = +{ $percent }% Earth and Shadow damage
skill-stone-spikes = Stone Spikes
    .description = Spikes of stone burst up from the ground under a single foe.
    .stats =
        Element: Earth
skill-quake = Quake
    .description = The ground shakes under a foe and can crack its guard, reaching those beside it.
    .stats =
        Break chance { $percent }%
        Each extra target: a foe beside it
skill-shadow-grasp = Shadow Grasp
    .description = Hands of shadow seize a foe and can bind it to the others they hold, so a wound to one is felt by all.
    .stats =
        Element: Shadow
        Shadow Bind chance { $percent }%
        Shadow Bind 60 s
        Damage shared to bound foes { $share }%
        −10% for each later blow of the same action
    .effect = +{ $share }% of the damage shared
skill-deep-bond = Deep Bond
    .description = Trains the mind to strike hardest at foes held by shadow.
    .stats =
        Damage on Shadow Bind foes +{ $percent }%
    .effect = +{ $percent }% on bound foes
skill-abyss = Abyss
    .description = Waves of shadow rise from the deep and roll across the battlefield.
    .stats =
        Element: Shadow
        Each hit strikes a random foe
        Shadow Bind chance { $percent }%
skill-vast-mind = Vast Mind
    .description = Study widens the mind, so it holds more magical energy.
    .stats =
        Max MP +{ $percent }%
    .effect = +{ $percent }% max MP
skill-mana-drain = Mana Drain
    .description = The mage pulls magical energy out of a foe and takes it in.
    .stats =
        MP taken { $amount }
        Half from a boss
        A drained boss resists another drain for a while
    .effect = +{ $amount } MP drained
skill-arcane-barrier = Arcane Barrier
    .description = The mage raises a shell of arcane force around themself, fed by their own energy.
    .stats =
        Self only
        Damage taken −{ $percent }%
        Duration { $seconds } s
        MP drained { $drain } every 5 s
    .effect = −{ $drain } MP drained every 5 s
skill-mana-transfer = Mana Transfer
    .description = The mage pours their own magical energy into an ally.
    .stats =
        MP given { $amount }
    .effect = +{ $amount } MP given
skill-arcane-focus = Arcane Focus
    .description = The mage gathers their whole mind on the spell at hand.
    .stats =
        Self only
        Magic damage +{ $percent }%
        Duration { $seconds } s
    .effect = +{ $percent }% magical damage
skill-mind-elevation = Mind Elevation
    .description = The mage lifts an ally's mind, sharpening their magic.
    .stats =
        Magic +{ $points }
        Duration { $seconds } s
    .effect = +{ $points } Magic
skill-resonance = Resonance
    .description = Trains the mind to let each spell ring on and cast itself again.
    .stats =
        Echo chance +{ $percent }%
    .effect = +{ $percent }% echo chance
skill-meteor-shower = Meteor Shower
    .description = The mage calls stones down from the sky to pound the battlefield.
    .stats =
        Element: Neutral
        Each hit strikes a random foe
        Stun chance { $percent }%
        Stun { $seconds } s
skill-ember-aura = Ember Aura
    .description = The mage wraps in embers, guarding and striking with it while their fire and lava spells grow fiercer.
    .stats =
        Self only
        Duration { $seconds } s
        Defends and strikes with Fire
        Fire and Lava spells +{ $percent }%
        One aura at a time
    .effect = +{ $percent }% damage
skill-tide-aura = Tide Aura
    .description = The mage wraps in the tide, guarding and striking with it while their water and ice spells grow fiercer.
    .stats =
        Self only
        Duration { $seconds } s
        Defends and strikes with Water
        Water and Ice spells +{ $percent }%
        One aura at a time
    .effect = +{ $percent }% damage
skill-gale-aura = Gale Aura
    .description = The mage wraps in the wind, guarding and striking with it while their wind and lightning spells grow fiercer.
    .stats =
        Self only
        Duration { $seconds } s
        Defends and strikes with Wind
        Wind and Lightning spells +{ $percent }%
        One aura at a time
    .effect = +{ $percent }% damage
skill-stone-aura = Stone Aura
    .description = The mage wraps in stone, guarding and striking with it while their earth and shadow spells grow fiercer.
    .stats =
        Self only
        Duration { $seconds } s
        Defends and strikes with Earth
        Earth and Shadow spells +{ $percent }%
        One aura at a time
    .effect = +{ $percent }% damage
skill-ignite = Ignite
    .description = A blast of fire that sets a burning foe's flames off all at once.
    .stats =
        Element: Fire
        Ends the foe's Burn
        Adds { $percent }% of the Burn left
        No Burn: half damage
    .effect = +{ $percent }% of the Burn left
skill-healing-mist = Healing Mist
    .description = A soft mist settles over an ally, closing wounds and soothing them for a while.
    .stats =
        Heals a little
        Regen 30 s
skill-updraft = Updraft
    .description = A rising wind lifts an ally, quickening their next turns.
    .stats =
        Impetus charges { $charges }
        Each: one ATB fill at 2× speed
        Counts from the next empty gauge (the caster's own at once)
        Up to 4 charges
    .effect = +{ $charges } { $charges ->
        [one] charge
       *[other] charges
    }
skill-stoneskin = Stoneskin
    .description = The mage hardens an ally's skin like stone against blows.
    .stats =
        Barrier { $seconds } s
        Physical damage taken −50%
    .effect = +{ $seconds } s
skill-channeling = Channeling
    .description = Trains the mind to draw the same spell from less magical energy.
    .stats =
        Half MP cost chance { $percent }%
    .effect = { $percent }% chance of half MP
