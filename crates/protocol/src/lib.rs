//! Messages exchanged between the game client and the server.
//!
//! This crate is the single definition of the wire format. Every type here
//! derives [`ts_rs::TS`], and `cargo test` writes the matching TypeScript
//! declarations to `web/src/protocol/generated/`, so the client never declares
//! these shapes by hand.
//!
//! Serialization conventions:
//! - fields are `camelCase` on the wire (TypeScript convention);
//! - enum variants used as values are `snake_case`.
//!
//! | Module | Contents |
//! | --- | --- |
//! | [`account`] | `/api/accounts`, `/api/session` |
//! | [`damage`] | `POST /api/wiki/damage`: the wiki's damage calculator |
//! | [`game`] | `GET /api/game` |
//! | [`health`] | `GET /api/health` |
//! | [`messages`] | WebSocket messages (`/ws`) |
//! | [`state`] | The battle as the client sees it |
//! | [`wiki`] | `GET /api/sandbox/wiki`: the content, for the author's wiki |

pub mod account;
pub mod damage;
pub mod game;
pub mod health;
pub mod messages;
pub mod state;
pub mod wiki;
pub mod wiki_instances;

pub use account::{
    AccountError, AccountErrorResponse, Credentials, RecoverRequest, RecoveryKeyResponse,
    SessionResponse,
};
pub use damage::{BlowOnMonster, DamageBuild, DamageProblem, DamageQuery, DamageReport, TakenBlow};
pub use game::GameSummary;
pub use health::{HealthResponse, ServiceStatus};
pub use messages::{
    ClientMessage, CustomBattle, CustomHero, DebugAction, ErrorCode, RejectReason, ServerMessage,
    TimeMode,
};
pub use state::{
    ActionInfo, BattleState, Catalog, CombatantState, EscapeState, InventoryEntry, ItemInfo,
    LineState, SandboxList, SandboxMonster,
};
pub use wiki::{
    AtLevel, ChartRow, DropKind, ElementTaken, Taken, Wiki, WikiAction, WikiClass, WikiDrop,
    WikiElement, WikiEquipment, WikiItem, WikiLevelOption, WikiMonster, WikiRequirement, WikiSkill,
};
pub use wiki_instances::{
    GlimpsedNode, WikiChest, WikiInstance, WikiNode, WikiNodeKind, WikiScene, WikiThoughts,
};
