-- Rare foes (Minibosses, Bosses met at a fixed spot) that fell, for every
-- player: none can meet one again before `respawn_at`, drawn by the server
-- on the first fall (PLAN.md, Categorias de monstro). Only the server reads
-- the time; players learn only whether the foe is up.
CREATE TABLE rare_spawns (
    monster TEXT PRIMARY KEY,
    respawn_at TIMESTAMPTZ NOT NULL
);
