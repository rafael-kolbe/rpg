//! A tiny world for unit tests.
//!
//! `field`: `home` (temple) —100%— `road` — `gate` (fight: one slime; the
//! win sets `gate-won` and makes `bea` join) and `road` — `chest`,
//! `road` — `elder` (NPC), `road` — `shop`, `road` — `secret` (trail needs
//! `gate-won`), `road` — `stairs` (exit to `cave/entry`). `chest` plays the
//! `found-chest` scene on first arrival.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use engine::{
    ActionCategory, ActionDef, ActionId, Ai, AiAct, AiPhase, AiProfile, AiRule, Attributes,
    CombatantSetup, Condition as AiCondition, Effect, ItemDef, ItemId, Stats, TargetPick,
    TargetRule,
};

use crate::World;
use crate::def::{
    BoxDef, ChoiceDef, ClassDef, Condition, DialogueDef, EncounterGroup, EquipmentDef, EventDef,
    HeroDef, InstanceDef, MonsterDef, NodeDef, NodeKind, QuestDef, QuestEvent, QuestGoal, Rank,
    RankReward, ShopDef, Slot, StartDef, StoryEffect, TalkDef, Targets, Terrain, ThoughtsDef,
    ToolDef, TrailDef, WorldDef,
};
use crate::ids::{
    BoxId, ClassId, DialogueId, EquipmentId, Flag, HeroId, InstanceId, MonsterId, MusicId, NodeId,
    Position, QuestId, QuestItemId, RegionId, ShopId, ToolId,
};

pub(crate) fn position(instance: &str, node: &str) -> Position {
    Position {
        instance: InstanceId::new(instance),
        node: NodeId::new(node),
    }
}

fn ai() -> AiProfile {
    AiProfile {
        phases: vec![AiPhase {
            from_hp_percent: 100,
            rules: vec![AiRule {
                when: AiCondition::Always,
                weight: 1,
                act: AiAct::Attack,
                target: TargetPick::RandomOpponent,
            }],
        }],
    }
}

fn node(x: u16, kind: NodeKind) -> NodeDef {
    NodeDef {
        x,
        y: 500,
        label: None,
        kind,
        when: Condition::default(),
        events: Vec::new(),
        thoughts: Vec::new(),
        banter: Vec::new(),
    }
}

fn trail(a: &str, b: &str, chance: u8) -> TrailDef {
    TrailDef {
        a: NodeId::new(a),
        b: NodeId::new(b),
        chance,
        encounters: (1..=4)
            .map(|count| EncounterGroup {
                weight: 1,
                monsters: vec![MonsterId::new("slime"); count],
                when: Condition::default(),
            })
            .collect(),
        when: Condition::default(),
        closed_notice: None,
        closed_scene: None,
    }
}

fn flag(name: &str) -> Flag {
    Flag::new(name)
}

fn actions() -> BTreeMap<ActionId, ActionDef> {
    let attack = ActionId::new("attack");
    BTreeMap::from([
        (
            attack,
            ActionDef {
                category: ActionCategory::Attack,
                target: TargetRule::SingleEnemy,
                mp_cost: 0,
                mp_per_target: false,
                also: None,
                melee: false,
                hits: 1,
                secondary: None,
                shape: engine::Shape::default(),
                effect: Effect::PhysicalDamage {
                    power: 16,
                    element: None,
                },
            },
        ),
        (
            ActionId::new("potion"),
            ActionDef {
                category: ActionCategory::Item,
                target: TargetRule::SingleAlly,
                mp_cost: 0,
                mp_per_target: false,
                also: None,
                melee: false,
                hits: 1,
                secondary: None,
                shape: engine::Shape::default(),
                effect: Effect::RestoreHp {
                    amount: 100,
                    up_to: None,
                },
            },
        ),
    ])
}

/// A class pool of `base` and `level` (Vitality or Spirit weigh nothing).
fn pool(base: f64, level: f64) -> crate::def::Pool {
    let number = |n: f64| crate::def::Hundredths::try_from(n).expect("a pool number");
    crate::def::Pool {
        base: number(base),
        level: number(level),
        multiplier: number(0.0),
    }
}

fn class() -> ClassDef {
    // Vitality and Spirit stay at 1 and weigh nothing, so HP is 100 at
    // level 1 and MP always 10; the story places no points.
    let targets = Targets {
        strength: 10,
        dexterity: 10,
        agility: 10,
        vitality: 1,
        magic: 10,
        spirit: 1,
        luck: 10,
    };
    ClassDef {
        hp: pool(0.0, 100.0),
        mp: pool(10.0, 0.0),
        curve: targets,
        story: targets,
        ranged: false,
        attack: ActionId::new("attack"),
        build: Vec::new(),
        gambits: Vec::new(),
        gear: crate::def::ClassGear {
            armor: None,
            shields: Vec::new(),
            weapons: vec![engine::WeaponKind::Sword, engine::WeaponKind::Dagger],
        },
        defense: crate::def::ClassDefense {
            vitality: crate::def::Hundredths::try_from(1.0).unwrap(),
            spirit: crate::def::Hundredths::try_from(1.0).unwrap(),
        },
    }
}

fn slime() -> MonsterDef {
    let attack = ActionId::new("attack");
    let potion = ItemId::new("potion");
    MonsterDef {
        battle: CombatantSetup {
            name: "monster-slime".to_owned(),
            stats: Stats {
                level: 1,
                max_hp: 10,
                max_mp: 1,
                attributes: Attributes {
                    strength: 1,
                    dexterity: 1,
                    agility: 1,
                    vitality: 1,
                    magic: 1,
                    spirit: 1,
                    luck: 1,
                },
                equipment: engine::Equipment::default(),
                defense_weights: engine::DefenseWeights::default(),
            },
            attack,
            actions: Vec::new(),
            element: engine::Attunement::default(),
            items: BTreeMap::new(),
            immune_to: Vec::new(),
            element_boost: BTreeMap::new(),
            lines: Vec::new(),
            escape_offer: None,
            status_immunities: Vec::new(),
            size: engine::Size::Medium,
            race: Some(engine::Race::Amorphous),
            rank: engine::MonsterRank::Common,
            ranged: false,
            skills: BTreeMap::new(),
            passives: Vec::new(),
            ai: Some(Ai::Script(ai())),
            hp: None,
            mp: None,
            well_rested: None,
            guest: false,
            leader: false,
        },
        xp: 25,
        kalds: crate::def::KaldsRange(7, 7),
        drops: vec![crate::def::Drop {
            item: potion,
            chance: crate::def::Chance::try_from("100%".to_owned()).expect("a valid chance"),
            count: crate::def::DropCount::default(),
        }],
        quest_items: vec![QuestItemId::new("slime-core")],
        loot: Vec::new(),
        quest_drop: Some(QuestItemId::new("slime-jelly")),
        wiki_tag: None,
        equipment_drops: Vec::new(),
    }
}

/// The field's trails that need something: a won fight (with a reminder)
/// and a rope.
fn locked_trails() -> [TrailDef; 2] {
    let mut secret_trail = trail("road", "secret", 0);
    secret_trail.when.requires = vec![flag("gate-won")];
    secret_trail.closed_notice = Some("notice-gate-first".to_owned());
    let mut den_trail = trail("road", "den", 0);
    den_trail.when.tools = vec![ToolId::new("rope")];
    [secret_trail, den_trail]
}

/// Herbs for the `herbs` mission: 3 a try, each guarded by a slime.
fn herb_bed() -> NodeDef {
    node(
        640,
        NodeKind::Gather {
            quest: QuestId::new("herbs"),
            min: 3,
            max: 3,
            encounters: vec![EncounterGroup {
                weight: 1,
                monsters: vec![MonsterId::new("slime")],
                when: Condition::default(),
            }],
        },
    )
}

/// A clerk with the Guild's board.
fn clerk() -> NodeDef {
    node(
        850,
        NodeKind::Npc {
            name: "npc-clerk".to_owned(),
            talks: Vec::new(),
            board: true,
        },
    )
}

fn field() -> InstanceDef {
    let potion = ItemId::new("potion");
    let mut chest_node = node(
        600,
        NodeKind::Chest {
            flag: flag("chest-opened"),
            items: BTreeMap::from([(potion, 2)]),
            equipment: vec![EquipmentId::new("sword")],
            kalds: 50,
        },
    );
    chest_node.events = vec![EventDef {
        dialogue: DialogueId::new("found-chest"),
        when: Condition {
            forbids: vec![flag("chest-seen")],
            ..Condition::default()
        },
    }];
    let [secret_trail, den_trail] = locked_trails();

    InstanceDef {
        region: RegionId::new("land"),
        terrain: Terrain::Fields,
        cell: Some([0, 0]),
        hub: Some(NodeId::new("home")),
        music: Some(MusicId::new("field-theme")),
        nodes: BTreeMap::from([
            (NodeId::new("home"), node(100, NodeKind::Temple)),
            (NodeId::new("road"), road()),
            (
                NodeId::new("gate"),
                node(
                    500,
                    NodeKind::Battle {
                        monsters: vec![MonsterId::new("slime")],
                        flag: flag("gate-won"),
                        when: Condition::default(),
                        boss: false,
                        music: None,
                        on_win: vec![StoryEffect::Join {
                            hero: HeroId::new("bea"),
                            level: None,
                            guest: false,
                            skills: None,
                        }],
                    },
                ),
            ),
            (NodeId::new("chest"), chest_node),
            (
                NodeId::new("elder"),
                node(
                    700,
                    NodeKind::Npc {
                        name: "npc-elder".to_owned(),
                        talks: vec![TalkDef {
                            dialogue: DialogueId::new("elder"),
                            when: Condition::default(),
                        }],
                        board: false,
                    },
                ),
            ),
            (
                NodeId::new("shop"),
                node(
                    800,
                    NodeKind::Shop {
                        shop: ShopId::new("store"),
                    },
                ),
            ),
            (NodeId::new("secret"), node(900, NodeKind::Path)),
            (NodeId::new("den"), node(920, NodeKind::Path)),
            (NodeId::new("herb-bed"), herb_bed()),
            (NodeId::new("board"), clerk()),
            (
                NodeId::new("stairs"),
                node(
                    950,
                    NodeKind::Exit {
                        to: position("cave", "entry"),
                    },
                ),
            ),
        ]),
        trails: vec![
            trail("home", "road", 100),
            trail("road", "gate", 0),
            trail("road", "chest", 0),
            trail("road", "elder", 0),
            trail("road", "shop", 0),
            trail("road", "herb-bed", 0),
            secret_trail,
            den_trail,
            trail("road", "stairs", 0),
            trail("road", "board", 0),
        ],
        elite: None,
        rares: Vec::new(),
    }
}

fn cave() -> InstanceDef {
    InstanceDef {
        region: RegionId::new("land"),
        terrain: Terrain::Crypt,
        cell: None,
        hub: None,
        music: None,
        nodes: BTreeMap::from([(
            NodeId::new("entry"),
            node(
                100,
                NodeKind::Exit {
                    to: position("field", "stairs"),
                },
            ),
        )]),
        trails: Vec::new(),
        elite: None,
        rares: Vec::new(),
    }
}

/// A path with two thoughts (one more once Bea walks along) and a talk
/// with Bea.
fn road() -> NodeDef {
    let with_bea = Condition {
        party: vec![HeroId::new("bea")],
        ..Condition::default()
    };
    NodeDef {
        thoughts: vec![
            ThoughtsDef {
                key: "bea".to_owned(),
                count: 1,
                when: with_bea.clone(),
            },
            ThoughtsDef {
                key: "alone".to_owned(),
                count: 2,
                when: Condition::default(),
            },
        ],
        banter: vec![TalkDef {
            dialogue: DialogueId::new("road-chat"),
            when: with_bea,
        }],
        ..node(300, NodeKind::Path)
    }
}

fn dialogues() -> BTreeMap<DialogueId, DialogueDef> {
    BTreeMap::from([
        (
            DialogueId::new("road-chat"),
            DialogueDef {
                lines: vec![Some("hero-bea".to_owned()), Some("hero-ann".to_owned())],
                choices: Vec::new(),
                effects: Vec::new(),
            },
        ),
        (
            DialogueId::new("found-chest"),
            DialogueDef {
                lines: vec![None],
                choices: Vec::new(),
                effects: vec![StoryEffect::SetFlag {
                    flag: flag("chest-seen"),
                }],
            },
        ),
        (
            DialogueId::new("elder"),
            DialogueDef {
                lines: vec![Some("npc-elder".to_owned()), None],
                choices: vec![
                    ChoiceDef {
                        effects: vec![StoryEffect::Kalds { amount: 5 }],
                    },
                    ChoiceDef {
                        effects: vec![StoryEffect::Battle {
                            monsters: vec![MonsterId::new("slime")],
                            boss: false,
                            music: None,
                            on_win: vec![StoryEffect::Battle {
                                monsters: vec![MonsterId::new("slime"), MonsterId::new("slime")],
                                boss: true,
                                music: Some(MusicId::new("boss-theme")),
                                on_win: Vec::new(),
                                on_escape: Vec::new(),
                            }],
                            on_escape: vec![StoryEffect::SetFlag {
                                flag: flag("ran-from-elder"),
                            }],
                        }],
                    },
                ],
                effects: Vec::new(),
            },
        ),
    ])
}

fn quests() -> BTreeMap<QuestId, QuestDef> {
    let kill = |count| QuestGoal::Kill {
        monsters: vec![MonsterId::new("slime")],
        count,
    };
    BTreeMap::from([
        (
            QuestId::new("slimes"),
            QuestDef {
                rank: Rank::Bronze,
                goal: kill(4),
                board: false,
                boxes: Vec::new(),
                events: vec![QuestEvent {
                    at: 2,
                    dialogue: DialogueId::new("found-chest"),
                }],
            },
        ),
        (
            QuestId::new("herbs"),
            QuestDef {
                rank: Rank::Bronze,
                goal: QuestGoal::Gather { count: 5 },
                board: false,
                boxes: vec![BoxId::new("crate")],
                events: Vec::new(),
            },
        ),
        board_quest("jellies", Rank::Bronze, 2),
        board_quest("big-jellies", Rank::Bronze, 4),
        board_quest("silver-jellies", Rank::Silver, 1),
    ])
}

/// A board mission asking for `count` slime jellies.
fn board_quest(id: &str, rank: Rank, count: u16) -> (QuestId, QuestDef) {
    (
        QuestId::new(id),
        QuestDef {
            rank,
            goal: QuestGoal::Collect {
                item: QuestItemId::new("slime-jelly"),
                count,
            },
            board: true,
            boxes: Vec::new(),
            events: Vec::new(),
        },
    )
}

/// Ann, the hero, and Bea, a guest with a potion of her own.
fn heroes() -> BTreeMap<HeroId, HeroDef> {
    BTreeMap::from([
        (
            HeroId::new("ann"),
            HeroDef {
                class: ClassId::new("fighter"),
                gear: BTreeMap::new(),
                guest_items: BTreeMap::new(),
                mastery: crate::def::MasteryStart::default(),
                guest_skills: Vec::new(),
                gambits: Vec::new(),
            },
        ),
        (
            HeroId::new("bea"),
            HeroDef {
                class: ClassId::new("fighter"),
                gear: BTreeMap::new(),
                guest_items: BTreeMap::from([(ItemId::new("potion"), 1)]),
                mastery: crate::def::MasteryStart::default(),
                guest_skills: Vec::new(),
                gambits: Vec::new(),
            },
        ),
    ])
}

pub(crate) fn world() -> Arc<World> {
    let potion = ItemId::new("potion");
    let items = BTreeMap::from([(
        potion.clone(),
        ItemDef {
            action: ActionId::new("potion"),
            rarity: engine::Rarity::Common,
            price: 30,
        },
    )]);
    let (actions, class, slime, field, cave) = (actions(), class(), slime(), field(), cave());
    let map = WorldDef {
        start: StartDef {
            epoch: 0,
            position: position("field", "home"),
            party: vec![HeroId::new("ann")],
            kalds: 100,
            inventory: BTreeMap::from([(potion.clone(), 1)]),
        },
        trees: BTreeMap::default(),
        regions: BTreeSet::from([RegionId::new("land")]),
        instances: BTreeMap::from([
            (InstanceId::new("field"), field),
            (InstanceId::new("cave"), cave),
        ]),
        classes: BTreeMap::from([(ClassId::new("fighter"), class)]),
        heroes: heroes(),
        monsters: BTreeMap::from([(MonsterId::new("slime"), slime)]),
        dialogues: dialogues(),
        shops: BTreeMap::from([(
            ShopId::new("store"),
            ShopDef {
                items: vec![potion],
                equipment: vec![EquipmentId::new("sword")],
                tools: vec![ToolId::new("rope")],
            },
        )]),
        sets: BTreeMap::new(),
        equipment: BTreeMap::from([
            (
                EquipmentId::new("sword"),
                weapon(engine::WeaponKind::Sword, 12, 0),
            ),
            (
                EquipmentId::new("dagger"),
                weapon(engine::WeaponKind::Dagger, 8, 3),
            ),
        ]),
        loot: BTreeMap::new(),
        quests: quests(),
        tools: BTreeMap::from([(ToolId::new("rope"), ToolDef { price: 40 })]),
        quest_items: BTreeSet::from([
            QuestItemId::new("slime-core"),
            QuestItemId::new("slime-jelly"),
        ]),
        rewards: BTreeMap::from([
            (
                Rank::Bronze,
                RankReward {
                    kalds: crate::def::KaldsRange(20, 20),
                    equipment: Vec::new(),
                },
            ),
            (
                Rank::Silver,
                RankReward {
                    kalds: crate::def::KaldsRange(50, 50),
                    equipment: vec![EquipmentId::new("sword")],
                },
            ),
        ]),
        boxes: BTreeMap::from([(
            BoxId::new("crate"),
            BoxDef {
                pieces: vec![EquipmentId::new("sword")],
            },
        )]),
    };
    Arc::new(World {
        map,
        actions,
        items,
        menu: engine::MenuOrder::default(),
    })
}

/// A level 1 weapon of `kind`, with its Attack and the Agility it adds.
fn weapon(kind: engine::WeaponKind, attack: u16, agility: i16) -> EquipmentDef {
    EquipmentDef {
        slot: Slot::RightHand,
        level: 1,
        price: 60,
        armor: None,
        attack,
        magic_attack: attack / 5,
        critical_chance: 0,
        defense: 0,
        magic_defense: 0,
        evasion: 0,
        bonus: crate::def::GearBonus {
            agility,
            ..crate::def::GearBonus::default()
        },
        element_boost: BTreeMap::new(),
        rarity: engine::Rarity::Common,
        weapon: Some(kind),
        element: None,
        shield: None,
    }
}
