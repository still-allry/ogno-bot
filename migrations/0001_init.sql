CREATE TABLE IF NOT EXISTS guild_config (
    guild_id              TEXT PRIMARY KEY,
    nickname              TEXT,
    timezone              TEXT NOT NULL DEFAULT 'UTC',
    language              TEXT NOT NULL DEFAULT 'en',
    welcome_channel_id    TEXT,
    log_channel_id        TEXT,
    updates_channel_id    TEXT,
    autorole_ids          TEXT NOT NULL DEFAULT '[]',
    lockdown_channel_ids  TEXT NOT NULL DEFAULT '[]',
    manager_role_ids      TEXT NOT NULL DEFAULT '[]',
    welcome_message       TEXT NOT NULL DEFAULT 'Welcome {user} to {server}!',
    disable_warnings      INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS modules (
    guild_id TEXT NOT NULL,
    module   TEXT NOT NULL,
    enabled  INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (guild_id, module)
);

CREATE TABLE IF NOT EXISTS commands (
    guild_id TEXT NOT NULL,
    command  TEXT NOT NULL,
    enabled  INTEGER NOT NULL DEFAULT 1,
    PRIMARY KEY (guild_id, command)
);

CREATE TABLE IF NOT EXISTS cases (
    id            INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id      TEXT NOT NULL,
    case_no       INTEGER NOT NULL,
    kind          TEXT NOT NULL,
    target_id     TEXT NOT NULL,
    target_tag    TEXT NOT NULL DEFAULT '',
    moderator_id  TEXT NOT NULL,
    moderator_tag TEXT NOT NULL DEFAULT '',
    reason        TEXT NOT NULL DEFAULT '',
    active        INTEGER NOT NULL DEFAULT 1,
    created_at    INTEGER NOT NULL,
    UNIQUE (guild_id, case_no)
);

CREATE TABLE IF NOT EXISTS notes (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id   TEXT NOT NULL,
    target_id  TEXT NOT NULL,
    target_tag TEXT NOT NULL DEFAULT '',
    author_id  TEXT NOT NULL,
    author_tag TEXT NOT NULL DEFAULT '',
    content    TEXT NOT NULL,
    created_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS custom_commands (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id   TEXT NOT NULL,
    name       TEXT NOT NULL,
    response   TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    UNIQUE (guild_id, name)
);

CREATE TABLE IF NOT EXISTS ranks (
    id      INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id TEXT NOT NULL,
    role_id TEXT NOT NULL,
    label   TEXT NOT NULL,
    UNIQUE (guild_id, role_id)
);

CREATE TABLE IF NOT EXISTS reaction_roles (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id   TEXT NOT NULL,
    channel_id TEXT NOT NULL,
    message_id TEXT NOT NULL,
    emoji      TEXT NOT NULL,
    role_id    TEXT NOT NULL,
    UNIQUE (guild_id, message_id, emoji)
);

CREATE TABLE IF NOT EXISTS reminders (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id   TEXT NOT NULL,
    channel_id TEXT NOT NULL,
    user_id    TEXT NOT NULL,
    content    TEXT NOT NULL,
    remind_at  INTEGER NOT NULL,
    sent       INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS temproles (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id   TEXT NOT NULL,
    user_id    TEXT NOT NULL,
    role_id    TEXT NOT NULL,
    expires_at INTEGER NOT NULL
);

CREATE TABLE IF NOT EXISTS persist_roles (
    guild_id TEXT NOT NULL,
    role_id  TEXT NOT NULL,
    PRIMARY KEY (guild_id, role_id)
);

CREATE TABLE IF NOT EXISTS daily_chatters (
    guild_id TEXT NOT NULL,
    day      TEXT NOT NULL,
    user_id  TEXT NOT NULL,
    PRIMARY KEY (guild_id, day, user_id)
);

CREATE TABLE IF NOT EXISTS afk (
    guild_id   TEXT NOT NULL,
    user_id    TEXT NOT NULL,
    message    TEXT NOT NULL DEFAULT '',
    since      INTEGER NOT NULL,
    PRIMARY KEY (guild_id, user_id)
);

CREATE TABLE IF NOT EXISTS highlights (
    id         INTEGER PRIMARY KEY AUTOINCREMENT,
    guild_id   TEXT NOT NULL,
    user_id    TEXT NOT NULL,
    keyword    TEXT NOT NULL,
    UNIQUE (guild_id, user_id, keyword)
);

CREATE TABLE IF NOT EXISTS metrics (
    guild_id   TEXT NOT NULL,
    day        TEXT NOT NULL,
    joined     INTEGER NOT NULL DEFAULT 0,
    left_count INTEGER NOT NULL DEFAULT 0,
    messages   INTEGER NOT NULL DEFAULT 0,
    automod    INTEGER NOT NULL DEFAULT 0,
    mod_actions INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (guild_id, day)
);

CREATE TABLE IF NOT EXISTS member_snapshots (
    guild_id TEXT NOT NULL,
    day      TEXT NOT NULL,
    members  INTEGER NOT NULL DEFAULT 0,
    online   INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY (guild_id, day)
);

CREATE TABLE IF NOT EXISTS sessions (
    token      TEXT PRIMARY KEY,
    email      TEXT NOT NULL,
    csrf       TEXT NOT NULL,
    created_at INTEGER NOT NULL,
    expires_at INTEGER NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_cases_guild ON cases (guild_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_notes_guild ON notes (guild_id, created_at DESC);
CREATE INDEX IF NOT EXISTS idx_reminders_due ON reminders (sent, remind_at);
CREATE INDEX IF NOT EXISTS idx_temproles_due ON temproles (expires_at);
