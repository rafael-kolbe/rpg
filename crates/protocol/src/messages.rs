//! WebSocket messages on `/ws`. Every frame is one JSON object with a `type`.

use std::collections::BTreeMap;

use engine::{
    BattleEvent, CombatantId, Command, CommandError, CommandKind, ItemId, Opening, StatusKind,
    TargetPreview,
};
use serde::{Deserialize, Serialize};
use ts_rs::TS;

use world::view::GameView;
use world::{GameCommand, GameError, GameMode, HeroId, MonsterId};

use crate::state::{BattleState, Catalog};

/// Client → server.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
#[ts(export)]
pub enum ClientMessage {
    /// Starts (or restarts) a sandbox battle. Refused by servers built without
    /// the `sandbox` feature.
    StartSandbox {
        /// Scenario name (file name in `sandbox/` without `.json`).
        scenario: String,
        /// Fixed seed for a reproducible battle; random when absent.
        #[serde(default)]
        seed: Option<u32>,
        /// The engine plays the party too (auto-battle).
        #[serde(default)]
        auto: bool,
        /// Level of the heroes (not guests) in a campaign scenario; the
        /// scenario's own levels when absent.
        #[serde(default)]
        level: Option<u8>,
    },
    /// Starts a sandbox battle the player put together: campaign heroes at
    /// chosen levels against campaign monsters. Refused without the
    /// `sandbox` feature.
    StartCustom {
        /// Who fights.
        battle: CustomBattle,
        /// Fixed seed for a reproducible battle; random when absent.
        #[serde(default)]
        seed: Option<u32>,
        /// The engine plays the party too (auto-battle).
        #[serde(default)]
        auto: bool,
    },
    /// Opens the logged-in player's game in a mode (a new one the first
    /// time). Needs the session cookie on the WebSocket.
    StartGame {
        /// Campaign or Multiplayer.
        mode: GameMode,
    },
    /// A command outside battle for the open game.
    Game {
        /// The command.
        command: GameCommand,
    },
    /// A hero's command for its coming turn, given while its gauge charges.
    Command {
        /// The command.
        command: Command,
    },
    /// Takes back a hero's command before its gauge fills; the gauge starts
    /// over.
    Withdraw {
        /// The hero.
        actor: CombatantId,
    },
    /// Runs from the battle while a foe offers an escape.
    Escape,
    /// Turns an escape on offer down and fights on.
    Stay,
    /// Goes on after reading a line said in battle.
    ContinueAfterLine,
    /// What a command would do, for the numbers shown over the targets
    /// while the player aims. Only for heroes the player commands.
    Preview {
        /// The hero.
        actor: CombatantId,
        /// The command being aimed.
        command: CommandKind,
        /// The target under the cursor (single-target actions).
        #[serde(default)]
        target: Option<CombatantId>,
    },
    /// Switches between Active and Wait.
    SetTimeMode {
        /// The new mode.
        mode: TimeMode,
    },
    /// Battle speed in percent: 50, 100 or 200 (sandbox also 400 and 800).
    SetSpeed {
        /// The new speed.
        percent: u16,
    },
    /// Sandbox debug tools. Refused without the `sandbox` feature.
    Debug {
        /// The tool.
        action: DebugAction,
    },
}

/// A sandbox battle put together on the setup screen.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct CustomBattle {
    /// The heroes, in order.
    pub party: Vec<CustomHero>,
    /// The monsters, in order (each at its own fixed level).
    pub enemies: Vec<MonsterId>,
    /// Items the party carries.
    pub inventory: BTreeMap<ItemId, u16>,
    /// How the battle opens.
    pub opening: Opening,
}

/// A hero of a [`CustomBattle`].
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
#[ts(export)]
pub struct CustomHero {
    /// Which hero.
    pub hero: HeroId,
    /// Level, `1..=99`.
    pub level: u8,
    /// Fights on its own, like a guest of the story.
    pub guest: bool,
}

/// Server → client. Only serialized: the server never reads these.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, TS)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase"
)]
#[ts(export)]
pub enum ServerMessage {
    /// A battle began; replaces any previous one.
    BattleStarted {
        /// Sandbox scenario name; `None` for a battle of the game or one put
        /// together on the sandbox setup screen.
        scenario: Option<String>,
        /// Seed in use (to replay the same battle).
        seed: u32,
        /// What the menus need about actions and items.
        catalog: Catalog,
        /// Initial state.
        state: BattleState,
    },
    /// Something changed: one tick passed or a command was accepted.
    BattleUpdate {
        /// What happened, in order (empty on quiet ticks).
        events: Vec<BattleEvent>,
        /// State after the events.
        state: BattleState,
    },
    /// The game as the player sees it, after every change.
    GameUpdate {
        /// The view (boxed: by far the largest message).
        view: Box<GameView>,
    },
    /// A game command was refused; nothing changed.
    GameRejected {
        /// Why.
        error: GameError,
    },
    /// The answer to [`ClientMessage::Preview`].
    Preview {
        /// The hero.
        actor: CombatantId,
        /// The command.
        command: CommandKind,
        /// The target asked about.
        target: Option<CombatantId>,
        /// What it would do to each target it reaches.
        previews: Vec<TargetPreview>,
    },
    /// A command was refused; nothing changed.
    CommandRejected {
        /// Why.
        reason: RejectReason,
    },
    /// A message could not be handled (unknown scenario, sandbox disabled…).
    Error {
        /// Error code for the client to translate.
        code: ErrorCode,
    },
}

/// How time flows around the player's choices (see `PLAN.md` §3 "Modos de
/// tempo"). Wait is single-player only.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "snake_case")]
#[ts(export)]
pub enum TimeMode {
    /// Time never stops; a hero with no command when its gauge fills
    /// attacks a random enemy.
    #[default]
    Active,
    /// Time stops while a hero has no command for its coming turn.
    Wait,
}

/// Sandbox debug tools.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(
    tag = "type",
    rename_all = "snake_case",
    rename_all_fields = "camelCase",
    deny_unknown_fields
)]
#[ts(export)]
pub enum DebugAction {
    /// Stops time.
    Pause,
    /// Restarts time.
    Resume,
    /// Advances one tick while paused.
    Step,
    /// Knocks a combatant out.
    KnockOut {
        /// Who.
        target: CombatantId,
    },
    /// Applies a status for 30 s (no accuracy roll).
    ApplyStatus {
        /// Who.
        target: CombatantId,
        /// The status.
        status: StatusKind,
    },
    /// Fills a combatant's ATB gauge.
    FillGauge {
        /// Who.
        target: CombatantId,
    },
}

/// Why a command was refused, for the client to translate
/// (`ui-reject-<reason>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum RejectReason {
    /// No battle is running, or it ended.
    NoBattle,
    /// The combatant is not the player's.
    NotPlayerControlled,
    /// Knocked out, acting, or already commanded (withdraw first).
    CannotCommand,
    /// No command waiting to be withdrawn.
    NothingToWithdraw,
    /// No escape is on offer.
    NoEscape,
    /// No line waits to be read.
    NoLine,
    /// The combatant does not know the action.
    UnknownAction,
    /// Silenced.
    Silenced,
    /// Exhausted.
    Exhausted,
    /// Not enough MP.
    NotEnoughMp,
    /// None of that item left.
    OutOfItem,
    /// A target is missing, not expected, or not valid.
    InvalidTarget,
}

impl From<&CommandError> for RejectReason {
    fn from(error: &CommandError) -> Self {
        match error {
            CommandError::BattleOver => Self::NoBattle,
            CommandError::UnknownCombatant(_) | CommandError::NotPlayerControlled(_) => {
                Self::NotPlayerControlled
            }
            CommandError::CannotCommand(_) => Self::CannotCommand,
            CommandError::NothingToWithdraw(_) => Self::NothingToWithdraw,
            CommandError::NoEscape => Self::NoEscape,
            CommandError::NoLine => Self::NoLine,
            CommandError::UnknownAction { .. } => Self::UnknownAction,
            CommandError::Silenced(_) => Self::Silenced,
            CommandError::Exhausted(_) => Self::Exhausted,
            CommandError::NotEnoughMp { .. } => Self::NotEnoughMp,
            CommandError::OutOfItem(_) => Self::OutOfItem,
            CommandError::MissingTarget
            | CommandError::UnexpectedTarget
            | CommandError::InvalidTarget(_) => Self::InvalidTarget,
        }
    }
}

/// Errors that are not command refusals, for the client to translate
/// (`ui-error-<code>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "kebab-case")]
#[ts(export)]
pub enum ErrorCode {
    /// The message was not valid JSON for the protocol.
    BadMessage,
    /// The server was built without the sandbox.
    SandboxDisabled,
    /// No scenario with that name.
    UnknownScenario,
    /// Speed not allowed.
    InvalidSpeed,
    /// The game needs a logged-in player.
    NotLoggedIn,
    /// The story has not unlocked this mode yet.
    ModeLocked,
    /// No game is open on this connection.
    NoGame,
    /// The saves could not be read or written; try again later.
    Unavailable,
    /// The same game was opened in another tab or device; this one closed.
    OpenedElsewhere,
    /// Messages came faster than any player sends them; some were dropped.
    TooManyMessages,
}

#[cfg(test)]
mod tests {
    use engine::{CombatantId, CommandKind};

    use super::*;

    #[test]
    fn client_messages_use_a_type_tag_and_camel_case_fields() {
        let json =
            r#"{"type":"command","command":{"actor":0,"kind":{"type":"attack"},"target":3}}"#;

        let message: ClientMessage = serde_json::from_str(json).unwrap();

        assert_eq!(
            message,
            ClientMessage::Command {
                command: Command {
                    actor: CombatantId(0),
                    kind: CommandKind::Attack,
                    target: Some(CombatantId(3)),
                }
            }
        );
    }

    #[test]
    fn unknown_fields_are_rejected() {
        let json = r#"{"type":"withdraw","actor":0,"extra":1}"#;

        assert!(serde_json::from_str::<ClientMessage>(json).is_err());
    }
}
