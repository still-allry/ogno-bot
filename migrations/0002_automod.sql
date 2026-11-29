-- Automod rules and module defaults. Additive only: no existing table is touched,
-- so an older binary keeps working against the same database.
CREATE TABLE IF NOT EXISTS automod_rules (
    id                INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id          TEXT NOT NULL,
    name              TEXT NOT NULL,
    rule_type         TEXT NOT NULL,
    description       TEXT NOT NULL DEFAULT '',
    enabled           INTEGER NOT NULL DEFAULT 1,
    action            TEXT NOT NULL DEFAULT 'delete',
    affected_roles    TEXT NOT NULL DEFAULT '[]',
    ignored_roles     TEXT NOT NULL DEFAULT '[]',
    affected_channels TEXT NOT NULL DEFAULT '[]',
    ignored_channels  TEXT NOT NULL DEFAULT '[]',
    log_channel_id    TEXT,
    custom_response   TEXT NOT NULL DEFAULT '',
    keywords          TEXT NOT NULL DEFAULT '[]',
    threshold         INTEGER NOT NULL DEFAULT 0,
    created_at        INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS automod_settings (
    guild_id            TEXT PRIMARY KEY,
    default_action      TEXT NOT NULL DEFAULT 'delete',
    default_log_channel TEXT,
    mute_duration       INTEGER NOT NULL DEFAULT 600,
    delete_message      INTEGER NOT NULL DEFAULT 1,
    ignore_bots         INTEGER NOT NULL DEFAULT 1,
    ignore_staff        INTEGER NOT NULL DEFAULT 1,
    max_warnings        INTEGER NOT NULL DEFAULT 3
);

CREATE INDEX IF NOT EXISTS idx_automod_rules_guild ON automod_rules (guild_id, enabled);
