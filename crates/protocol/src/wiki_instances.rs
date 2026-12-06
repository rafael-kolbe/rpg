//! The wiki's places: every instance and, for each node, what is there
//! (story scenes, a chest, someone to talk to, the party's banter) and which
//! monsters may show up (on the trails that touch it, in its fixed fight or
//! at its gathering spot). The player's wiki keeps only the nodes stood on
//! and names only the monsters met.

use std::collections::{BTreeMap, BTreeSet};

use engine::ItemId;
use serde::{Deserialize, Serialize};
use ts_rs::TS;
use world::def::{EncounterGroup, InstanceDef, NodeDef, NodeKind, Terrain};
use world::{DialogueId, EquipmentId, InstanceId, MonsterId, Position, QuestId, World};

/// An instance and its nodes.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiInstance {
    /// Its id (name: `instance-<id>`).
    pub id: InstanceId,
    /// Its ground, for the minimap.
    pub terrain: Terrain,
    /// Its nodes, in content order.
    pub nodes: Vec<WikiNode>,
    /// The trails between them, by node id.
    pub trails: Vec<[String; 2]>,
    /// Nodes next to one stood on but not stood on themselves (the player's
    /// wiki): where they are, nothing more.
    pub glimpsed: Vec<GlimpsedNode>,
}

/// A node seen from a neighbor: only its place on the minimap.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct GlimpsedNode {
    /// Its id (only to draw its trails).
    pub id: String,
    /// Position in a 1000×1000 box.
    pub x: u16,
    /// Position in a 1000×1000 box.
    pub y: u16,
}

/// A node and what it holds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiNode {
    /// Its id (description: `place-<instance>-<id>`).
    pub id: String,
    /// Position in a 1000×1000 box.
    pub x: u16,
    /// Position in a 1000×1000 box.
    pub y: u16,
    /// Fluent message id of its name, when it has one.
    pub label: Option<String>,
    /// What it is.
    pub kind: WikiNodeKind,
    /// Where an exit leads.
    pub leads_to: Option<InstanceId>,
    /// Story scenes that can play on arrival, the seen ones only in the
    /// player's wiki.
    pub scenes: Vec<WikiScene>,
    /// Story scenes here not seen yet (the player's wiki).
    pub unseen_scenes: u16,
    /// Someone to talk to here: Fluent message id of the name.
    pub npc: Option<String>,
    /// How many talks that person has.
    pub talks: u16,
    /// Missions that may be posted here (the Guild's board draws from
    /// them).
    pub quests: Vec<QuestId>,
    /// Conversations of the party here, the seen ones only in the player's
    /// wiki.
    pub banter: Vec<WikiScene>,
    /// Conversations here not seen yet (the player's wiki).
    pub unseen_banter: u16,
    /// What Tauryen thinks when looking around, every set.
    pub thoughts: Vec<WikiThoughts>,
    /// What a chest holds.
    pub chest: Option<WikiChest>,
    /// Monsters that may show up here, met ones only in the player's wiki.
    pub monsters: Vec<MonsterId>,
    /// Kinds of monster here not met yet (the player's wiki).
    pub unknown_monsters: u16,
    /// A boss fight.
    pub boss: bool,
}

/// A scene and who says each line (line `n` is `dialogue-<id>-<n>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiScene {
    /// The dialogue.
    pub id: DialogueId,
    /// Fluent message id of each line's speaker; `None` for narration.
    pub speakers: Vec<Option<String>>,
}

/// A set of thoughts (line `n` is `thought-<instance>-<node>-<key>-<n>`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiThoughts {
    /// Names the set.
    pub key: String,
    /// How many lines.
    pub count: u8,
}

/// What a node is.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum WikiNodeKind {
    /// A step on the way.
    Path,
    /// A way to another instance.
    Exit,
    /// A fixed fight.
    Battle,
    /// A chest.
    Chest,
    /// Someone to talk to.
    Npc,
    /// A shop.
    Shop,
    /// A temple.
    Temple,
    /// A class trainer.
    Trainer,
    /// An inn.
    Inn,
    /// Not open yet.
    Sealed,
    /// Something to gather.
    Gather,
}

/// A chest's contents.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export)]
pub struct WikiChest {
    /// Items and how many.
    pub items: BTreeMap<ItemId, u16>,
    /// Weapons and armor.
    pub equipment: Vec<EquipmentId>,
    /// Money.
    pub kalds: u32,
}

/// Every instance, whole.
pub(crate) fn instances(world: &World) -> Vec<WikiInstance> {
    world
        .map
        .instances
        .iter()
        .map(|(id, instance)| WikiInstance {
            id: id.clone(),
            terrain: instance.terrain,
            nodes: instance
                .nodes
                .iter()
                .map(|(node_id, node)| node_entry(world, instance, node_id.as_str(), node))
                .collect(),
            trails: instance
                .trails
                .iter()
                .map(|trail| [trail.a.to_string(), trail.b.to_string()])
                .collect(),
            glimpsed: Vec::new(),
        })
        .collect()
}

/// `instances` cut down to what an account has seen: the nodes stood on
/// (an instance with none is left out), their neighbors as glimpsed nodes
/// (a place, no name), the trails that touch one stood on, the scenes and
/// conversations seen (the others counted) and the monsters met (the others
/// counted). Thoughts show whole.
pub(crate) fn seen(
    instances: &mut Vec<WikiInstance>,
    explored: &BTreeSet<Position>,
    met: &BTreeSet<MonsterId>,
    dialogues: &BTreeSet<DialogueId>,
) {
    for instance in instances.iter_mut() {
        let stood = |id: &str| {
            explored
                .iter()
                .any(|p| p.instance == instance.id && p.node.as_str() == id)
        };
        let next_door: BTreeSet<String> = instance
            .trails
            .iter()
            .filter_map(|[a, b]| match (stood(a), stood(b)) {
                (true, false) => Some(b.clone()),
                (false, true) => Some(a.clone()),
                _ => None,
            })
            .collect();
        instance.glimpsed = instance
            .nodes
            .iter()
            .filter(|node| next_door.contains(&node.id))
            .map(|node| GlimpsedNode {
                id: node.id.clone(),
                x: node.x,
                y: node.y,
            })
            .collect();
        instance.nodes.retain(|node| stood(&node.id));
        for node in &mut instance.nodes {
            node.unseen_scenes = keep_seen(&mut node.scenes, dialogues);
            node.unseen_banter = keep_seen(&mut node.banter, dialogues);
            let before = node.monsters.len();
            node.monsters.retain(|m| met.contains(m));
            node.unknown_monsters = u16::try_from(before - node.monsters.len()).unwrap_or(u16::MAX);
        }
        let kept: BTreeSet<&str> = instance.nodes.iter().map(|n| n.id.as_str()).collect();
        instance
            .trails
            .retain(|[a, b]| kept.contains(a.as_str()) || kept.contains(b.as_str()));
    }
    instances.retain(|instance| !instance.nodes.is_empty());
}

/// Keeps the scenes seen; how many were dropped.
fn keep_seen(scenes: &mut Vec<WikiScene>, dialogues: &BTreeSet<DialogueId>) -> u16 {
    let before = scenes.len();
    scenes.retain(|scene| dialogues.contains(&scene.id));
    count(before - scenes.len())
}

/// `dialogue` with the speaker of each line.
fn scene(world: &World, dialogue: &DialogueId) -> WikiScene {
    WikiScene {
        id: dialogue.clone(),
        speakers: world
            .map
            .dialogues
            .get(dialogue)
            .map_or_else(Vec::new, |def| def.lines.clone()),
    }
}

fn node_entry(world: &World, instance: &InstanceDef, id: &str, node: &NodeDef) -> WikiNode {
    let mut monsters: BTreeSet<MonsterId> = instance
        .trails
        .iter()
        .filter(|trail| trail.a.as_str() == id || trail.b.as_str() == id)
        .flat_map(|trail| groups(&trail.encounters))
        .collect();
    let mut entry = WikiNode {
        id: id.to_owned(),
        x: node.x,
        y: node.y,
        label: node.label.clone(),
        kind: WikiNodeKind::Path,
        leads_to: None,
        scenes: node
            .events
            .iter()
            .map(|e| scene(world, &e.dialogue))
            .collect(),
        unseen_scenes: 0,
        npc: None,
        talks: 0,
        quests: Vec::new(),
        banter: node
            .banter
            .iter()
            .map(|t| scene(world, &t.dialogue))
            .collect(),
        unseen_banter: 0,
        thoughts: node
            .thoughts
            .iter()
            .map(|set| WikiThoughts {
                key: set.key.clone(),
                count: set.count,
            })
            .collect(),
        chest: None,
        monsters: Vec::new(),
        unknown_monsters: 0,
        boss: false,
    };
    entry.kind = match &node.kind {
        NodeKind::Path => WikiNodeKind::Path,
        NodeKind::Exit { to } => {
            entry.leads_to = Some(to.instance.clone());
            WikiNodeKind::Exit
        }
        NodeKind::Battle {
            monsters: fight,
            boss,
            ..
        } => {
            monsters.extend(fight.iter().cloned());
            entry.boss = *boss;
            WikiNodeKind::Battle
        }
        NodeKind::Chest {
            items,
            equipment,
            kalds,
            ..
        } => {
            entry.chest = Some(WikiChest {
                items: items.clone(),
                equipment: equipment.clone(),
                kalds: *kalds,
            });
            WikiNodeKind::Chest
        }
        NodeKind::Npc { name, talks, board } => {
            entry.npc = Some(name.clone());
            entry.talks = count(talks.len());
            if *board {
                entry.quests = world
                    .map
                    .quests
                    .iter()
                    .filter(|(_, def)| def.board)
                    .map(|(id, _)| id.clone())
                    .collect();
            }
            WikiNodeKind::Npc
        }
        NodeKind::Shop { .. } => WikiNodeKind::Shop,
        NodeKind::Temple => WikiNodeKind::Temple,
        NodeKind::Trainer { .. } => WikiNodeKind::Trainer,
        NodeKind::Inn { .. } => WikiNodeKind::Inn,
        NodeKind::Sealed => WikiNodeKind::Sealed,
        NodeKind::Gather { encounters, .. } => {
            monsters.extend(groups(encounters));
            WikiNodeKind::Gather
        }
    };
    entry.monsters = monsters.into_iter().collect();
    entry
}

/// Every monster of `encounters`.
fn groups(encounters: &[EncounterGroup]) -> impl Iterator<Item = MonsterId> + '_ {
    encounters
        .iter()
        .flat_map(|group| group.monsters.iter().cloned())
}

fn count(n: usize) -> u16 {
    u16::try_from(n).unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::NodeId;

    fn node(id: &str, monsters: &[&str]) -> WikiNode {
        WikiNode {
            id: id.to_owned(),
            x: 0,
            y: 0,
            label: None,
            kind: WikiNodeKind::Path,
            leads_to: None,
            scenes: vec![
                WikiScene {
                    id: DialogueId::new("seen-scene"),
                    speakers: vec![None],
                },
                WikiScene {
                    id: DialogueId::new("unseen-scene"),
                    speakers: vec![None],
                },
            ],
            unseen_scenes: 0,
            npc: None,
            talks: 0,
            quests: Vec::new(),
            banter: Vec::new(),
            unseen_banter: 0,
            thoughts: Vec::new(),
            chest: None,
            monsters: monsters.iter().map(|m| MonsterId::new(*m)).collect(),
            unknown_monsters: 0,
            boss: false,
        }
    }

    fn at(instance: &str, node: &str) -> Position {
        Position {
            instance: InstanceId::new(instance),
            node: NodeId::new(node),
        }
    }

    #[test]
    fn a_player_sees_the_nodes_stood_on_their_neighbors_and_what_was_met_there() {
        let mut instances = vec![
            WikiInstance {
                id: InstanceId::new("forest"),
                terrain: Terrain::Forest,
                nodes: vec![
                    node("glade", &["wolf", "goblin"]),
                    node("den", &["troll"]),
                    node("brook", &[]),
                ],
                trails: vec![
                    ["glade".to_owned(), "den".to_owned()],
                    ["glade".to_owned(), "brook".to_owned()],
                ],
                glimpsed: Vec::new(),
            },
            WikiInstance {
                id: InstanceId::new("cave"),
                terrain: Terrain::Crypt,
                nodes: vec![node("mouth", &[])],
                trails: Vec::new(),
                glimpsed: Vec::new(),
            },
        ];
        let explored = BTreeSet::from([at("forest", "glade")]);
        let met = BTreeSet::from([MonsterId::new("wolf")]);

        seen(
            &mut instances,
            &explored,
            &met,
            &BTreeSet::from([DialogueId::new("seen-scene")]),
        );

        let [forest] = &instances[..] else {
            panic!("only the forest was visited: {instances:?}");
        };
        let [glade] = &forest.nodes[..] else {
            panic!("only the glade was stood on: {:?}", forest.nodes);
        };
        // Its neighbors show as places only, with the trails to them.
        let glimpsed: Vec<&str> = forest.glimpsed.iter().map(|g| g.id.as_str()).collect();
        assert_eq!(glimpsed, ["den", "brook"]);
        assert_eq!(forest.trails.len(), 2);
        assert_eq!(glade.monsters, vec![MonsterId::new("wolf")]);
        assert_eq!(glade.unknown_monsters, 1);
        let scenes: Vec<&str> = glade.scenes.iter().map(|s| s.id.as_str()).collect();
        assert_eq!((scenes, glade.unseen_scenes), (vec!["seen-scene"], 1));
    }
}
