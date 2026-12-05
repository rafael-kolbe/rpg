//! Game saves in Postgres (`migrations/*_game_saves.sql`): the account's
//! shared story [`Progress`] and one [`Save`] per [`GameMode`], stored as
//! JSON documents of the `world` crate.
//!
//! A connection stores through its [`Saver`], in the background: a battle
//! tick never waits for the database (a remote one can take tens of
//! milliseconds), and only the newest game is written.

use serde::de::DeserializeOwned;
use serde_json::Value;
use sqlx::PgPool;
use sqlx::types::Json;
use tokio::sync::watch;
use tokio::task::JoinHandle;
use world::{Game, GameMode, Progress, Save, World};

use crate::accounts::AccountId;
use crate::open_games::Claim;

/// The database name of a mode.
fn mode_key(mode: GameMode) -> &'static str {
    match mode {
        GameMode::Campaign => "campaign",
        GameMode::Multiplayer => "multiplayer",
    }
}

/// The account's story progress; empty for a new player, and for one
/// whose progress belongs to another content version.
pub(crate) async fn progress(
    db: &PgPool,
    account: AccountId,
    world: &World,
) -> sqlx::Result<Progress> {
    let row = sqlx::query_scalar!(
        r#"SELECT data AS "data: Json<Value>" FROM progress WHERE account_id = $1"#,
        account.get(),
    )
    .fetch_optional(db)
    .await?;
    Ok(row
        .and_then(|Json(data)| current::<Progress>(data, |p| p.is_current(world)))
        .unwrap_or_else(|| Progress::new(world)))
}

/// The account's save in `mode`, if it played it with the current content.
pub(crate) async fn save(
    db: &PgPool,
    account: AccountId,
    mode: GameMode,
    world: &World,
) -> sqlx::Result<Option<Save>> {
    let row = sqlx::query_scalar!(
        r#"SELECT data AS "data: Json<Value>" FROM saves WHERE account_id = $1 AND mode = $2"#,
        account.get(),
        mode_key(mode),
    )
    .fetch_optional(db)
    .await?;
    Ok(row.and_then(|Json(data)| current::<Save>(data, |s| s.is_current(world))))
}

/// A stored document, unless it belongs to another content version or no
/// longer reads: the player then starts over instead of being locked out.
fn current<T: DeserializeOwned>(data: Value, is_current: impl Fn(&T) -> bool) -> Option<T> {
    match serde_json::from_value::<T>(data) {
        Ok(document) if is_current(&document) => Some(document),
        Ok(_) => {
            tracing::info!("a save of another content version starts over");
            None
        }
        Err(error) => {
            tracing::warn!(%error, "an unreadable save starts over");
            None
        }
    }
}

/// Writes the game's save, and the progress when the mode may change it
/// (only the Campaign), in one transaction.
async fn store(db: &PgPool, stored: &Stored) -> sqlx::Result<()> {
    let mut tx = db.begin().await?;
    if let Some(progress) = &stored.progress {
        sqlx::query!(
            "INSERT INTO progress (account_id, data) VALUES ($1, $2)
             ON CONFLICT (account_id) DO UPDATE SET data = $2, updated_at = now()",
            stored.account.get(),
            Json(progress) as _,
        )
        .execute(&mut *tx)
        .await?;
    }
    sqlx::query!(
        "INSERT INTO saves (account_id, mode, data) VALUES ($1, $2, $3)
         ON CONFLICT (account_id, mode) DO UPDATE SET data = $3, updated_at = now()",
        stored.account.get(),
        mode_key(stored.mode),
        Json(&stored.save) as _,
    )
    .execute(&mut *tx)
    .await?;
    tx.commit().await
}

/// A game as it is written: its mode's save, and the shared progress when
/// the Campaign is the one changing it.
#[derive(Debug, Clone)]
pub(crate) struct Stored {
    claim: Claim,
    account: AccountId,
    mode: GameMode,
    progress: Option<Progress>,
    save: Save,
}

impl Stored {
    /// `game` as it is now, for the account's game held by `claim`.
    pub(crate) fn of(claim: Claim, account: AccountId, game: &Game) -> Self {
        Self {
            claim,
            account,
            mode: game.mode(),
            progress: (game.mode() == GameMode::Campaign).then(|| game.progress().clone()),
            save: game.save(),
        }
    }
}

/// A connection's background writer. Each store replaces the one still
/// waiting: the newest game is all that matters.
#[derive(Debug)]
pub(crate) struct Saver {
    next: watch::Sender<Option<Stored>>,
    task: JoinHandle<()>,
}

impl Saver {
    /// Starts the writer.
    pub(crate) fn spawn(db: PgPool) -> Self {
        let (next, mut waiting) = watch::channel(None::<Stored>);
        let task = tokio::spawn(async move {
            // A store sent before the connection closed is still written.
            while waiting.changed().await.is_ok() {
                let Some(stored) = waiting.borrow_and_update().clone() else {
                    continue;
                };
                // A newer tab took the game while this one waited.
                if !stored.claim.live() {
                    continue;
                }
                if let Err(db_error) = store(&db, &stored).await {
                    tracing::error!(%db_error, "cannot store the game");
                }
            }
        });
        Self { next, task }
    }

    /// Hands `stored` to the writer; returns at once.
    pub(crate) fn store(&self, stored: Stored) {
        self.next.send_replace(Some(stored));
    }

    /// Waits for the last store to be written.
    pub(crate) async fn finish(self) {
        drop(self.next);
        if let Err(join_error) = self.task.await {
            tracing::error!(%join_error, "the game writer stopped");
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use super::*;
    use crate::accounts::new_test_account;
    use crate::http::tests::{dev_database, test_world};
    use crate::open_games::OpenGames;

    fn game(world: &Arc<World>, kalds: u32) -> Game {
        let mut save = Save::new(world, 7);
        save.kalds = kalds;
        Game::new(
            Arc::clone(world),
            GameMode::Campaign,
            Progress::new(world),
            save,
        )
    }

    #[tokio::test]
    async fn a_stored_game_loads_back_as_it_was() {
        let db = dev_database().await;
        let world = test_world();
        let account = new_test_account(&db).await;
        let games = Arc::new(OpenGames::default());
        let game = game(&world, 321);

        store(
            &db,
            &Stored::of(Claim::new(&games, account), account, &game),
        )
        .await
        .unwrap();

        let loaded = save(&db, account, GameMode::Campaign, &world)
            .await
            .unwrap();
        assert_eq!(loaded, Some(game.save()));
        assert_eq!(
            &progress(&db, account, &world).await.unwrap(),
            game.progress()
        );
        assert_eq!(
            save(&db, account, GameMode::Multiplayer, &world)
                .await
                .unwrap(),
            None
        );
    }

    #[tokio::test]
    async fn the_writer_keeps_the_newest_copy_and_writes_it_before_finishing() {
        let db = dev_database().await;
        let world = test_world();
        let account = new_test_account(&db).await;
        let games = Arc::new(OpenGames::default());
        let claim = Claim::new(&games, account);
        let saver = Saver::spawn(db.clone());

        for kalds in [10, 20, 30] {
            saver.store(Stored::of(claim.clone(), account, &game(&world, kalds)));
        }
        saver.finish().await;

        let loaded = save(&db, account, GameMode::Campaign, &world)
            .await
            .unwrap();
        assert_eq!(loaded.map(|save| save.kalds), Some(30));
    }

    #[tokio::test]
    async fn the_writer_drops_a_copy_once_a_newer_tab_took_the_game() {
        let db = dev_database().await;
        let world = test_world();
        let account = new_test_account(&db).await;
        let games = Arc::new(OpenGames::default());
        let old_tab = Claim::new(&games, account);
        let _new_tab = Claim::new(&games, account);
        let saver = Saver::spawn(db.clone());

        saver.store(Stored::of(old_tab, account, &game(&world, 99)));
        saver.finish().await;

        assert_eq!(
            save(&db, account, GameMode::Campaign, &world)
                .await
                .unwrap(),
            None
        );
    }

    #[test]
    fn a_document_of_another_version_or_unreadable_starts_over() {
        let of = |epoch: u32| serde_json::json!({ "epoch": epoch, "flags": [], "explored": [] });
        let is_current = |progress: &Progress| progress.epoch == 2;

        assert!(current::<Progress>(of(2), is_current).is_some());
        assert!(current::<Progress>(of(1), is_current).is_none());
        assert!(current::<Progress>(serde_json::json!({ "crowns": 5 }), is_current).is_none());
    }
}
