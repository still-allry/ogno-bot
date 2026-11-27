//! JSON API consumed by the React admin panel. Every handler here sits behind
//! `require_auth`; mutating handlers also require the `X-CSRF-Token` header.

use super::{AppState, AuthUser};
use crate::bot;
use crate::db::{self, CaseRow, CustomCommandRow, NoteRow, RankRow, ReactionRoleRow};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use serde::{Deserialize, Serialize};
use serde_json::json;
use twilight_model::id::Id;

pub const COMMAND_LIST: &[(&str, &str, &str)] = &[
    ("ban", "Moderator", "Ban a member"),
    ("kick", "Moderator", "Kick a member"),
    ("warn", "Moderator", "Warn a member"),
    ("mute", "Moderator", "Timeout a member"),
    ("unmute", "Moderator", "Remove a timeout"),
    ("unban", "Moderator", "Unban a user"),
    ("softban", "Moderator", "Ban and unban to clear messages"),
    ("modlogs", "Moderator", "Recent moderation cases"),
    ("warnings", "Moderator", "List warnings"),
    ("delwarn", "Moderator", "Clear one warning"),
    ("clearwarn", "Moderator", "Clear all warnings"),
    ("purge", "Moderator", "Bulk delete messages"),
    ("lock", "Moderator", "Lock a channel"),
    ("unlock", "Moderator", "Unlock a channel"),
    ("lockdown", "Moderator", "Lock or unlock all channels"),
    ("case", "Moderator", "Show a case"),
    ("duration", "Moderator", "Convert a duration"),
    ("modstats", "Moderator", "Moderation statistics"),
    ("note", "Moderator", "Add a note"),
    ("notes", "Moderator", "List notes"),
    ("delnote", "Moderator", "Delete a note"),
    ("clearnotes", "Moderator", "Clear notes"),
    ("temprole", "Moderator", "Temporary role"),
    ("rolepersist", "Moderator", "Persist roles across rejoins"),
    ("rank", "Info", "Claim a rank"),
    ("addrank", "Info", "Create a rank"),
    ("delrank", "Info", "Delete a rank"),
    ("ranks", "Info", "List ranks"),
    ("customcommand", "Info", "Manage custom commands"),
    ("reactionrole", "Info", "Manage reaction roles"),
    ("ping", "Misc", "Check latency"),
    ("uptime", "Misc", "Show uptime"),
    ("serverinfo", "Misc", "Server information"),
    ("whois", "Misc", "User information"),
    ("avatar", "Misc", "Show avatar"),
    ("membercount", "Misc", "Member counts"),
    ("poll", "Misc", "Create a poll"),
    ("remindme", "Misc", "Set a reminder"),
    ("afk", "Misc", "Set AFK"),
    ("highlights", "Misc", "Keyword highlights"),
    ("inviteinfo", "Misc", "Invite information"),
    ("roll", "Misc", "Roll a number"),
];

// ---------------- errors and helpers ----------------

pub struct ApiErr(StatusCode, String);

impl ApiErr {
    fn bad(message: &str) -> Self {
        Self(StatusCode::BAD_REQUEST, message.to_owned())
    }
    fn not_found(message: &str) -> Self {
        Self(StatusCode::NOT_FOUND, message.to_owned())
    }
}

impl IntoResponse for ApiErr {
    fn into_response(self) -> Response {
        (self.0, Json(json!({ "error": self.1 }))).into_response()
    }
}

fn db_err<E>(_: E) -> ApiErr {
    ApiErr(StatusCode::INTERNAL_SERVER_ERROR, "Database error.".into())
}

fn guild_id(state: &AppState) -> u64 {
    state.cfg.allowed_guilds[0]
}

fn require_csrf(user: &AuthUser, headers: &HeaderMap) -> Result<(), ApiErr> {
    let token = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if token == user.csrf {
        Ok(())
    } else {
        Err(ApiErr(StatusCode::FORBIDDEN, "Invalid CSRF token.".into()))
    }
}

/// Keeps only purely numeric entries, dropping blanks and typos.
fn clean_ids(raw: &[String]) -> Vec<String> {
    raw.iter()
        .map(|s| s.trim().to_owned())
        .filter(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
        .collect()
}

fn non_empty(value: Option<String>) -> Option<String> {
    value.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())
}

fn parse_target(raw: &Option<String>) -> Option<u64> {
    raw.as_deref().and_then(|s| s.trim().parse::<u64>().ok())
}

// ---------------- me ----------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Me {
    email: String,
    avatar_initial: String,
    csrf: String,
    guild_name: String,
}

pub async fn me(State(state): State<AppState>, Extension(user): Extension<AuthUser>) -> Json<Me> {
    let guild_name = state
        .cache
        .guild(Id::new(guild_id(&state)))
        .map(|guild| guild.name().to_owned())
        .unwrap_or_else(|| "Ogno Agent".into());
    let avatar_initial = user
        .email
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "O".into());
    Json(Me {
        email: user.email,
        avatar_initial,
        csrf: user.csrf,
        guild_name,
    })
}

// ---------------- dashboard ----------------

#[derive(Deserialize)]
pub struct PeriodQuery {
    period: Option<String>,
}

#[derive(Serialize)]
pub struct MemberPoint {
    label: String,
    members: i64,
    online: i64,
}

#[derive(Serialize)]
pub struct JoinPoint {
    label: String,
    joined: i64,
    left: i64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Dashboard {
    period: String,
    total_members: u64,
    online: usize,
    joined: i64,
    left: i64,
    net: i64,
    messages: i64,
    avg_daily_chatters: i64,
    automod: i64,
    mod_actions: i64,
    member_points: Vec<MemberPoint>,
    join_points: Vec<JoinPoint>,
    recent: Vec<Case>,
}

pub async fn dashboard(
    State(state): State<AppState>,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<Dashboard>, ApiErr> {
    let period = match query.period.as_deref() {
        Some("today") => "today",
        Some("30") => "30",
        _ => "7",
    };
    let gid = guild_id(&state);
    let guild = Id::new(gid);

    let total = state
        .cache
        .guild(guild)
        .and_then(|g| g.member_count())
        .unwrap_or(0);
    let online = bot::presence_count(&state.cache, guild);
    db::snapshot_members(&state.pool, gid, total, online as u64).await;

    let stats = db::period_stats(&state.pool, gid, period)
        .await
        .map_err(db_err)?;
    let recent = db::list_cases(&state.pool, gid, None, None, 6)
        .await
        .unwrap_or_default();

    Ok(Json(Dashboard {
        period: period.to_owned(),
        total_members: total,
        online,
        joined: stats.joined,
        left: stats.left,
        net: stats.joined - stats.left,
        messages: stats.messages,
        avg_daily_chatters: stats.avg_daily_chatters,
        automod: stats.automod,
        mod_actions: stats.mod_actions,
        member_points: stats
            .member_points
            .into_iter()
            .map(|(label, members, online)| MemberPoint { label, members, online })
            .collect(),
        join_points: stats
            .join_points
            .into_iter()
            .map(|(label, joined, left)| JoinPoint { label, joined, left })
            .collect(),
        recent: recent.into_iter().map(Case::from).collect(),
    }))
}

// ---------------- settings ----------------

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    nickname: String,
    timezone: String,
    language: String,
    manager_roles: Vec<String>,
    updates_channel: String,
    disable_warnings: bool,
}

pub async fn get_settings(State(state): State<AppState>) -> Result<Json<Settings>, ApiErr> {
    let cfg = db::load_config(&state.pool, guild_id(&state))
        .await
        .map_err(db_err)?;
    Ok(Json(Settings {
        nickname: cfg.nickname.unwrap_or_default(),
        timezone: cfg.timezone,
        language: cfg.language,
        manager_roles: cfg.manager_role_ids,
        updates_channel: cfg.updates_channel_id.unwrap_or_default(),
        disable_warnings: cfg.disable_warnings,
    }))
}

pub async fn put_settings(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(body): Json<Settings>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    let gid = guild_id(&state);
    let mut cfg = db::load_config(&state.pool, gid).await.map_err(db_err)?;
    cfg.nickname = non_empty(Some(body.nickname));
    if !body.timezone.trim().is_empty() {
        cfg.timezone = body.timezone.trim().to_owned();
    }
    if !body.language.trim().is_empty() {
        cfg.language = body.language.trim().to_owned();
    }
    cfg.manager_role_ids = clean_ids(&body.manager_roles);
    cfg.updates_channel_id = non_empty(Some(body.updates_channel));
    cfg.disable_warnings = body.disable_warnings;
    db::save_config(&state.pool, &cfg).await.map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- modules ----------------

#[derive(Serialize)]
pub struct ModuleDto {
    key: &'static str,
    name: &'static str,
    description: &'static str,
    enabled: bool,
}

pub async fn list_modules(State(state): State<AppState>) -> Json<Vec<ModuleDto>> {
    let gid = guild_id(&state);
    let mut rows = Vec::new();
    for (key, name, description) in db::MODULES {
        rows.push(ModuleDto {
            key,
            name,
            description,
            enabled: db::module_enabled(&state.pool, gid, key).await,
        });
    }
    Json(rows)
}

#[derive(Deserialize)]
pub struct Toggle {
    enabled: bool,
}

pub async fn set_module(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(key): Path<String>,
    Json(body): Json<Toggle>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    if !db::MODULES.iter().any(|(k, _, _)| *k == key) {
        return Err(ApiErr::not_found("Unknown module."));
    }
    db::set_module(&state.pool, guild_id(&state), &key, body.enabled)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- commands ----------------

#[derive(Serialize)]
pub struct CommandDto {
    name: &'static str,
    description: &'static str,
    enabled: bool,
}

#[derive(Serialize)]
pub struct CommandGroup {
    category: &'static str,
    commands: Vec<CommandDto>,
}

pub async fn list_commands(State(state): State<AppState>) -> Json<Vec<CommandGroup>> {
    let gid = guild_id(&state);
    let mut groups: Vec<CommandGroup> = Vec::new();
    for (name, category, description) in COMMAND_LIST {
        let enabled = db::command_enabled(&state.pool, gid, name).await;
        let item = CommandDto {
            name,
            description,
            enabled,
        };
        match groups.iter_mut().find(|g| g.category == *category) {
            Some(group) => group.commands.push(item),
            None => groups.push(CommandGroup {
                category,
                commands: vec![item],
            }),
        }
    }
    Json(groups)
}

pub async fn set_command(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(name): Path<String>,
    Json(body): Json<Toggle>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    if !COMMAND_LIST.iter().any(|(n, _, _)| *n == name) {
        return Err(ApiErr::not_found("Unknown command."));
    }
    db::set_command(&state.pool, guild_id(&state), &name, body.enabled)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- config ----------------

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ServerConfig {
    welcome_channel: String,
    log_channel: String,
    welcome_message: String,
    autoroles: Vec<String>,
    lockdown_channels: Vec<String>,
}

pub async fn get_config(State(state): State<AppState>) -> Result<Json<ServerConfig>, ApiErr> {
    let cfg = db::load_config(&state.pool, guild_id(&state))
        .await
        .map_err(db_err)?;
    Ok(Json(ServerConfig {
        welcome_channel: cfg.welcome_channel_id.unwrap_or_default(),
        log_channel: cfg.log_channel_id.unwrap_or_default(),
        welcome_message: cfg.welcome_message,
        autoroles: cfg.autorole_ids,
        lockdown_channels: cfg.lockdown_channel_ids,
    }))
}

pub async fn put_config(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(body): Json<ServerConfig>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    let gid = guild_id(&state);
    let mut cfg = db::load_config(&state.pool, gid).await.map_err(db_err)?;
    cfg.welcome_channel_id = non_empty(Some(body.welcome_channel));
    cfg.log_channel_id = non_empty(Some(body.log_channel));
    cfg.welcome_message = non_empty(Some(body.welcome_message))
        .unwrap_or_else(|| "Welcome {user} to {server}!".into());
    cfg.autorole_ids = clean_ids(&body.autoroles);
    cfg.lockdown_channel_ids = clean_ids(&body.lockdown_channels);
    db::save_config(&state.pool, &cfg).await.map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- cases ----------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Case {
    id: i64,
    case_no: i64,
    kind: String,
    target_id: String,
    target_tag: String,
    moderator_tag: String,
    reason: String,
    active: bool,
    created: String,
}

impl From<CaseRow> for Case {
    fn from(row: CaseRow) -> Self {
        Self {
            id: row.id,
            case_no: row.case_no,
            kind: row.kind,
            target_id: row.target_id,
            target_tag: row.target_tag,
            moderator_tag: row.moderator_tag,
            reason: row.reason,
            active: row.active,
            created: row.created,
        }
    }
}

#[derive(Deserialize)]
pub struct CaseFilter {
    kind: Option<String>,
    target: Option<String>,
}

pub async fn list_cases(
    State(state): State<AppState>,
    Query(query): Query<CaseFilter>,
) -> Json<Vec<Case>> {
    let kind = query.kind.filter(|k| !k.is_empty());
    let cases = db::list_cases(
        &state.pool,
        guild_id(&state),
        kind.as_deref(),
        parse_target(&query.target),
        200,
    )
    .await
    .unwrap_or_default();
    Json(cases.into_iter().map(Case::from).collect())
}

pub async fn get_case(
    State(state): State<AppState>,
    Path(case_no): Path<i64>,
) -> Result<Json<Case>, ApiErr> {
    match db::get_case(&state.pool, guild_id(&state), case_no).await {
        Ok(Some(case)) => Ok(Json(Case::from(case))),
        Ok(None) => Err(ApiErr::not_found("Case not found.")),
        Err(_) => Err(db_err(())),
    }
}

pub async fn delete_case(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    db::delete_case(&state.pool, guild_id(&state), id)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- warnings ----------------

pub async fn list_warnings(
    State(state): State<AppState>,
    Query(query): Query<CaseFilter>,
) -> Json<Vec<Case>> {
    let warnings = db::list_cases(
        &state.pool,
        guild_id(&state),
        Some("warn"),
        parse_target(&query.target),
        200,
    )
    .await
    .unwrap_or_default();
    Json(
        warnings
            .into_iter()
            .filter(|case| case.active)
            .map(Case::from)
            .collect(),
    )
}

pub async fn clear_warning(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    db::set_case_active(&state.pool, guild_id(&state), id, false)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- notes ----------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Note {
    id: i64,
    target_tag: String,
    author_tag: String,
    content: String,
    created: String,
}

impl From<NoteRow> for Note {
    fn from(row: NoteRow) -> Self {
        Self {
            id: row.id,
            target_tag: row.target_tag,
            author_tag: row.author_tag,
            content: row.content,
            created: row.created,
        }
    }
}

pub async fn list_notes(
    State(state): State<AppState>,
    Query(query): Query<CaseFilter>,
) -> Json<Vec<Note>> {
    let notes = db::list_notes(&state.pool, guild_id(&state), parse_target(&query.target))
        .await
        .unwrap_or_default();
    Json(notes.into_iter().map(Note::from).collect())
}

pub async fn delete_note(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    db::delete_note(&state.pool, guild_id(&state), id)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- custom commands ----------------

#[derive(Serialize)]
pub struct CustomCommand {
    id: i64,
    name: String,
    response: String,
}

impl From<CustomCommandRow> for CustomCommand {
    fn from(row: CustomCommandRow) -> Self {
        Self {
            id: row.id,
            name: row.name,
            response: row.response,
        }
    }
}

#[derive(Deserialize)]
pub struct NewCustomCommand {
    name: String,
    response: String,
}

#[derive(Deserialize)]
pub struct EditCustomCommand {
    response: String,
}

pub async fn list_custom_commands(State(state): State<AppState>) -> Json<Vec<CustomCommand>> {
    let commands = db::list_custom_commands(&state.pool, guild_id(&state))
        .await
        .unwrap_or_default();
    Json(commands.into_iter().map(CustomCommand::from).collect())
}

pub async fn add_custom_command(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(body): Json<NewCustomCommand>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    let name = body.name.trim().to_lowercase();
    let response = body.response.trim().to_owned();
    if name.is_empty() || response.is_empty() {
        return Err(ApiErr::bad("Name and response are required."));
    }
    let gid = guild_id(&state);
    let count = db::list_custom_commands(&state.pool, gid)
        .await
        .map(|c| c.len())
        .unwrap_or(0);
    if count >= 25 {
        return Err(ApiErr::bad("Custom command limit (25) reached."));
    }
    db::add_custom_command(&state.pool, gid, &name, &response)
        .await
        .map_err(|_| ApiErr::bad("A command with that name already exists."))?;
    Ok(StatusCode::CREATED)
}

pub async fn edit_custom_command(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
    Json(body): Json<EditCustomCommand>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    sqlx::query("UPDATE custom_commands SET response = ? WHERE guild_id = ? AND id = ?")
        .bind(body.response.trim())
        .bind(guild_id(&state).to_string())
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

pub async fn delete_custom_command(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    db::delete_custom_command_id(&state.pool, guild_id(&state), id)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- ranks ----------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Rank {
    id: i64,
    role_id: String,
    label: String,
}

impl From<RankRow> for Rank {
    fn from(row: RankRow) -> Self {
        Self {
            id: row.id,
            role_id: row.role_id,
            label: row.label,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewRank {
    role_id: String,
    label: String,
}

pub async fn list_ranks(State(state): State<AppState>) -> Json<Vec<Rank>> {
    let ranks = db::list_ranks(&state.pool, guild_id(&state))
        .await
        .unwrap_or_default();
    Json(ranks.into_iter().map(Rank::from).collect())
}

pub async fn add_rank(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(body): Json<NewRank>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    let role_id = body
        .role_id
        .trim()
        .parse::<u64>()
        .map_err(|_| ApiErr::bad("Role ID must be numeric."))?;
    let label = body.label.trim();
    if label.is_empty() {
        return Err(ApiErr::bad("Label is required."));
    }
    db::add_rank(&state.pool, guild_id(&state), role_id, label)
        .await
        .map_err(|_| ApiErr::bad("Could not add rank."))?;
    Ok(StatusCode::CREATED)
}

pub async fn delete_rank(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    sqlx::query("DELETE FROM ranks WHERE guild_id = ? AND id = ?")
        .bind(guild_id(&state).to_string())
        .bind(id)
        .execute(&state.pool)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------- reaction roles ----------------

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ReactionRole {
    id: i64,
    channel_id: String,
    message_id: String,
    emoji: String,
    role_id: String,
}

impl From<ReactionRoleRow> for ReactionRole {
    fn from(row: ReactionRoleRow) -> Self {
        Self {
            id: row.id,
            channel_id: row.channel_id,
            message_id: row.message_id,
            emoji: row.emoji,
            role_id: row.role_id,
        }
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NewReactionRole {
    channel_id: String,
    message_id: String,
    emoji: String,
    role_id: String,
}

pub async fn list_reaction_roles(State(state): State<AppState>) -> Json<Vec<ReactionRole>> {
    let rows = db::list_reaction_roles(&state.pool, guild_id(&state))
        .await
        .unwrap_or_default();
    Json(rows.into_iter().map(ReactionRole::from).collect())
}

pub async fn add_reaction_role(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Json(body): Json<NewReactionRole>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    let (Ok(channel), Ok(message), Ok(role)) = (
        body.channel_id.trim().parse::<u64>(),
        body.message_id.trim().parse::<u64>(),
        body.role_id.trim().parse::<u64>(),
    ) else {
        return Err(ApiErr::bad("Channel, message and role must be numeric IDs."));
    };
    let emoji = body.emoji.trim();
    if emoji.is_empty() {
        return Err(ApiErr::bad("Emoji is required."));
    }
    db::add_reaction_role(&state.pool, guild_id(&state), channel, message, emoji, role)
        .await
        .map_err(|_| ApiErr::bad("Could not add reaction role."))?;
    Ok(StatusCode::CREATED)
}

pub async fn delete_reaction_role(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiErr> {
    require_csrf(&user, &headers)?;
    db::delete_reaction_role(&state.pool, guild_id(&state), id)
        .await
        .map_err(db_err)?;
    Ok(StatusCode::NO_CONTENT)
}
