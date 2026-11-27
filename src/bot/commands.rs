use crate::bot::{self, Context};
use crate::db;
use anyhow::Result;
use rand::RngExt;
use std::time::Instant;
use twilight_http::request::channel::reaction::RequestReactionType;
use twilight_http::request::AuditLogReason;
use twilight_interactions::command::{CommandInputData, CommandModel, CreateCommand};
use twilight_model::application::command::Command;
use twilight_model::application::interaction::application_command::CommandData;
use twilight_model::id::Id;
use twilight_model::id::marker::{ChannelMarker, RoleMarker, UserMarker};
use twilight_model::util::Timestamp;

pub const MOD_COMMANDS: &[&str] = &[
    "ban",
    "kick",
    "warn",
    "mute",
    "unmute",
    "unban",
    "softban",
    "modlogs",
    "warnings",
    "delwarn",
    "clearwarn",
    "purge",
    "lock",
    "unlock",
    "case",
    "lockdown",
    "modstats",
    "note",
    "notes",
    "delnote",
    "clearnotes",
    "temprole",
    "rolepersist",
];

fn parse<T: CommandModel>(data: &CommandData) -> Result<T> {
    Ok(T::from_interaction(CommandInputData::from(data.clone()))?)
}

// ---------------- Moderation ----------------

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "ban", desc = "Ban a member from the server")]
pub struct Ban {
    #[command(desc = "Member to ban")]
    pub user: Id<UserMarker>,
    #[command(desc = "Reason for the ban")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "kick", desc = "Kick a member from the server")]
pub struct Kick {
    #[command(desc = "Member to kick")]
    pub user: Id<UserMarker>,
    #[command(desc = "Reason for the kick")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "warn", desc = "Warn a member")]
pub struct Warn {
    #[command(desc = "Member to warn")]
    pub user: Id<UserMarker>,
    #[command(desc = "Reason for the warning")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "mute", desc = "Timeout a member")]
pub struct Mute {
    #[command(desc = "Member to mute")]
    pub user: Id<UserMarker>,
    #[command(desc = "Duration, for example 10m or 1h30m")]
    pub duration: Option<String>,
    #[command(desc = "Reason for the mute")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "unmute", desc = "Remove a member's timeout")]
pub struct Unmute {
    #[command(desc = "Member to unmute")]
    pub user: Id<UserMarker>,
    #[command(desc = "Reason")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "unban", desc = "Unban a user by ID")]
pub struct Unban {
    #[command(desc = "User ID to unban")]
    pub user: Id<UserMarker>,
    #[command(desc = "Reason")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "softban", desc = "Ban and immediately unban to delete messages")]
pub struct Softban {
    #[command(desc = "Member to softban")]
    pub user: Id<UserMarker>,
    #[command(desc = "Reason")]
    pub reason: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "modlogs", desc = "Show recent moderation cases")]
pub struct Modlogs {
    #[command(desc = "Only show cases for this user")]
    pub user: Option<Id<UserMarker>>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "warnings", desc = "List active warnings for a member")]
pub struct Warnings {
    #[command(desc = "Member to check")]
    pub user: Id<UserMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "delwarn", desc = "Clear a warning by case number")]
pub struct Delwarn {
    #[command(desc = "Case number")]
    pub case: i64,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "clearwarn", desc = "Clear all warnings for a member")]
pub struct Clearwarn {
    #[command(desc = "Member to clear")]
    pub user: Id<UserMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "purge", desc = "Delete recent messages in this channel")]
pub struct Purge {
    #[command(desc = "Number of messages (1-100)", min_value = 1, max_value = 100)]
    pub count: i64,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "lock", desc = "Stop @everyone from sending messages in a channel")]
pub struct Lock {
    #[command(desc = "Channel, defaults to the current channel")]
    pub channel: Option<Id<ChannelMarker>>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "unlock", desc = "Restore message sending in a channel")]
pub struct Unlock {
    #[command(desc = "Channel, defaults to the current channel")]
    pub channel: Option<Id<ChannelMarker>>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "case", desc = "Show a moderation case")]
pub struct CaseCommand {
    #[command(desc = "Case number")]
    pub case: i64,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "duration", desc = "Convert a duration like 1h30m to seconds")]
pub struct DurationCommand {
    #[command(desc = "Duration, for example 1h30m")]
    pub duration: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "lockdown", desc = "Lock or unlock all text channels")]
pub struct Lockdown {
    #[command(desc = "on or off")]
    pub action: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "modstats", desc = "Moderation statistics")]
pub struct Modstats {
    #[command(desc = "Stats for actions against this user")]
    pub user: Option<Id<UserMarker>>,
}

// ---------------- Notes ----------------

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "note", desc = "Add a private moderator note")]
pub struct Note {
    #[command(desc = "Member the note is about")]
    pub user: Id<UserMarker>,
    #[command(desc = "Note content")]
    pub text: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "notes", desc = "List moderator notes for a member")]
pub struct Notes {
    #[command(desc = "Member to check")]
    pub user: Id<UserMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "delnote", desc = "Delete a note by ID")]
pub struct Delnote {
    #[command(desc = "Note ID")]
    pub id: i64,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "clearnotes", desc = "Delete all notes for a member")]
pub struct Clearnotes {
    #[command(desc = "Member to clear")]
    pub user: Id<UserMarker>,
}

// ---------------- Timed roles & ranks ----------------

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "temprole", desc = "Give a role for a limited time")]
pub struct Temprole {
    #[command(desc = "Member to give the role")]
    pub user: Id<UserMarker>,
    #[command(desc = "Role to give")]
    pub role: Id<RoleMarker>,
    #[command(desc = "Duration, for example 7d")]
    pub duration: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "rolepersist", desc = "Roles re-applied when a member rejoins")]
pub enum RolepersistCommand {
    #[command(name = "add")]
    Add(RolepersistAdd),
    #[command(name = "remove")]
    Remove(RolepersistRemove),
    #[command(name = "list")]
    List(RolepersistList),
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Persist a role across rejoins")]
pub struct RolepersistAdd {
    #[command(desc = "Role to persist")]
    pub role: Id<RoleMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Stop persisting a role")]
pub struct RolepersistRemove {
    #[command(desc = "Role to remove")]
    pub role: Id<RoleMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "List persisted roles")]
pub struct RolepersistList {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "rank", desc = "Give yourself a self-assignable rank")]
pub struct RankCommand {
    #[command(desc = "Rank label")]
    pub rank: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "addrank", desc = "Create a self-assignable rank")]
pub struct Addrank {
    #[command(desc = "Role to assign")]
    pub role: Id<RoleMarker>,
    #[command(desc = "Display label")]
    pub label: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "delrank", desc = "Delete a self-assignable rank")]
pub struct Delrank {
    #[command(desc = "Role of the rank")]
    pub role: Id<RoleMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "ranks", desc = "List self-assignable ranks")]
pub struct Ranks {}

// ---------------- Custom commands & reaction roles ----------------

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "customcommand", desc = "Manage custom text commands")]
pub enum CustomCommandCommand {
    #[command(name = "add")]
    Add(CustomCommandAdd),
    #[command(name = "remove")]
    Remove(CustomCommandRemove),
    #[command(name = "list")]
    List(CustomCommandList),
    #[command(name = "run")]
    Run(CustomCommandRun),
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add a custom command")]
pub struct CustomCommandAdd {
    #[command(desc = "Trigger text")]
    pub name: String,
    #[command(desc = "Response text")]
    pub response: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Remove a custom command")]
pub struct CustomCommandRemove {
    #[command(desc = "Trigger text")]
    pub name: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "List custom commands")]
pub struct CustomCommandList {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "run", desc = "Run a custom command")]
pub struct CustomCommandRun {
    #[command(desc = "Trigger text")]
    pub name: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "reactionrole", desc = "Create and manage reaction roles")]
pub enum ReactionRoleCommand {
    #[command(name = "create")]
    Create(ReactionRoleCreate),
    #[command(name = "list")]
    List(ReactionRoleList),
    #[command(name = "remove")]
    Remove(ReactionRoleRemove),
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "create", desc = "Post a reaction role message")]
pub struct ReactionRoleCreate {
    #[command(desc = "Channel to post in")]
    pub channel: Id<ChannelMarker>,
    #[command(desc = "Message text")]
    pub message: String,
    #[command(desc = "Unicode emoji")]
    pub emoji: String,
    #[command(desc = "Role to grant")]
    pub role: Id<RoleMarker>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "List reaction roles")]
pub struct ReactionRoleList {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Remove a reaction role by ID")]
pub struct ReactionRoleRemove {
    #[command(desc = "Reaction role ID")]
    pub id: i64,
}

// ---------------- Utility ----------------

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "ping", desc = "Check bot latency")]
pub struct Ping {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "uptime", desc = "Show bot uptime")]
pub struct Uptime {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "serverinfo", desc = "Show server information")]
pub struct Serverinfo {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "whois", desc = "Show information about a user")]
pub struct Whois {
    #[command(desc = "User, defaults to you")]
    pub user: Option<Id<UserMarker>>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "avatar", desc = "Show a user's avatar")]
pub struct AvatarCommand {
    #[command(desc = "User, defaults to you")]
    pub user: Option<Id<UserMarker>>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "membercount", desc = "Show member and online counts")]
pub struct Membercount {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "poll", desc = "Create a quick poll")]
pub struct PollCommand {
    #[command(desc = "Poll question")]
    pub question: String,
    #[command(desc = "Options separated by |")]
    pub options: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remindme", desc = "Set a reminder")]
pub struct Remindme {
    #[command(desc = "When, for example 10m or 2h")]
    pub duration: String,
    #[command(desc = "Reminder text")]
    pub text: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "afk", desc = "Set your AFK status")]
pub struct AfkCommand {
    #[command(desc = "AFK message")]
    pub message: Option<String>,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "highlights", desc = "Manage keyword highlights")]
pub enum HighlightsCommand {
    #[command(name = "add")]
    Add(HighlightsAdd),
    #[command(name = "remove")]
    Remove(HighlightsRemove),
    #[command(name = "list")]
    List(HighlightsList),
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "add", desc = "Add a highlight keyword")]
pub struct HighlightsAdd {
    #[command(desc = "Keyword")]
    pub keyword: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "remove", desc = "Remove a highlight keyword")]
pub struct HighlightsRemove {
    #[command(desc = "Keyword")]
    pub keyword: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "list", desc = "List your keywords")]
pub struct HighlightsList {}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "inviteinfo", desc = "Show information about an invite")]
pub struct Inviteinfo {
    #[command(desc = "Invite code or URL")]
    pub code: String,
}

#[derive(CommandModel, CreateCommand, Debug)]
#[command(name = "roll", desc = "Roll a random number")]
pub struct RollCommand {
    #[command(desc = "Number of sides", min_value = 2, max_value = 1000)]
    pub sides: Option<i64>,
}

pub fn all_commands() -> Vec<Command> {
    vec![
        Ban::create_command().into(),
        Kick::create_command().into(),
        Warn::create_command().into(),
        Mute::create_command().into(),
        Unmute::create_command().into(),
        Unban::create_command().into(),
        Softban::create_command().into(),
        Modlogs::create_command().into(),
        Warnings::create_command().into(),
        Delwarn::create_command().into(),
        Clearwarn::create_command().into(),
        Purge::create_command().into(),
        Lock::create_command().into(),
        Unlock::create_command().into(),
        CaseCommand::create_command().into(),
        DurationCommand::create_command().into(),
        Lockdown::create_command().into(),
        Modstats::create_command().into(),
        Note::create_command().into(),
        Notes::create_command().into(),
        Delnote::create_command().into(),
        Clearnotes::create_command().into(),
        Temprole::create_command().into(),
        RolepersistCommand::create_command().into(),
        RankCommand::create_command().into(),
        Addrank::create_command().into(),
        Delrank::create_command().into(),
        Ranks::create_command().into(),
        CustomCommandCommand::create_command().into(),
        ReactionRoleCommand::create_command().into(),
        Ping::create_command().into(),
        Uptime::create_command().into(),
        Serverinfo::create_command().into(),
        Whois::create_command().into(),
        AvatarCommand::create_command().into(),
        Membercount::create_command().into(),
        PollCommand::create_command().into(),
        Remindme::create_command().into(),
        AfkCommand::create_command().into(),
        HighlightsCommand::create_command().into(),
        Inviteinfo::create_command().into(),
        RollCommand::create_command().into(),
    ]
}

pub async fn dispatch(
    ctx: &Context,
    interaction: &twilight_model::application::interaction::Interaction,
    name: &str,
    data: &CommandData,
    cfg: &db::GuildConfig,
) -> Result<()> {
    let Some(guild_id) = interaction.guild_id else {
        return Ok(());
    };
    let guild = guild_id.get();

    match name {
        "ban" => {
            let cmd: Ban = parse(data)?;
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            ctx.http
                .create_ban(guild_id, cmd.user)
                .reason(&reason)
                .await?;
            let case = bot::open_case(ctx, interaction, "ban", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(ctx, interaction, format!("🔨 Banned **{tag}**. Case #{case}"), true).await
        }
        "kick" => {
            let cmd: Kick = parse(data)?;
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            ctx.http
                .remove_guild_member(guild_id, cmd.user)
                .reason(&reason)
                .await?;
            let case = bot::open_case(ctx, interaction, "kick", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(ctx, interaction, format!("👢 Kicked **{tag}**. Case #{case}"), true).await
        }
        "warn" => {
            let cmd: Warn = parse(data)?;
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            let case = bot::open_case(ctx, interaction, "warn", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(ctx, interaction, format!("⚠️ Warned **{tag}**. Case #{case}"), true).await
        }
        "mute" => {
            let cmd: Mute = parse(data)?;
            let duration = cmd
                .duration
                .as_deref()
                .and_then(bot::parse_duration)
                .unwrap_or(600);
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            let until = Timestamp::from_secs(db::now() + duration)?;
            ctx.http
                .update_guild_member(guild_id, cmd.user)
                .communication_disabled_until(Some(until))
                .await?;
            let case = bot::open_case(ctx, interaction, "mute", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(
                ctx,
                interaction,
                format!(
                    "🔇 Muted **{tag}** for {}. Case #{case}",
                    bot::format_duration(duration)
                ),
                true,
            )
            .await
        }
        "unmute" => {
            let cmd: Unmute = parse(data)?;
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            ctx.http
                .update_guild_member(guild_id, cmd.user)
                .communication_disabled_until(None)
                .await?;
            let case = bot::open_case(ctx, interaction, "unmute", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(ctx, interaction, format!("🔊 Unmuted **{tag}**. Case #{case}"), true).await
        }
        "unban" => {
            let cmd: Unban = parse(data)?;
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            ctx.http.delete_ban(guild_id, cmd.user).await?;
            let case = bot::open_case(ctx, interaction, "unban", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(ctx, interaction, format!("✅ Unbanned **{tag}**. Case #{case}"), true).await
        }
        "softban" => {
            let cmd: Softban = parse(data)?;
            let reason = cmd.reason.unwrap_or_else(|| "No reason provided".into());
            let tag = ctx.user_tag(cmd.user).await;
            ctx.http
                .create_ban(guild_id, cmd.user)
                .reason(&reason)
                .await?;
            ctx.http.delete_ban(guild_id, cmd.user).await?;
            let case = bot::open_case(ctx, interaction, "softban", cmd.user.get(), &tag, &reason, true).await?;
            bot::reply(ctx, interaction, format!("🧹 Softbanned **{tag}**. Case #{case}"), true).await
        }
        "modlogs" => {
            let cmd: Modlogs = parse(data)?;
            let cases = db::list_cases(
                &ctx.pool,
                guild,
                None,
                cmd.user.map(|u| u.get()),
                10,
            )
            .await?;
            if cases.is_empty() {
                return bot::reply(ctx, interaction, "No cases found.", true).await;
            }
            let body = cases
                .iter()
                .map(|c| {
                    format!(
                        "#{} {} {} {}",
                        c.case_no,
                        c.kind,
                        c.target_tag,
                        if c.active { "" } else { "(cleared)" }
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            bot::reply(ctx, interaction, format!("📋 Recent cases:\n{body}"), true).await
        }
        "warnings" => {
            let cmd: Warnings = parse(data)?;
            let all = db::list_cases(&ctx.pool, guild, Some("warn"), Some(cmd.user.get()), 50).await?;
            let active: Vec<_> = all.iter().filter(|c| c.active).collect();
            if active.is_empty() {
                return bot::reply(ctx, interaction, "No active warnings.", true).await;
            }
            let body = active
                .iter()
                .map(|c| format!("#{} · {} · {}", c.case_no, c.reason, c.created))
                .collect::<Vec<_>>()
                .join("\n");
            bot::reply(
                ctx,
                interaction,
                format!("⚠️ Active warnings for <@{}>:\n{body}", cmd.user),
                true,
            )
            .await
        }
        "delwarn" => {
            let cmd: Delwarn = parse(data)?;
            let Some(case) = db::get_case(&ctx.pool, guild, cmd.case).await? else {
                return bot::reply(ctx, interaction, "Case not found.", true).await;
            };
            if case.kind != "warn" {
                return bot::reply(ctx, interaction, "That case is not a warning.", true).await;
            }
            db::set_case_active(&ctx.pool, guild, case.id, false).await?;
            bot::reply(ctx, interaction, format!("✅ Warning #{} cleared.", cmd.case), true).await
        }
        "clearwarn" => {
            let cmd: Clearwarn = parse(data)?;
            let count = db::clear_warnings(&ctx.pool, guild, cmd.user.get()).await?;
            bot::reply(
                ctx,
                interaction,
                format!("✅ Cleared {count} warning(s) for <@{}>.", cmd.user),
                true,
            )
            .await
        }
        "purge" => {
            let cmd: Purge = parse(data)?;
            let Some(channel) = interaction.channel_id else {
                return bot::reply(ctx, interaction, "No channel context.", true).await;
            };
            let messages = ctx
                .http
                .channel_messages(channel)
                .limit(cmd.count as u16)
                .await?
                .models()
                .await?;
            let ids: Vec<_> = messages.iter().map(|m| m.id).collect();
            if ids.is_empty() {
                return bot::reply(ctx, interaction, "No messages to delete.", true).await;
            }
            let deleted = if ids.len() == 1 {
                ctx.http.delete_message(channel, ids[0]).await?;
                1
            } else {
                ctx.http.delete_messages(channel, &ids).await?;
                ids.len()
            };
            db::bump_metric(&ctx.pool, guild, "mod_actions", 1).await;
            ctx.log_action(
                guild,
                &format!(
                    "🧹 **Purge** · {deleted} messages in <#{channel}> by {}",
                    bot::actor(interaction).1
                ),
            )
            .await;
            bot::reply(ctx, interaction, format!("🧹 Deleted {deleted} messages."), true).await
        }
        "lock" | "unlock" => {
            let (channel, locked) = if name == "lock" {
                let cmd: Lock = parse(data)?;
                (cmd.channel.or(interaction.channel_id), true)
            } else {
                let cmd: Unlock = parse(data)?;
                (cmd.channel.or(interaction.channel_id), false)
            };
            let Some(channel) = channel else {
                return bot::reply(ctx, interaction, "No channel context.", true).await;
            };
            let overwrite = bot::lock_overwrite(guild, true);
            if locked {
                ctx.http
                    .update_channel_permission(channel, &overwrite)
                    .await?;
            } else {
                ctx.http
                    .delete_channel_permission(channel)
                    .role(Id::new(guild))
                    .await?;
            };
            db::bump_metric(&ctx.pool, guild, "mod_actions", 1).await;
            bot::reply(
                ctx,
                interaction,
                if locked {
                    format!("🔒 Locked <#{channel}>.")
                } else {
                    format!("🔓 Unlocked <#{channel}>.")
                },
                true,
            )
            .await
        }
        "case" => {
            let cmd: CaseCommand = parse(data)?;
            let Some(case) = db::get_case(&ctx.pool, guild, cmd.case).await? else {
                return bot::reply(ctx, interaction, "Case not found.", true).await;
            };
            bot::reply(
                ctx,
                interaction,
                format!(
                    "📋 **Case #{}** · {}\nTarget: {}\nModerator: {}\nReason: {}\nStatus: {}\nCreated: {}",
                    case.case_no,
                    case.kind,
                    case.target_tag,
                    case.moderator_tag,
                    case.reason,
                    if case.active { "active" } else { "inactive" },
                    case.created
                ),
                true,
            )
            .await
        }
        "duration" => {
            let cmd: DurationCommand = parse(data)?;
            match bot::parse_duration(&cmd.duration) {
                Some(seconds) => {
                    bot::reply(
                        ctx,
                        interaction,
                        format!("⏱️ {} = {seconds} seconds", bot::format_duration(seconds)),
                        true,
                    )
                    .await
                }
                None => bot::reply(ctx, interaction, "Invalid duration. Try 10m, 2h or 7d.", true).await,
            }
        }
        "lockdown" => {
            let cmd: Lockdown = parse(data)?;
            let locked = matches!(cmd.action.as_str(), "on" | "lock" | "true");
            let channels = if cfg.lockdown_channel_ids.is_empty() {
                ctx.http
                    .guild_channels(guild_id)
                    .await?
                    .models()
                    .await?
                    .into_iter()
                    .filter(|c| bot::channel_is_text(c.kind))
                    .map(|c| c.id.get())
                    .collect::<Vec<_>>()
            } else {
                cfg.lockdown_channel_ids
                    .iter()
                    .filter_map(|c| c.parse().ok())
                    .collect()
            };
            let overwrite = bot::lock_overwrite(guild, true);
            let mut changed = 0;
            for channel in &channels {
                let result = if locked {
                    ctx.http
                        .update_channel_permission(Id::new(*channel), &overwrite)
                        .await
                } else {
                    ctx.http
                        .delete_channel_permission(Id::new(*channel))
                        .role(Id::new(guild))
                        .await
                };
                if result.is_ok() {
                    changed += 1;
                }
            }
            db::bump_metric(&ctx.pool, guild, "mod_actions", 1).await;
            bot::reply(
                ctx,
                interaction,
                format!(
                    "{} {changed} channel(s).",
                    if locked { "🔒 Locked" } else { "🔓 Unlocked" }
                ),
                true,
            )
            .await
        }
        "modstats" => {
            let cmd: Modstats = parse(data)?;
            let rows = match cmd.user {
                Some(user) => db::mod_stats_for_target(&ctx.pool, guild, user.get()).await?,
                None => db::mod_stats_by_moderator(&ctx.pool, guild).await?,
            };
            if rows.is_empty() {
                return bot::reply(ctx, interaction, "No moderation stats yet.", true).await;
            }
            let body = rows
                .iter()
                .map(|(label, count)| format!("{label}: {count}"))
                .collect::<Vec<_>>()
                .join("\n");
            bot::reply(ctx, interaction, format!("📊 Moderation stats:\n{body}"), true).await
        }
        "note" => {
            let cmd: Note = parse(data)?;
            let (author_id, author_tag) = bot::actor(interaction);
            let tag = ctx.user_tag(cmd.user).await;
            let id = db::add_note(
                &ctx.pool,
                db::NewNote {
                    guild_id: guild,
                    target_id: cmd.user.get(),
                    target_tag: &tag,
                    author_id,
                    author_tag: &author_tag,
                    content: &cmd.text,
                },
            )
            .await?;
            bot::reply(ctx, interaction, format!("📝 Note #{id} saved for **{tag}**."), true).await
        }
        "notes" => {
            let cmd: Notes = parse(data)?;
            let notes = db::list_notes(&ctx.pool, guild, Some(cmd.user.get())).await?;
            if notes.is_empty() {
                return bot::reply(ctx, interaction, "No notes for this member.", true).await;
            }
            let body = notes
                .iter()
                .map(|n| format!("#{} · {} · {}", n.id, n.content, n.created))
                .collect::<Vec<_>>()
                .join("\n");
            bot::reply(
                ctx,
                interaction,
                format!("📝 Notes for <@{}>:\n{body}", cmd.user),
                true,
            )
            .await
        }
        "delnote" => {
            let cmd: Delnote = parse(data)?;
            db::delete_note(&ctx.pool, guild, cmd.id).await?;
            bot::reply(ctx, interaction, format!("🗑️ Note #{} deleted.", cmd.id), true).await
        }
        "clearnotes" => {
            let cmd: Clearnotes = parse(data)?;
            db::clear_notes(&ctx.pool, guild, cmd.user.get()).await?;
            bot::reply(
                ctx,
                interaction,
                format!("🗑️ Notes for <@{}> cleared.", cmd.user),
                true,
            )
            .await
        }
        "temprole" => {
            let cmd: Temprole = parse(data)?;
            let Some(duration) = bot::parse_duration(&cmd.duration) else {
                return bot::reply(ctx, interaction, "Invalid duration.", true).await;
            };
            ctx.http
                .add_guild_member_role(guild_id, cmd.user, cmd.role)
                .await?;
            db::add_temprole(
                &ctx.pool,
                guild,
                cmd.user.get(),
                cmd.role.get(),
                db::now() + duration,
            )
            .await?;
            bot::reply(
                ctx,
                interaction,
                format!(
                    "⏳ Gave <@&{}> to <@{}> for {}.",
                    cmd.role,
                    cmd.user,
                    bot::format_duration(duration)
                ),
                true,
            )
            .await
        }
        "rolepersist" => {
            let cmd: RolepersistCommand = parse(data)?;
            match cmd {
                RolepersistCommand::Add(cmd) => {
                    let role = cmd.role;
                    db::add_persist_role(&ctx.pool, guild, role.get()).await?;
                    bot::reply(
                        ctx,
                        interaction,
                        format!("♻️ <@&{}> will be re-applied on rejoin.", role),
                        true,
                    )
                    .await
                }
                RolepersistCommand::Remove(cmd) => {
                    let role = cmd.role;
                    db::remove_persist_role(&ctx.pool, guild, role.get()).await?;
                    bot::reply(
                        ctx,
                        interaction,
                        format!("Removed persisted role <@&{}>.", role),
                        true,
                    )
                    .await
                }
                RolepersistCommand::List(_) => {
                    let roles = db::list_persist_roles(&ctx.pool, guild).await?;
                    if roles.is_empty() {
                        return bot::reply(ctx, interaction, "No persisted roles.", true).await;
                    }
                    let body = roles
                        .iter()
                        .map(|r| format!("<@&{r}>"))
                        .collect::<Vec<_>>()
                        .join(", ");
                    bot::reply(ctx, interaction, format!("♻️ Persisted roles: {body}"), true).await
                }
            }
        }
        "rank" => {
            let cmd: RankCommand = parse(data)?;
            let Some(role) = db::find_rank(&ctx.pool, guild, &cmd.rank).await? else {
                return bot::reply(ctx, interaction, "Rank not found. Try /ranks.", true).await;
            };
            let (user_id, _) = bot::actor(interaction);
            ctx.http
                .add_guild_member_role(guild_id, Id::new(user_id), Id::new(role))
                .await?;
            bot::reply(
                ctx,
                interaction,
                format!("✅ Gave you the **{}** rank.", cmd.rank),
                true,
            )
            .await
        }
        "addrank" => {
            let cmd: Addrank = parse(data)?;
            db::add_rank(&ctx.pool, guild, cmd.role.get(), &cmd.label).await?;
            bot::reply(
                ctx,
                interaction,
                format!("✅ Rank **{}** -> <@&{}>.", cmd.label, cmd.role),
                true,
            )
            .await
        }
        "delrank" => {
            let cmd: Delrank = parse(data)?;
            db::delete_rank(&ctx.pool, guild, cmd.role.get()).await?;
            bot::reply(
                ctx,
                interaction,
                format!("🗑️ Rank for <@&{}> deleted.", cmd.role),
                true,
            )
            .await
        }
        "ranks" => {
            let _: Ranks = parse(data)?;
            let ranks = db::list_ranks(&ctx.pool, guild).await?;
            if ranks.is_empty() {
                return bot::reply(ctx, interaction, "No ranks configured.", true).await;
            }
            let body = ranks
                .iter()
                .map(|r| format!("**{}** · <@&{}>", r.label, r.role_id))
                .collect::<Vec<_>>()
                .join("\n");
            bot::reply(ctx, interaction, format!("🏷️ Ranks:\n{body}"), true).await
        }
        "customcommand" => {
            let cmd: CustomCommandCommand = parse(data)?;
            match cmd {
                CustomCommandCommand::Add(cmd) => {
                    let CustomCommandAdd { name, response } = cmd;
                    let count = db::list_custom_commands(&ctx.pool, guild).await?.len();
                    if count >= 25 {
                        return bot::reply(
                            ctx,
                            interaction,
                            "❌ Custom command limit (25) reached.",
                            true,
                        )
                        .await;
                    }
                    if name.len() > 32 || response.len() > 2000 {
                        return bot::reply(
                            ctx,
                            interaction,
                            "❌ Name max 32 chars, response max 2000 chars.",
                            true,
                        )
                        .await;
                    }
                    if db::add_custom_command(&ctx.pool, guild, &name, &response)
                        .await
                        .is_err()
                    {
                        return bot::reply(
                            ctx,
                            interaction,
                            "❌ That name already exists.",
                            true,
                        )
                        .await;
                    }
                    bot::reply(ctx, interaction, format!("✅ Custom command `{name}` added."), true).await
                }
                CustomCommandCommand::Remove(cmd) => {
                    let name = cmd.name;
                    let removed = db::delete_custom_command(&ctx.pool, guild, &name).await?;
                    bot::reply(
                        ctx,
                        interaction,
                        if removed > 0 {
                            format!("🗑️ Removed `{name}`.")
                        } else {
                            "Command not found.".into()
                        },
                        true,
                    )
                    .await
                }
                CustomCommandCommand::List(_) => {
                    let commands = db::list_custom_commands(&ctx.pool, guild).await?;
                    if commands.is_empty() {
                        return bot::reply(ctx, interaction, "No custom commands.", true).await;
                    }
                    let body = commands
                        .iter()
                        .map(|c| format!("`{}`", c.name))
                        .collect::<Vec<_>>()
                        .join(", ");
                    bot::reply(ctx, interaction, format!("Custom commands: {body}"), true).await
                }
                CustomCommandCommand::Run(cmd) => {
                    let name = cmd.name;
                    match db::get_custom_command(&ctx.pool, guild, &name).await? {
                        Some(response) => bot::reply(ctx, interaction, response, false).await,
                        None => bot::reply(ctx, interaction, "Command not found.", true).await,
                    }
                }
            }
        }
        "reactionrole" => {
            let cmd: ReactionRoleCommand = parse(data)?;
            match cmd {
                ReactionRoleCommand::Create(cmd) => {
                    let ReactionRoleCreate {
                        channel,
                        message,
                        emoji,
                        role,
                    } = cmd;
                    if emoji.starts_with('<') || emoji.len() > 32 {
                        return bot::reply(
                            ctx,
                            interaction,
                            "❌ Use one unicode emoji.",
                            true,
                        )
                        .await;
                    }
                    let sent = ctx
                        .http
                        .create_message(channel)
                        .content(&format!("{message}\n\nReact with {emoji} to get <@&{role}>."))
                        .await?
                        .model()
                        .await?;
                    ctx.http
                        .create_reaction(
                            channel,
                            sent.id,
                            &RequestReactionType::Unicode { name: &emoji },
                        )
                        .await?;
                    db::add_reaction_role(
                        &ctx.pool,
                        guild,
                        channel.get(),
                        sent.id.get(),
                        &emoji,
                        role.get(),
                    )
                    .await?;
                    bot::reply(
                        ctx,
                        interaction,
                        format!("✅ Reaction role posted in <#{channel}>."),
                        true,
                    )
                    .await
                }
                ReactionRoleCommand::List(_) => {
                    let roles = db::list_reaction_roles(&ctx.pool, guild).await?;
                    if roles.is_empty() {
                        return bot::reply(ctx, interaction, "No reaction roles.", true).await;
                    }
                    let body = roles
                        .iter()
                        .map(|r| {
                            format!(
                                "#{} · {} · <@&{}> · message {}",
                                r.id, r.emoji, r.role_id, r.message_id
                            )
                        })
                        .collect::<Vec<_>>()
                        .join("\n");
                    bot::reply(ctx, interaction, format!("Reaction roles:\n{body}"), true).await
                }
                ReactionRoleCommand::Remove(cmd) => {
                    db::delete_reaction_role(&ctx.pool, guild, cmd.id).await?;
                    bot::reply(ctx, interaction, format!("🗑️ Reaction role #{} removed.", cmd.id), true)
                        .await
                }
            }
        }
        "ping" => {
            let _: Ping = parse(data)?;
            let start = Instant::now();
            let _ = ctx.http.current_user().await?;
            bot::reply(
                ctx,
                interaction,
                format!("🏓 Pong! Round trip {} ms", start.elapsed().as_millis()),
                true,
            )
            .await
        }
        "uptime" => {
            let _: Uptime = parse(data)?;
            bot::reply(
                ctx,
                interaction,
                format!(
                    "⏱️ Uptime: {}",
                    bot::format_duration(ctx.started.elapsed().as_secs() as i64)
                ),
                true,
            )
            .await
        }
        "serverinfo" => {
            let _: Serverinfo = parse(data)?;
            let Some(cached) = ctx.cache.guild(guild_id) else {
                return bot::reply(ctx, interaction, "Server not cached yet, try again.", true).await;
            };
            let roles = ctx.cache.guild_roles(guild_id).map(|r| r.len()).unwrap_or(0);
            let channels = ctx.cache.guild_channels(guild_id).map(|c| c.len()).unwrap_or(0);
            bot::reply(
                ctx,
                interaction,
                format!(
                    "🏰 **{}** (`{}`)\nMembers: {}\nOnline: {}\nOwner: <@{}>\nRoles: {roles}\nChannels: {channels}",
                    cached.name(),
                    cached.id(),
                    cached.member_count().unwrap_or(0),
                    bot::online_count(ctx, guild_id),
                    cached.owner_id()
                ),
                true,
            )
            .await
        }
        "whois" => {
            let cmd: Whois = parse(data)?;
            let (author_id, _) = bot::actor(interaction);
            let user_id = cmd.user.unwrap_or_else(|| Id::new(author_id));
            let member = ctx.http.guild_member(guild_id, user_id).await?.model().await.ok();
            let user = match &member {
                Some(member) => member.user.clone(),
                None => ctx.http.user(user_id).await?.model().await?,
            };
            let joined = member
                .as_ref()
                .and_then(|m| m.joined_at)
                .map(|t| db::fmt_ts(t.as_secs()))
                .unwrap_or_else(|| "-".into());
            let roles = member
                .as_ref()
                .map(|m| m.roles.len())
                .unwrap_or(0);
            bot::reply(
                ctx,
                interaction,
                format!(
                    "👤 **{}** (`{}`)\nBot: {}\nJoined: {joined}\nRoles: {roles}",
                    bot::user_tag(&user),
                    user.id,
                    if user.bot { "yes" } else { "no" }
                ),
                true,
            )
            .await
        }
        "avatar" => {
            let cmd: AvatarCommand = parse(data)?;
            let (author_id, _) = bot::actor(interaction);
            let user_id = cmd.user.unwrap_or_else(|| Id::new(author_id));
            let user = ctx.http.user(user_id).await?.model().await?;
            bot::reply(ctx, interaction, bot::avatar_url(&user), true).await
        }
        "membercount" => {
            let _: Membercount = parse(data)?;
            let total = ctx
                .cache
                .guild(guild_id)
                .and_then(|g| g.member_count())
                .unwrap_or(0);
            bot::reply(
                ctx,
                interaction,
                format!(
                    "👥 Members: {total}\n🟢 Online: {}",
                    bot::online_count(ctx, guild_id)
                ),
                true,
            )
            .await
        }
        "poll" => {
            let cmd: PollCommand = parse(data)?;
            let Some(channel) = interaction.channel_id else {
                return bot::reply(ctx, interaction, "No channel context.", true).await;
            };
            let options: Vec<String> = cmd
                .options
                .as_deref()
                .map(|o| o.split('|').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect())
                .unwrap_or_default();
            if options.len() < 2 {
                return bot::reply(
                    ctx,
                    interaction,
                    "Provide at least two options separated by |.",
                    true,
                )
                .await;
            }
            if options.len() > 5 {
                return bot::reply(ctx, interaction, "Maximum 5 options.", true).await;
            }
            let mut content = format!("📊 **{}**\n", cmd.question);
            let emojis = ["1️⃣", "2️⃣", "3️⃣", "4️⃣", "5️⃣"];
            for (i, option) in options.iter().enumerate() {
                content.push_str(&format!("\n{} {}", emojis[i], option));
            }
            let sent = ctx
                .http
                .create_message(channel)
                .content(&content)
                .await?
                .model()
                .await?;
            for emoji in emojis.iter().take(options.len()) {
                let _ = ctx
                    .http
                    .create_reaction(
                        channel,
                        sent.id,
                        &RequestReactionType::Unicode { name: emoji },
                    )
                    .await;
            }
            bot::reply(ctx, interaction, "📊 Poll posted.", true).await
        }
        "remindme" => {
            let cmd: Remindme = parse(data)?;
            let Some(seconds) = bot::parse_duration(&cmd.duration) else {
                return bot::reply(ctx, interaction, "Invalid duration.", true).await;
            };
            let Some(channel) = interaction.channel_id else {
                return bot::reply(ctx, interaction, "No channel context.", true).await;
            };
            let (user_id, _) = bot::actor(interaction);
            db::add_reminder(
                &ctx.pool,
                guild,
                channel.get(),
                user_id,
                &cmd.text,
                db::now() + seconds,
            )
            .await?;
            bot::reply(
                ctx,
                interaction,
                format!(
                    "⏰ Reminder set for {} from now.",
                    bot::format_duration(seconds)
                ),
                true,
            )
            .await
        }
        "afk" => {
            let cmd: AfkCommand = parse(data)?;
            let (user_id, _) = bot::actor(interaction);
            let message = cmd.message.unwrap_or_default();
            db::set_afk(&ctx.pool, guild, user_id, &message).await?;
            bot::reply(
                ctx,
                interaction,
                format!("💤 AFK set{}", if message.is_empty() { ".".into() } else { format!(": {message}") }),
                true,
            )
            .await
        }
        "highlights" => {
            let cmd: HighlightsCommand = parse(data)?;
            let (user_id, _) = bot::actor(interaction);
            match cmd {
                HighlightsCommand::Add(cmd) => {
                    let keyword = cmd.keyword;
                    let added = db::add_highlight(&ctx.pool, guild, user_id, &keyword).await?;
                    bot::reply(
                        ctx,
                        interaction,
                        if added {
                            format!("✅ Highlight `{keyword}` added.")
                        } else {
                            "Already added.".into()
                        },
                        true,
                    )
                    .await
                }
                HighlightsCommand::Remove(cmd) => {
                    let keyword = cmd.keyword;
                    let removed = db::remove_highlight(&ctx.pool, guild, user_id, &keyword).await?;
                    bot::reply(
                        ctx,
                        interaction,
                        if removed {
                            format!("🗑️ Highlight `{keyword}` removed.")
                        } else {
                            "Not found.".into()
                        },
                        true,
                    )
                    .await
                }
                HighlightsCommand::List(_) => {
                    let keywords = db::list_highlights(&ctx.pool, guild, user_id).await?;
                    if keywords.is_empty() {
                        return bot::reply(ctx, interaction, "No highlight keywords.", true).await;
                    }
                    bot::reply(
                        ctx,
                        interaction,
                        format!("🔎 Keywords: {}", keywords.join(", ")),
                        true,
                    )
                    .await
                }
            }
        }
        "inviteinfo" => {
            let cmd: Inviteinfo = parse(data)?;
            let code = cmd
                .code
                .trim()
                .rsplit('/')
                .next()
                .unwrap_or(&cmd.code)
                .to_string();
            match ctx.http.invite(&code).with_counts().await {
                Ok(response) => {
                    let invite = response.model().await?;
                    let guild_name = invite
                        .guild
                        .as_ref()
                        .map(|g| g.name.clone())
                        .unwrap_or_else(|| "-".into());
                    let inviter = invite
                        .inviter
                        .as_ref()
                        .map(bot::user_tag)
                        .unwrap_or_else(|| "-".into());
                    bot::reply(
                        ctx,
                        interaction,
                        format!(
                            "🔗 Invite `{}`\nServer: {guild_name}\nMembers: {}\nOnline: {}\nInviter: {inviter}",
                            invite.code,
                            invite.approximate_member_count.unwrap_or(0),
                            invite.approximate_presence_count.unwrap_or(0)
                        ),
                        true,
                    )
                    .await
                }
                Err(_) => bot::reply(ctx, interaction, "Invalid or expired invite.", true).await,
            }
        }
        "roll" => {
            let cmd: RollCommand = parse(data)?;
            let sides = cmd.sides.unwrap_or(100);
            let value = rand::rng().random_range(1..=sides);
            bot::reply(ctx, interaction, format!("🎲 {value} (1-{sides})"), false).await
        }
        _ => bot::reply(ctx, interaction, "Unknown command.", true).await,
    }
}
