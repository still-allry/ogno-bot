use anyhow::{Context, Result};
use chrono::Utc;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{Row, SqlitePool};
use std::str::FromStr;

pub async fn init(url: &str) -> Result<SqlitePool> {
    let options = SqliteConnectOptions::from_str(url)
        .with_context(|| format!("invalid DATABASE_URL: {url}"))?
        .create_if_missing(true)
        .journal_mode(sqlx::sqlite::SqliteJournalMode::Wal)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await?;

    sqlx::raw_sql(include_str!("../migrations/0001_init.sql"))
        .execute(&pool)
        .await?;

    sqlx::raw_sql(include_str!("../migrations/0002_automod.sql"))
        .execute(&pool)
        .await?;

    Ok(pool)
}

pub fn now() -> i64 {
    Utc::now().timestamp()
}

pub fn day() -> String {
    Utc::now().format("%Y-%m-%d").to_string()
}

pub fn fmt_ts(ts: i64) -> String {
    chrono::DateTime::from_timestamp(ts, 0)
        .map(|d| d.format("%Y-%m-%d %H:%M").to_string())
        .unwrap_or_default()
}

pub fn day_range(period: &str) -> Vec<String> {
    let days = match period {
        "today" => 1,
        "30" => 30,
        _ => 7,
    };
    let today = Utc::now().date_naive();
    (0..days)
        .rev()
        .map(|i| (today - chrono::Duration::days(i)).format("%Y-%m-%d").to_string())
        .collect()
}

pub fn period_start(period: &str) -> String {
    day_range(period).first().cloned().unwrap_or_else(day)
}

pub fn period_days(period: &str) -> i64 {
    match period {
        "today" => 1,
        "30" => 30,
        _ => 7,
    }
}

#[derive(Clone, Debug)]
pub struct GuildConfig {
    pub guild_id: String,
    pub nickname: Option<String>,
    pub timezone: String,
    pub language: String,
    pub welcome_channel_id: Option<String>,
    pub log_channel_id: Option<String>,
    pub updates_channel_id: Option<String>,
    pub autorole_ids: Vec<String>,
    pub lockdown_channel_ids: Vec<String>,
    pub manager_role_ids: Vec<String>,
    pub welcome_message: String,
    pub disable_warnings: bool,
}

impl GuildConfig {
    fn from_row(row: &sqlx::sqlite::SqliteRow) -> Self {
        let parse = |s: String| -> Vec<String> { serde_json::from_str(&s).unwrap_or_default() };
        Self {
            guild_id: row.get("guild_id"),
            nickname: row.get("nickname"),
            timezone: row.get("timezone"),
            language: row.get("language"),
            welcome_channel_id: row.get("welcome_channel_id"),
            log_channel_id: row.get("log_channel_id"),
            updates_channel_id: row.get("updates_channel_id"),
            autorole_ids: parse(row.get("autorole_ids")),
            lockdown_channel_ids: parse(row.get("lockdown_channel_ids")),
            manager_role_ids: parse(row.get("manager_role_ids")),
            welcome_message: row.get("welcome_message"),
            disable_warnings: row.get::<i64, _>("disable_warnings") != 0,
        }
    }
}

pub async fn load_config(pool: &SqlitePool, guild_id: u64) -> Result<GuildConfig> {
    let gid = guild_id.to_string();
    sqlx::query("INSERT OR IGNORE INTO guild_config (guild_id) VALUES (?)")
        .bind(&gid)
        .execute(pool)
        .await?;
    let row = sqlx::query("SELECT * FROM guild_config WHERE guild_id = ?")
        .bind(&gid)
        .fetch_one(pool)
        .await?;
    Ok(GuildConfig::from_row(&row))
}

pub async fn save_config(pool: &SqlitePool, c: &GuildConfig) -> Result<()> {
    sqlx::query(
        "UPDATE guild_config SET nickname = ?, timezone = ?, language = ?, welcome_channel_id = ?,
         log_channel_id = ?, updates_channel_id = ?, autorole_ids = ?, lockdown_channel_ids = ?,
         manager_role_ids = ?, welcome_message = ?, disable_warnings = ? WHERE guild_id = ?",
    )
    .bind(&c.nickname)
    .bind(&c.timezone)
    .bind(&c.language)
    .bind(&c.welcome_channel_id)
    .bind(&c.log_channel_id)
    .bind(&c.updates_channel_id)
    .bind(serde_json::to_string(&c.autorole_ids)?)
    .bind(serde_json::to_string(&c.lockdown_channel_ids)?)
    .bind(serde_json::to_string(&c.manager_role_ids)?)
    .bind(&c.welcome_message)
    .bind(i64::from(c.disable_warnings))
    .bind(&c.guild_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub const MODULES: [(&str, &str, &str); 9] = [
    ("automod", "Automod", "Spam, mass mention and invite link detection."),
    ("action_log", "Action Log", "Join/leave, message delete and moderation logs."),
    ("moderation", "Moderation", "Moderation commands and case tracking."),
    ("welcome", "Welcome", "Welcome message and autorole on join."),
    ("reaction_roles", "Reaction Roles", "Emoji reactions that grant roles."),
    ("custom_commands", "Custom Commands", "Server-defined text responses."),
    ("reminders", "Reminders", "Scheduled /remindme messages."),
    ("afk", "AFK", "Away status replies and highlights."),
    ("autoroles", "Autoroles", "Automatically assign roles on join."),
];

pub async fn module_enabled(pool: &SqlitePool, guild_id: u64, module: &str) -> bool {
    let value: Option<i64> =
        sqlx::query_scalar("SELECT enabled FROM modules WHERE guild_id = ? AND module = ?")
            .bind(guild_id.to_string())
            .bind(module)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    value.unwrap_or(1) != 0
}

pub async fn set_module(pool: &SqlitePool, guild_id: u64, module: &str, enabled: bool) -> Result<()> {
    sqlx::query(
        "INSERT INTO modules (guild_id, module, enabled) VALUES (?, ?, ?)
         ON CONFLICT (guild_id, module) DO UPDATE SET enabled = excluded.enabled",
    )
    .bind(guild_id.to_string())
    .bind(module)
    .bind(i64::from(enabled))
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn command_enabled(pool: &SqlitePool, guild_id: u64, command: &str) -> bool {
    let value: Option<i64> =
        sqlx::query_scalar("SELECT enabled FROM commands WHERE guild_id = ? AND command = ?")
            .bind(guild_id.to_string())
            .bind(command)
            .fetch_optional(pool)
            .await
            .ok()
            .flatten();
    value.unwrap_or(1) != 0
}

pub async fn set_command(
    pool: &SqlitePool,
    guild_id: u64,
    command: &str,
    enabled: bool,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO commands (guild_id, command, enabled) VALUES (?, ?, ?)
         ON CONFLICT (guild_id, command) DO UPDATE SET enabled = excluded.enabled",
    )
    .bind(guild_id.to_string())
    .bind(command)
    .bind(i64::from(enabled))
    .execute(pool)
    .await?;
    Ok(())
}

pub struct NewCase<'a> {
    pub guild_id: u64,
    pub kind: &'a str,
    pub target_id: u64,
    pub target_tag: &'a str,
    pub moderator_id: u64,
    pub moderator_tag: &'a str,
    pub reason: &'a str,
}

pub async fn add_case(pool: &SqlitePool, c: NewCase<'_>, active: bool) -> Result<i64> {
    let gid = c.guild_id.to_string();
    let case_no: i64 = sqlx::query_scalar(
        "SELECT COALESCE(MAX(case_no), 0) + 1 FROM cases WHERE guild_id = ?",
    )
    .bind(&gid)
    .fetch_one(pool)
    .await?;
    sqlx::query(
        "INSERT INTO cases (guild_id, case_no, kind, target_id, target_tag, moderator_id,
         moderator_tag, reason, active, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(&gid)
    .bind(case_no)
    .bind(c.kind)
    .bind(c.target_id.to_string())
    .bind(c.target_tag)
    .bind(c.moderator_id.to_string())
    .bind(c.moderator_tag)
    .bind(c.reason)
    .bind(i64::from(active))
    .bind(now())
    .execute(pool)
    .await?;
    Ok(case_no)
}

#[derive(Clone, Debug)]
pub struct CaseRow {
    pub id: i64,
    pub case_no: i64,
    pub kind: String,
    pub target_id: String,
    pub target_tag: String,
    pub moderator_tag: String,
    pub reason: String,
    pub active: bool,
    pub created: String,
}

fn case_from_row(row: &sqlx::sqlite::SqliteRow) -> CaseRow {
    CaseRow {
        id: row.get("id"),
        case_no: row.get("case_no"),
        kind: row.get("kind"),
        target_id: row.get("target_id"),
        target_tag: row.get("target_tag"),
        moderator_tag: row.get("moderator_tag"),
        reason: row.get("reason"),
        active: row.get::<i64, _>("active") != 0,
        created: fmt_ts(row.get("created_at")),
    }
}

pub async fn list_cases(
    pool: &SqlitePool,
    guild_id: u64,
    kind: Option<&str>,
    target: Option<u64>,
    limit: i64,
) -> Result<Vec<CaseRow>> {
    let mut sql = String::from("SELECT * FROM cases WHERE guild_id = ?");
    if kind.is_some() {
        sql.push_str(" AND kind = ?");
    }
    if target.is_some() {
        sql.push_str(" AND target_id = ?");
    }
    sql.push_str(" ORDER BY id DESC LIMIT ?");

    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql)).bind(guild_id.to_string());
    if let Some(kind) = kind {
        query = query.bind(kind);
    }
    if let Some(target) = target {
        query = query.bind(target.to_string());
    }
    let rows = query.bind(limit).fetch_all(pool).await?;
    Ok(rows.iter().map(case_from_row).collect())
}

pub async fn get_case(pool: &SqlitePool, guild_id: u64, case_no: i64) -> Result<Option<CaseRow>> {
    let row = sqlx::query("SELECT * FROM cases WHERE guild_id = ? AND case_no = ?")
        .bind(guild_id.to_string())
        .bind(case_no)
        .fetch_optional(pool)
        .await?;
    Ok(row.as_ref().map(case_from_row))
}

pub async fn set_case_active(pool: &SqlitePool, guild_id: u64, id: i64, active: bool) -> Result<()> {
    sqlx::query("UPDATE cases SET active = ? WHERE guild_id = ? AND id = ?")
        .bind(i64::from(active))
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Counts the open cases of one kind for one member. Automod uses it to know
/// when a member collected enough warnings.
pub async fn count_active_cases(
    pool: &SqlitePool,
    guild_id: u64,
    kind: &str,
    target_id: u64,
) -> Result<i64> {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM cases WHERE guild_id = ? AND kind = ? AND target_id = ? AND active = 1",
    )
    .bind(guild_id.to_string())
    .bind(kind)
    .bind(target_id.to_string())
    .fetch_one(pool)
    .await?;
    Ok(count)
}

pub async fn clear_warnings(pool: &SqlitePool, guild_id: u64, target: u64) -> Result<u64> {
    let result = sqlx::query(
        "UPDATE cases SET active = 0 WHERE guild_id = ? AND target_id = ? AND kind = 'warn' AND active = 1",
    )
    .bind(guild_id.to_string())
    .bind(target.to_string())
    .execute(pool)
    .await?;
    Ok(result.rows_affected())
}

pub async fn delete_case(pool: &SqlitePool, guild_id: u64, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM cases WHERE guild_id = ? AND id = ?")
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub struct NewNote<'a> {
    pub guild_id: u64,
    pub target_id: u64,
    pub target_tag: &'a str,
    pub author_id: u64,
    pub author_tag: &'a str,
    pub content: &'a str,
}

pub async fn add_note(pool: &SqlitePool, n: NewNote<'_>) -> Result<i64> {
    let id = sqlx::query(
        "INSERT INTO notes (guild_id, target_id, target_tag, author_id, author_tag, content, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(n.guild_id.to_string())
    .bind(n.target_id.to_string())
    .bind(n.target_tag)
    .bind(n.author_id.to_string())
    .bind(n.author_tag)
    .bind(n.content)
    .bind(now())
    .execute(pool)
    .await?
    .last_insert_rowid();
    Ok(id)
}

#[derive(Clone, Debug)]
pub struct NoteRow {
    pub id: i64,
    pub target_id: String,
    pub target_tag: String,
    pub author_tag: String,
    pub content: String,
    pub created: String,
}

pub async fn list_notes(
    pool: &SqlitePool,
    guild_id: u64,
    target: Option<u64>,
) -> Result<Vec<NoteRow>> {
    let target_str = target.map(|t| t.to_string());
    let rows = sqlx::query(
        "SELECT * FROM notes WHERE guild_id = ? AND (? IS NULL OR target_id = ?) ORDER BY id DESC LIMIT 200",
    )
    .bind(guild_id.to_string())
    .bind(&target_str)
    .bind(&target_str)
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| NoteRow {
            id: row.get("id"),
            target_id: row.get("target_id"),
            target_tag: row.get("target_tag"),
            author_tag: row.get("author_tag"),
            content: row.get("content"),
            created: fmt_ts(row.get("created_at")),
        })
        .collect())
}

pub async fn delete_note(pool: &SqlitePool, guild_id: u64, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM notes WHERE guild_id = ? AND id = ?")
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn clear_notes(pool: &SqlitePool, guild_id: u64, target: u64) -> Result<()> {
    sqlx::query("DELETE FROM notes WHERE guild_id = ? AND target_id = ?")
        .bind(guild_id.to_string())
        .bind(target.to_string())
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn add_custom_command(
    pool: &SqlitePool,
    guild_id: u64,
    name: &str,
    response: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO custom_commands (guild_id, name, response, created_at) VALUES (?, ?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(name.to_lowercase())
    .bind(response)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_custom_command(pool: &SqlitePool, guild_id: u64, name: &str) -> Result<u64> {
    let result = sqlx::query("DELETE FROM custom_commands WHERE guild_id = ? AND name = ?")
        .bind(guild_id.to_string())
        .bind(name.to_lowercase())
        .execute(pool)
        .await?;
    Ok(result.rows_affected())
}

pub async fn delete_custom_command_id(pool: &SqlitePool, guild_id: u64, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM custom_commands WHERE guild_id = ? AND id = ?")
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct CustomCommandRow {
    pub id: i64,
    pub name: String,
    pub response: String,
    pub created: String,
}

pub async fn list_custom_commands(
    pool: &SqlitePool,
    guild_id: u64,
) -> Result<Vec<CustomCommandRow>> {
    let rows = sqlx::query("SELECT * FROM custom_commands WHERE guild_id = ? ORDER BY name")
        .bind(guild_id.to_string())
        .fetch_all(pool)
        .await?;
    Ok(rows
        .iter()
        .map(|row| CustomCommandRow {
            id: row.get("id"),
            name: row.get("name"),
            response: row.get("response"),
            created: fmt_ts(row.get("created_at")),
        })
        .collect())
}

pub async fn get_custom_command(
    pool: &SqlitePool,
    guild_id: u64,
    name: &str,
) -> Result<Option<String>> {
    let response = sqlx::query_scalar(
        "SELECT response FROM custom_commands WHERE guild_id = ? AND name = ?",
    )
    .bind(guild_id.to_string())
    .bind(name.to_lowercase())
    .fetch_optional(pool)
    .await?;
    Ok(response)
}

pub async fn add_rank(
    pool: &SqlitePool,
    guild_id: u64,
    role_id: u64,
    label: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO ranks (guild_id, role_id, label) VALUES (?, ?, ?)
         ON CONFLICT (guild_id, role_id) DO UPDATE SET label = excluded.label",
    )
    .bind(guild_id.to_string())
    .bind(role_id.to_string())
    .bind(label)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn delete_rank(pool: &SqlitePool, guild_id: u64, role_id: u64) -> Result<()> {
    sqlx::query("DELETE FROM ranks WHERE guild_id = ? AND role_id = ?")
        .bind(guild_id.to_string())
        .bind(role_id.to_string())
        .execute(pool)
        .await?;
    Ok(())
}

#[derive(Clone, Debug)]
pub struct RankRow {
    pub id: i64,
    pub role_id: String,
    pub label: String,
}

pub async fn list_ranks(pool: &SqlitePool, guild_id: u64) -> Result<Vec<RankRow>> {
    let rows = sqlx::query("SELECT * FROM ranks WHERE guild_id = ? ORDER BY label")
        .bind(guild_id.to_string())
        .fetch_all(pool)
        .await?;
    Ok(rows
        .iter()
        .map(|row| RankRow {
            id: row.get("id"),
            role_id: row.get("role_id"),
            label: row.get("label"),
        })
        .collect())
}

pub async fn find_rank(
    pool: &SqlitePool,
    guild_id: u64,
    label: &str,
) -> Result<Option<u64>> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT role_id FROM ranks WHERE guild_id = ? AND lower(label) = lower(?)",
    )
    .bind(guild_id.to_string())
    .bind(label)
    .fetch_optional(pool)
    .await?;
    Ok(role.and_then(|r| r.parse().ok()))
}

pub async fn add_reaction_role(
    pool: &SqlitePool,
    guild_id: u64,
    channel_id: u64,
    message_id: u64,
    emoji: &str,
    role_id: u64,
) -> Result<()> {
    sqlx::query(
        "INSERT OR REPLACE INTO reaction_roles (guild_id, channel_id, message_id, emoji, role_id)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(channel_id.to_string())
    .bind(message_id.to_string())
    .bind(emoji)
    .bind(role_id.to_string())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn find_reaction_role(
    pool: &SqlitePool,
    guild_id: u64,
    message_id: u64,
    emoji: &str,
) -> Result<Option<u64>> {
    let role: Option<String> = sqlx::query_scalar(
        "SELECT role_id FROM reaction_roles WHERE guild_id = ? AND message_id = ? AND emoji = ?",
    )
    .bind(guild_id.to_string())
    .bind(message_id.to_string())
    .bind(emoji)
    .fetch_optional(pool)
    .await?;
    Ok(role.and_then(|r| r.parse().ok()))
}

#[derive(Clone, Debug)]
pub struct ReactionRoleRow {
    pub id: i64,
    pub channel_id: String,
    pub message_id: String,
    pub emoji: String,
    pub role_id: String,
}

pub async fn list_reaction_roles(
    pool: &SqlitePool,
    guild_id: u64,
) -> Result<Vec<ReactionRoleRow>> {
    let rows = sqlx::query("SELECT * FROM reaction_roles WHERE guild_id = ? ORDER BY id DESC")
        .bind(guild_id.to_string())
        .fetch_all(pool)
        .await?;
    Ok(rows
        .iter()
        .map(|row| ReactionRoleRow {
            id: row.get("id"),
            channel_id: row.get("channel_id"),
            message_id: row.get("message_id"),
            emoji: row.get("emoji"),
            role_id: row.get("role_id"),
        })
        .collect())
}

pub async fn delete_reaction_role(pool: &SqlitePool, guild_id: u64, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM reaction_roles WHERE guild_id = ? AND id = ?")
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn add_reminder(
    pool: &SqlitePool,
    guild_id: u64,
    channel_id: u64,
    user_id: u64,
    content: &str,
    remind_at: i64,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO reminders (guild_id, channel_id, user_id, content, remind_at)
         VALUES (?, ?, ?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(channel_id.to_string())
    .bind(user_id.to_string())
    .bind(content)
    .bind(remind_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub struct DueReminder {
    pub id: i64,
    pub channel_id: u64,
    pub user_id: u64,
    pub content: String,
}

pub async fn due_reminders(pool: &SqlitePool) -> Result<Vec<DueReminder>> {
    let rows = sqlx::query(
        "SELECT * FROM reminders WHERE sent = 0 AND remind_at <= ? ORDER BY remind_at LIMIT 20",
    )
    .bind(now())
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|row| DueReminder {
            id: row.get("id"),
            channel_id: row.get::<String, _>("channel_id").parse().unwrap_or(0),
            user_id: row.get::<String, _>("user_id").parse().unwrap_or(0),
            content: row.get("content"),
        })
        .collect())
}

pub async fn mark_reminder_sent(pool: &SqlitePool, id: i64) -> Result<()> {
    sqlx::query("UPDATE reminders SET sent = 1 WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn add_temprole(
    pool: &SqlitePool,
    guild_id: u64,
    user_id: u64,
    role_id: u64,
    expires_at: i64,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO temproles (guild_id, user_id, role_id, expires_at) VALUES (?, ?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(user_id.to_string())
    .bind(role_id.to_string())
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

pub struct DueTemprole {
    pub id: i64,
    pub guild_id: u64,
    pub user_id: u64,
    pub role_id: u64,
}

pub async fn due_temproles(pool: &SqlitePool) -> Result<Vec<DueTemprole>> {
    let now = now();
    let rows =
        sqlx::query("SELECT * FROM temproles WHERE expires_at <= ? ORDER BY expires_at LIMIT 20")
            .bind(now)
            .fetch_all(pool)
            .await?;
    Ok(rows
        .iter()
        .map(|row| DueTemprole {
            id: row.get("id"),
            guild_id: row.get::<String, _>("guild_id").parse().unwrap_or(0),
            user_id: row.get::<String, _>("user_id").parse().unwrap_or(0),
            role_id: row.get::<String, _>("role_id").parse().unwrap_or(0),
        })
        .collect())
}

pub async fn delete_temprole(pool: &SqlitePool, id: i64) -> Result<()> {
    sqlx::query("DELETE FROM temproles WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn add_persist_role(pool: &SqlitePool, guild_id: u64, role_id: u64) -> Result<()> {
    sqlx::query("INSERT OR IGNORE INTO persist_roles (guild_id, role_id) VALUES (?, ?)")
        .bind(guild_id.to_string())
        .bind(role_id.to_string())
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn remove_persist_role(pool: &SqlitePool, guild_id: u64, role_id: u64) -> Result<()> {
    sqlx::query("DELETE FROM persist_roles WHERE guild_id = ? AND role_id = ?")
        .bind(guild_id.to_string())
        .bind(role_id.to_string())
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn list_persist_roles(pool: &SqlitePool, guild_id: u64) -> Result<Vec<u64>> {
    let rows = sqlx::query_scalar::<_, String>(
        "SELECT role_id FROM persist_roles WHERE guild_id = ? ORDER BY role_id",
    )
    .bind(guild_id.to_string())
    .fetch_all(pool)
    .await?;
    Ok(rows.into_iter().filter_map(|r| r.parse().ok()).collect())
}

pub async fn set_afk(
    pool: &SqlitePool,
    guild_id: u64,
    user_id: u64,
    message: &str,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO afk (guild_id, user_id, message, since) VALUES (?, ?, ?, ?)
         ON CONFLICT (guild_id, user_id) DO UPDATE SET message = excluded.message, since = excluded.since",
    )
    .bind(guild_id.to_string())
    .bind(user_id.to_string())
    .bind(message)
    .bind(now())
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn take_afk(pool: &SqlitePool, guild_id: u64, user_id: u64) -> Result<Option<String>> {
    let row = sqlx::query("SELECT message FROM afk WHERE guild_id = ? AND user_id = ?")
        .bind(guild_id.to_string())
        .bind(user_id.to_string())
        .fetch_optional(pool)
        .await?;
    if row.is_some() {
        sqlx::query("DELETE FROM afk WHERE guild_id = ? AND user_id = ?")
            .bind(guild_id.to_string())
            .bind(user_id.to_string())
            .execute(pool)
            .await?;
    }
    Ok(row.map(|r| r.get("message")))
}

pub async fn get_afk(pool: &SqlitePool, guild_id: u64, user_id: u64) -> Result<Option<String>> {
    let row = sqlx::query("SELECT message FROM afk WHERE guild_id = ? AND user_id = ?")
        .bind(guild_id.to_string())
        .bind(user_id.to_string())
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| r.get("message")))
}

pub async fn add_highlight(
    pool: &SqlitePool,
    guild_id: u64,
    user_id: u64,
    keyword: &str,
) -> Result<bool> {
    let result = sqlx::query(
        "INSERT OR IGNORE INTO highlights (guild_id, user_id, keyword) VALUES (?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(user_id.to_string())
    .bind(keyword.to_lowercase())
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn remove_highlight(
    pool: &SqlitePool,
    guild_id: u64,
    user_id: u64,
    keyword: &str,
) -> Result<bool> {
    let result = sqlx::query(
        "DELETE FROM highlights WHERE guild_id = ? AND user_id = ? AND keyword = ?",
    )
    .bind(guild_id.to_string())
    .bind(user_id.to_string())
    .bind(keyword.to_lowercase())
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn list_highlights(pool: &SqlitePool, guild_id: u64, user_id: u64) -> Result<Vec<String>> {
    let rows = sqlx::query_scalar::<_, String>(
        "SELECT keyword FROM highlights WHERE guild_id = ? AND user_id = ? ORDER BY keyword",
    )
    .bind(guild_id.to_string())
    .bind(user_id.to_string())
    .fetch_all(pool)
    .await?;
    Ok(rows)
}

pub async fn highlight_users(pool: &SqlitePool, guild_id: u64) -> Result<Vec<(u64, String)>> {
    let rows = sqlx::query("SELECT user_id, keyword FROM highlights WHERE guild_id = ?")
        .bind(guild_id.to_string())
        .fetch_all(pool)
        .await?;
    Ok(rows
        .iter()
        .map(|row| {
            (
                row.get::<String, _>("user_id").parse().unwrap_or(0),
                row.get::<String, _>("keyword").to_lowercase(),
            )
        })
        .collect())
}

pub async fn bump_metric(pool: &SqlitePool, guild_id: u64, column: &str, amount: i64) {
    let column = match column {
        "joined" => "joined",
        "left" => "left_count",
        "messages" => "messages",
        "automod" => "automod",
        "mod_actions" => "mod_actions",
        _ => return,
    };
    let sql = format!(
        "INSERT INTO metrics (guild_id, day, {column}) VALUES (?, ?, ?)
         ON CONFLICT (guild_id, day) DO UPDATE SET {column} = {column} + excluded.{column}"
    );
    let _ = sqlx::query(sqlx::AssertSqlSafe(sql))
        .bind(guild_id.to_string())
        .bind(day())
        .bind(amount)
        .execute(pool)
        .await;
}

pub async fn mark_chatter(pool: &SqlitePool, guild_id: u64, user_id: u64) {
    let _ = sqlx::query(
        "INSERT OR IGNORE INTO daily_chatters (guild_id, day, user_id) VALUES (?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(day())
    .bind(user_id.to_string())
    .execute(pool)
    .await;
}

pub async fn snapshot_members(pool: &SqlitePool, guild_id: u64, members: u64, online: u64) {
    let _ = sqlx::query(
        "INSERT INTO member_snapshots (guild_id, day, members, online) VALUES (?, ?, ?, ?)
         ON CONFLICT (guild_id, day) DO UPDATE SET members = excluded.members, online = excluded.online",
    )
    .bind(guild_id.to_string())
    .bind(day())
    .bind(members as i64)
    .bind(online as i64)
    .execute(pool)
    .await;
}

#[derive(Default)]
pub struct PeriodStats {
    pub joined: i64,
    pub left: i64,
    pub messages: i64,
    pub automod: i64,
    pub mod_actions: i64,
    pub avg_daily_chatters: i64,
    pub member_points: Vec<(String, i64, i64)>,
    pub join_points: Vec<(String, i64, i64)>,
}

pub async fn period_stats(
    pool: &SqlitePool,
    guild_id: u64,
    period: &str,
) -> Result<PeriodStats> {
    let gid = guild_id.to_string();
    let start = period_start(period);
    let aggregate = sqlx::query(
        "SELECT COALESCE(SUM(joined),0) AS joined, COALESCE(SUM(left_count),0) AS left_count,
         COALESCE(SUM(messages),0) AS messages, COALESCE(SUM(automod),0) AS automod,
         COALESCE(SUM(mod_actions),0) AS mod_actions
         FROM metrics WHERE guild_id = ? AND day >= ?",
    )
    .bind(&gid)
    .bind(&start)
    .fetch_one(pool)
    .await?;

    let chatter_days: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM daily_chatters WHERE guild_id = ? AND day >= ?",
    )
    .bind(&gid)
    .bind(&start)
    .fetch_one(pool)
    .await?;
    let days = period_days(period).max(1);

    let metric_rows = sqlx::query(
        "SELECT day, joined, left_count FROM metrics WHERE guild_id = ? AND day >= ? ORDER BY day",
    )
    .bind(&gid)
    .bind(&start)
    .fetch_all(pool)
    .await?;
    let mut joins = std::collections::HashMap::new();
    for row in &metric_rows {
        joins.insert(
            row.get::<String, _>("day"),
            (
                row.get::<i64, _>("joined"),
                row.get::<i64, _>("left_count"),
            ),
        );
    }

    let snapshot_rows = sqlx::query(
        "SELECT day, members, online FROM member_snapshots WHERE guild_id = ? AND day >= ? ORDER BY day",
    )
    .bind(&gid)
    .bind(&start)
    .fetch_all(pool)
    .await?;
    let mut snapshots = std::collections::HashMap::new();
    for row in &snapshot_rows {
        snapshots.insert(
            row.get::<String, _>("day"),
            (row.get::<i64, _>("members"), row.get::<i64, _>("online")),
        );
    }

    let mut member_points = Vec::new();
    let mut join_points = Vec::new();
    let mut last_members = 0i64;
    for key in day_range(period) {
        let (members, online) = snapshots.get(&key).copied().unwrap_or((last_members, 0));
        if members > 0 {
            last_members = members;
        }
        member_points.push((key.clone(), members, online));
        let (joined, left) = joins.get(&key).copied().unwrap_or((0, 0));
        join_points.push((key, joined, left));
    }

    Ok(PeriodStats {
        joined: aggregate.get("joined"),
        left: aggregate.get("left_count"),
        messages: aggregate.get("messages"),
        automod: aggregate.get("automod"),
        mod_actions: aggregate.get("mod_actions"),
        avg_daily_chatters: chatter_days / days,
        member_points,
        join_points,
    })
}

pub async fn mod_stats_by_moderator(
    pool: &SqlitePool,
    guild_id: u64,
) -> Result<Vec<(String, i64)>> {
    let rows = sqlx::query(
        "SELECT moderator_tag, COUNT(*) AS total FROM cases WHERE guild_id = ?
         GROUP BY moderator_id ORDER BY total DESC LIMIT 10",
    )
    .bind(guild_id.to_string())
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("moderator_tag"), r.get("total")))
        .collect())
}

pub async fn mod_stats_for_target(
    pool: &SqlitePool,
    guild_id: u64,
    target_id: u64,
) -> Result<Vec<(String, i64)>> {
    let rows = sqlx::query(
        "SELECT kind, COUNT(*) AS total FROM cases WHERE guild_id = ? AND target_id = ?
         GROUP BY kind ORDER BY total DESC",
    )
    .bind(guild_id.to_string())
    .bind(target_id.to_string())
    .fetch_all(pool)
    .await?;
    Ok(rows
        .iter()
        .map(|r| (r.get("kind"), r.get("total")))
        .collect())
}

pub async fn create_session(    pool: &SqlitePool,
    token_hash: &str,
    email: &str,
    csrf: &str,
    expires_at: i64,
) -> Result<()> {
    sqlx::query(
        "INSERT INTO sessions (token, email, csrf, created_at, expires_at) VALUES (?, ?, ?, ?, ?)",
    )
    .bind(token_hash)
    .bind(email)
    .bind(csrf)
    .bind(now())
    .bind(expires_at)
    .execute(pool)
    .await?;
    Ok(())
}

#[derive(Clone)]
pub struct Session {
    pub email: String,
    pub csrf: String,
}

pub async fn get_session(pool: &SqlitePool, token_hash: &str) -> Result<Option<Session>> {
    let row = sqlx::query("SELECT email, csrf FROM sessions WHERE token = ? AND expires_at > ?")
        .bind(token_hash)
        .bind(now())
        .fetch_optional(pool)
        .await?;
    Ok(row.map(|r| Session {
        email: r.get("email"),
        csrf: r.get("csrf"),
    }))
}

pub async fn delete_session(pool: &SqlitePool, token_hash: &str) -> Result<()> {
    sqlx::query("DELETE FROM sessions WHERE token = ?")
        .bind(token_hash)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn cleanup_sessions(pool: &SqlitePool) {
    let _ = sqlx::query("DELETE FROM sessions WHERE expires_at <= ?")
        .bind(now())
        .execute(pool)
        .await;
}
