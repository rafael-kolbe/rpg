//! Rare foes that fell (`migrations/*_rare_spawns.sql`): a Miniboss or a
//! Boss met at a fixed spot is gone for every player until the time the
//! server drew on its first fall. A later fall before then changes nothing,
//! so no one can hold a spawn back. The time stays here: a game learns only
//! which foes are gone ([`RareSpawns::gone`]).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use sqlx::PgPool;
use world::{MonsterId, World};

/// The rare foes that fell, each with the time it comes back.
pub(crate) struct RareSpawns {
    db: PgPool,
    world: Arc<World>,
    back_at: Mutex<BTreeMap<MonsterId, SystemTime>>,
}

impl RareSpawns {
    /// None gone yet: [`RareSpawns::load`] reads the database once it
    /// answers.
    pub(crate) fn new(db: PgPool, world: Arc<World>) -> Self {
        Self {
            db,
            world,
            back_at: Mutex::default(),
        }
    }

    /// Takes in the ones still gone from the database: a restart keeps
    /// their times.
    pub(crate) async fn load(&self) -> Result<(), sqlx::Error> {
        let rows = sqlx::query!(
            r#"SELECT monster, EXTRACT(EPOCH FROM respawn_at)::BIGINT AS "seconds!"
               FROM rare_spawns WHERE respawn_at > now()"#
        )
        .fetch_all(&self.db)
        .await?;
        let mut back_at = self.lock();
        for row in rows {
            let seconds = u64::try_from(row.seconds).unwrap_or(0);
            back_at.insert(
                MonsterId::new(row.monster),
                UNIX_EPOCH + Duration::from_secs(seconds),
            );
        }
        Ok(())
    }

    /// The rare foes no one can meet now.
    pub(crate) fn gone(&self) -> BTreeSet<MonsterId> {
        let now = SystemTime::now();
        self.lock()
            .iter()
            .filter(|(_, back)| **back > now)
            .map(|(monster, _)| monster.clone())
            .collect()
    }

    /// Notes the falls of `fallen`: the first fall of a foe that is up draws
    /// when it comes back, between its `respawn_hours`; one already gone
    /// keeps its time. Stored in the background.
    pub(crate) fn fell(&self, fallen: Vec<MonsterId>) {
        let now = SystemTime::now();
        let mut noted = Vec::new();
        {
            let mut back_at = self.lock();
            for monster in fallen {
                if back_at.get(&monster).is_some_and(|back| *back > now) {
                    continue;
                }
                let Some(spawn) = self.world.rare_spawn(&monster) else {
                    continue;
                };
                let back = now + Duration::from_secs(respawn_seconds(spawn.respawn_hours));
                back_at.insert(monster.clone(), back);
                noted.push((monster, back));
            }
        }
        if noted.is_empty() {
            return;
        }
        let Ok(runtime) = tokio::runtime::Handle::try_current() else {
            return;
        };
        let db = self.db.clone();
        runtime.spawn(async move {
            for (monster, back) in noted {
                if let Err(db_error) = store(&db, &monster, back).await {
                    tracing::error!(%db_error, %monster, "cannot store a rare foe's fall");
                }
            }
        });
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<MonsterId, SystemTime>> {
        self.back_at.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Seconds until a foe comes back, drawn evenly between `[low, high]` hours.
fn respawn_seconds([low, high]: [u8; 2]) -> u64 {
    let (low, high) = (u64::from(low) * 3_600, u64::from(high) * 3_600);
    let span = high.saturating_sub(low) + 1;
    low + getrandom::u64().unwrap_or(0) % span
}

/// Writes a fall; the first one stands while it lasts.
async fn store(db: &PgPool, monster: &MonsterId, back: SystemTime) -> Result<(), sqlx::Error> {
    let seconds = back
        .duration_since(UNIX_EPOCH)
        .map_or(0.0, |since| since.as_secs_f64());
    sqlx::query!(
        "INSERT INTO rare_spawns (monster, respawn_at) VALUES ($1, to_timestamp($2))
         ON CONFLICT (monster) DO UPDATE SET respawn_at = EXCLUDED.respawn_at
         WHERE rare_spawns.respawn_at <= now()",
        monster.as_str(),
        seconds,
    )
    .execute(db)
    .await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::tests::{dev_database, test_world};

    #[test]
    fn a_respawn_falls_between_its_hours() {
        for _ in 0..200 {
            let seconds = respawn_seconds([2, 3]);
            assert!((7_200..=10_800).contains(&seconds), "{seconds}");
        }
    }

    #[tokio::test]
    async fn a_fall_is_kept_across_a_restart_and_the_first_one_stands() {
        let db = dev_database().await;
        // A foe of its own: the test never clears a row.
        let monster = MonsterId::new(format!("test-rare-{}", getrandom::u64().unwrap()));
        let back = SystemTime::now() + Duration::from_mins(150);
        store(&db, &monster, back).await.unwrap();
        store(&db, &monster, back + Duration::from_secs(600))
            .await
            .unwrap();

        let loaded = RareSpawns::new(db.clone(), test_world());
        loaded.load().await.unwrap();
        assert!(loaded.gone().contains(&monster));
        let kept = loaded.lock()[&monster];
        let drift = kept
            .duration_since(back)
            .unwrap_or_else(|early| early.duration());
        assert!(
            drift < Duration::from_secs(2),
            "the first fall's time stands"
        );
    }
}
