//! Content ids of the world: string newtypes, one per kind, so a hero id can
//! never be passed where a monster id is expected.

use serde::{Deserialize, Serialize};

use engine::content_id;

content_id!(
    /// A piece of the world map (`brookhollow`, `burrowood`…).
    RegionId
);
content_id!(
    /// An instance: the close-up map of an area (`burrowood-den`).
    InstanceId
);
content_id!(
    /// A point of an instance, unique inside it.
    NodeId
);
content_id!(
    /// A story flag (`lyra-met`); set once, never cleared.
    Flag
);
content_id!(
    /// A story hero (`tauryen`).
    HeroId
);
content_id!(
    /// A hero class (`warrior`).
    ClassId
);
content_id!(
    /// A skill of a class's Mastery Tree (`heavy-strike`).
    SkillId
);
content_id!(
    /// A monster kind (`forest-wolf`).
    MonsterId
);
content_id!(
    /// A dialogue scene.
    DialogueId
);
content_id!(
    /// A shop's stock.
    ShopId
);
content_id!(
    /// A weapon or armor.
    EquipmentId
);
content_id!(
    /// A set of pieces that together give more.
    SetId
);
content_id!(
    /// A mission (`sewer-rats`).
    QuestId
);
content_id!(
    /// A tool the party carries for good once found or bought (`rope`):
    /// it opens secret trails.
    ToolId
);
content_id!(
    /// An item the story hands the party to carry until a scene takes it
    /// (`healing-pills`), or what a collecting mission asks for
    /// (`rat-tail`): never used in battle, never sold.
    QuestItemId
);
content_id!(
    /// Something a monster leaves that is only worth selling (`goblin-ear`).
    LootId
);
content_id!(
    /// A piece of music: `web/public/music/<id>.ogg`, with its loop points in
    /// `<id>.json` beside it (`wheatfield-dawn`).
    MusicId
);
content_id!(
    /// A sealed box that opens into a piece drawn from its list
    /// (`surprise-box`).
    BoxId
);

/// Where the player stands: a node of an instance.
#[cfg_attr(feature = "ts", derive(ts_rs::TS))]
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Position {
    /// The instance.
    pub instance: InstanceId,
    /// The node inside it.
    pub node: NodeId,
}
