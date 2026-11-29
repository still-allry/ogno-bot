pub mod commands;

use crate::automod;
use crate::config::Config;
use crate::db;
use anyhow::Result;
use sqlx::SqlitePool;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use twilight_cache_inmemory::InMemoryCache;
use twilight_gateway::{Event, EventTypeFlags, Intents, Shard, ShardId, StreamExt};
use twilight_http::Client;
use twilight_model::http::interaction::{
    InteractionResponse, InteractionResponseData, InteractionResponseType,
};
use twilight_model::channel::message::MessageFlags;
use twilight_model::channel::ChannelType;
use twilight_model::guild::{Member, PartialMember, Permissions};
use twilight_model::http::permission_overwrite::{PermissionOverwrite, PermissionOverwriteType};
use twilight_model::application::interaction::{Interaction, InteractionData};
use twilight_model::id::Id;
use twilight_model::id::marker::{
    ApplicationMarker, GuildMarker, MessageMarker, UserMarker,
};
use twilight_model::util::Timestamp;
use tracing::{error, info, warn};

#[derive(Clone)]
pub struct Context {
    pub http: Arc<Client>,
    pub cache: Arc<InMemoryCache>,
    pub pool: SqlitePool,
    pub cfg: Arc<Config>,
    pub app_id: Id<ApplicationMarker>,
    pub started: Instant,
    pub automod: Arc<Mutex<automod::Tracker>>,
}

pub fn intents() -> Intents {
    Intents::GUILDS
        | Intents::GUILD_MEMBERS
        | Intents::GUILD_MESSAGES
        | Intents::GUILD_MESSAGE_REACTIONS
        | Intents::GUILD_PRESENCES
        | Intents::MESSAGE_CONTENT
}

pub async fn register_commands(ctx: &Context) -> Result<()> {
    let commands = commands::all_commands();
    let interaction = ctx.http.interaction(ctx.app_id);
    for guild in &ctx.cfg.allowed_guilds {
        interaction
            .set_guild_commands(Id::new(*guild), &commands)
            .await?;
    }
    info!(count = commands.len(), "registered guild slash commands");
    Ok(())
}

pub async fn run(ctx: Context) -> Result<()> {
    let intents = intents();
    let token = ctx.cfg.discord_token.clone();

    tokio::spawn(tasks(ctx.clone()));

    loop {
        let mut shard = Shard::new(ShardId::ONE, token.clone(), intents);
        info!("gateway connected, listening for events");

        while let Some(item) = shard.next_event(EventTypeFlags::all()).await {
            let event = match item {
                Ok(event) => event,
                Err(source) => {
                    warn!(?source, "gateway receive error");
                    continue;
                }
            };

            ctx.cache.update(&event);

            let event_ctx = ctx.clone();
            tokio::spawn(async move {
                if let Err(source) = handle_event(&event_ctx, event).await {
                    warn!(?source, "event handler failed");
                }
            });
        }

        warn!("gateway disconnected, reconnecting in 5s...");
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
    }
}

async fn handle_event(ctx: &Context, event: Event) -> Result<()> {
    match event {
        Event::GuildCreate(guild) => on_guild_create(ctx, &guild).await,
        Event::MemberAdd(add) => on_member_add(ctx, &add).await,
        Event::MemberRemove(remove) => on_member_remove(ctx, &remove).await,
        Event::MessageCreate(message) => on_message(ctx, &message).await,
        Event::MessageDelete(delete) => on_message_delete(ctx, &delete).await,
        Event::ReactionAdd(add) => on_reaction(ctx, &add, true).await,
        Event::ReactionRemove(remove) => on_reaction(ctx, &remove, false).await,
        Event::InteractionCreate(interaction) => {
            if let Err(source) = on_interaction(ctx, &interaction).await {
                warn!(?source, "interaction failed");
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

async fn on_guild_create(
    ctx: &Context,
    guild: &twilight_model::gateway::payload::incoming::GuildCreate,
) -> Result<()> {
    if !ctx.cfg.is_allowed_guild(guild.id().get()) {
        warn!(guild_id = guild.id().get(), "leaving non-whitelisted guild");
        ctx.http.leave_guild(guild.id()).await?;
        return Ok(());
    }

    let twilight_model::gateway::payload::incoming::GuildCreate::Available(guild) = guild else {
        return Ok(());
    };

    db::load_config(&ctx.pool, guild.id.get()).await?;
    let members = guild.member_count.unwrap_or(guild.members.len() as u64);
    let online = guild
        .presences
        .iter()
        .filter(|p| {
            !matches!(
                p.status,
                twilight_model::gateway::presence::Status::Offline
                    | twilight_model::gateway::presence::Status::Invisible
            )
        })
        .count() as u64;
    db::snapshot_members(&ctx.pool, guild.id.get(), members, online).await;
    info!(guild_id = guild.id.get(), name = %guild.name, "joined whitelisted guild");
    Ok(())
}

async fn on_member_add(
    ctx: &Context,
    add: &twilight_model::gateway::payload::incoming::MemberAdd,
) -> Result<()> {
    let guild_id = add.guild_id.get();
    if !ctx.cfg.is_allowed_guild(guild_id) {
        return Ok(());
    }
    db::bump_metric(&ctx.pool, guild_id, "joined", 1).await;
    let cfg = db::load_config(&ctx.pool, guild_id).await?;

    if db::module_enabled(&ctx.pool, guild_id, "welcome").await {
        if let Some(channel) = cfg.welcome_channel_id.as_deref().and_then(parse_id) {
            let text = cfg
                .welcome_message
                .replace("{user}", &format!("<@{}>", add.user.id))
                .replace("{server}", &add.guild_id.to_string());
            let _ = ctx
                .http
                .create_message(Id::new(channel))
                .content(&text)
                .await;
        }
    }

    if db::module_enabled(&ctx.pool, guild_id, "autoroles").await {
        for role in &cfg.autorole_ids {
            if let Some(role) = parse_id(role) {
                let _ = ctx
                    .http
                    .add_guild_member_role(add.guild_id, add.user.id, Id::new(role))
                    .await;
            }
        }
    }

    for role in db::list_persist_roles(&ctx.pool, guild_id).await? {
        let _ = ctx
            .http
            .add_guild_member_role(add.guild_id, add.user.id, Id::new(role))
            .await;
    }

    ctx.log_action(
        guild_id,
        &format!(
            "📥 **Join** · {} (`{}`) · {} members",
            user_tag(&add.user),
            add.user.id,
            add.guild_id
        ),
    )
    .await;
    Ok(())
}

async fn on_member_remove(
    ctx: &Context,
    remove: &twilight_model::gateway::payload::incoming::MemberRemove,
) -> Result<()> {
    let guild_id = remove.guild_id.get();
    if !ctx.cfg.is_allowed_guild(guild_id) {
        return Ok(());
    }
    db::bump_metric(&ctx.pool, guild_id, "left", 1).await;
    ctx.log_action(
        guild_id,
        &format!(
            "📤 **Leave** · {} (`{}`)",
            user_tag(&remove.user),
            remove.user.id
        ),
    )
    .await;
    Ok(())
}

async fn on_message_delete(
    ctx: &Context,
    delete: &twilight_model::gateway::payload::incoming::MessageDelete,
) -> Result<()> {
    let Some(guild_id) = delete.guild_id else {
        return Ok(());
    };
    if !ctx.cfg.is_allowed_guild(guild_id.get()) {
        return Ok(());
    }
    ctx.log_action(
        guild_id.get(),
        &format!(
            "🗑️ **Message deleted** · channel <#{}> · message `{}`",
            delete.channel_id, delete.id
        ),
    )
    .await;
    Ok(())
}

async fn on_message(
    ctx: &Context,
    message: &twilight_model::gateway::payload::incoming::MessageCreate,
) -> Result<()> {
    if message.author.bot {
        return Ok(());
    }
    let Some(guild_id) = message.guild_id else {
        return Ok(());
    };
    if !ctx.cfg.is_allowed_guild(guild_id.get()) {
        return Ok(());
    }

    db::bump_metric(&ctx.pool, guild_id.get(), "messages", 1).await;
    db::mark_chatter(&ctx.pool, guild_id.get(), message.author.id.get()).await;

    let cfg = db::load_config(&ctx.pool, guild_id.get()).await?;

    if db::module_enabled(&ctx.pool, guild_id.get(), "afk").await {
        if let Some(afk_message) = db::take_afk(&ctx.pool, guild_id.get(), message.author.id.get()).await? {
            let suffix = if afk_message.is_empty() {
                String::new()
            } else {
                format!(": {afk_message}")
            };
            let _ = ctx
                .http
                .create_message(message.channel_id)
                .content(&format!("Welcome back <@{}>{suffix}", message.author.id))
                .await;
        }

        for mention in &message.mentions {
            if let Some(afk_message) = db::get_afk(&ctx.pool, guild_id.get(), mention.id.get()).await? {
                let suffix = if afk_message.is_empty() {
                    String::new()
                } else {
                    format!(": {afk_message}")
                };
                let _ = ctx
                    .http
                    .create_message(message.channel_id)
                    .content(&format!("<@{}> is AFK{suffix}", mention.id))
                    .await;
                break;
            }
        }

        for (user_id, keyword) in db::highlight_users(&ctx.pool, guild_id.get()).await? {
            if user_id != message.author.id.get()
                && message.content.to_lowercase().contains(&keyword)
            {
                let _ = ctx
                    .http
                    .create_message(message.channel_id)
                    .content(&format!(
                        "<@{}> highlight `{keyword}` from <@{}>: {}",
                        user_id, message.author.id, message.content
                    ))
                    .await;
            }
        }
    }

    if db::module_enabled(&ctx.pool, guild_id.get(), "custom_commands").await {
        let trigger = message.content.trim().to_lowercase();
        if !trigger.is_empty() {
            if let Some(response) = db::get_custom_command(&ctx.pool, guild_id.get(), &trigger).await? {
                let _ = ctx
                    .http
                    .create_message(message.channel_id)
                    .content(&response)
                    .await;
            }
        }
    }

    if db::module_enabled(&ctx.pool, guild_id.get(), "automod").await {
        run_automod(ctx, guild_id, message).await;
    }

    let _ = cfg;
    Ok(())
}

/// Runs the guild's automod rules against one message and punishes the first
/// rule that matches. One message can only trigger one rule.
async fn run_automod(
    ctx: &Context,
    guild_id: Id<GuildMarker>,
    message: &twilight_model::gateway::payload::incoming::MessageCreate,
) {
    let Ok(settings) = automod::load_settings(&ctx.pool, guild_id.get()).await else {
        return;
    };
    if settings.ignore_bots && message.author.bot {
        return;
    }
    if settings.ignore_staff && message.member.as_ref().is_some_and(has_staff_permissions) {
        return;
    }
    let Ok(rules) = automod::list_enabled_rules(&ctx.pool, guild_id.get()).await else {
        return;
    };
    if rules.is_empty() {
        return;
    }

    let role_ids: Vec<u64> = message
        .member
        .as_ref()
        .map(|member| member.roles.iter().map(|role| role.get()).collect())
        .unwrap_or_default();
    let recent = {
        let mut tracker = match ctx.automod.lock() {
            Ok(tracker) => tracker,
            Err(poisoned) => poisoned.into_inner(),
        };
        tracker.push(guild_id.get(), message.author.id.get(), &message.content)
    };
    let facts = automod::Facts {
        channel_id: message.channel_id.get(),
        content: &message.content,
        role_ids: &role_ids,
    };

    for rule in rules {
        let Some(reason) = automod::evaluate(&rule, &facts, &recent) else {
            continue;
        };
        enforce_automod(ctx, guild_id, message, &rule, &reason, &settings).await;
        break;
    }
}

/// Executes the action of the rule, sends the custom reply and writes the log.
async fn enforce_automod(
    ctx: &Context,
    guild_id: Id<GuildMarker>,
    message: &twilight_model::gateway::payload::incoming::MessageCreate,
    rule: &automod::Rule,
    reason: &str,
    settings: &automod::Settings,
) {
    let action = rule.action.as_str();
    let author = &message.author;
    let tag = user_tag(author);

    // The custom response replaces the default wording, so a rule never posts
    // two messages in the same channel.
    let custom_response = automod::build_custom_response(&rule.custom_response, author.id.get(), reason);

    if settings.delete_message || matches!(action, "delete" | "autoban" | "instant_mute") {
        let _ = ctx
            .http
            .delete_message(message.channel_id, message.id)
            .await;
    }

    match action {
        "automute" | "instant_mute" => {
            let until = Timestamp::from_secs(db::now() + settings.mute_duration).ok();
            let _ = ctx
                .http
                .update_guild_member(guild_id, author.id)
                .communication_disabled_until(until)
                .await;
        }
        "autoban" => {
            let _ = ctx.http.create_ban(guild_id, author.id).await;
        }
        _ => {}
    }

    let case_kind = match action {
        "warn" => "warn",
        "automute" | "instant_mute" => "mute",
        "autoban" => "ban",
        _ => "automod",
    };
    let moderator_id = ctx
        .cache
        .current_user()
        .map(|user| user.id.get())
        .unwrap_or_default();
    let case_reason = format!("{}: {reason}", rule.name);
    let _ = db::add_case(
        &ctx.pool,
        db::NewCase {
            guild_id: guild_id.get(),
            kind: case_kind,
            target_id: author.id.get(),
            target_tag: &tag,
            moderator_id,
            moderator_tag: "Automod",
            reason: &case_reason,
        },
        true,
    )
    .await;

    // Enough warnings in a row and the member gets muted as well.
    if action == "warn" && settings.max_warnings > 0 {
        let warnings =
            db::count_active_cases(&ctx.pool, guild_id.get(), "warn", author.id.get())
                .await
                .unwrap_or(0);
        if warnings >= settings.max_warnings {
            let until = Timestamp::from_secs(db::now() + settings.mute_duration).ok();
            let _ = ctx
                .http
                .update_guild_member(guild_id, author.id)
                .communication_disabled_until(until)
                .await;
        }
    }

    // The reply in the offending channel. A warning always says something, and
    // a custom response replaces that wording instead of adding a second post.
    let notice = match action {
        "warn" => Some(custom_response.clone().unwrap_or_else(|| {
            format!(
                "<@{}> has been warned: {reason}. Read the rules and try again.",
                author.id
            )
        })),
        _ => custom_response.clone(),
    };
    if let Some(text) = notice {
        let _ = ctx
            .http
            .create_message(message.channel_id)
            .content(&text)
            .await;
    }

    db::bump_metric(&ctx.pool, guild_id.get(), "automod", 1).await;
    let log_line = format!(
        "🛡️ **Automod** · {} · {} broke **{}** ({reason})",
        rule.name,
        tag,
        automod::action_label(action)
    );
    let channel = rule
        .log_channel_id
        .as_deref()
        .or(settings.default_log_channel_id.as_deref())
        .and_then(parse_id);
    match channel {
        Some(channel) => {
            let _ = ctx
                .http
                .create_message(Id::new(channel))
                .content(&log_line)
                .await;
        }
        None => ctx.log_action(guild_id.get(), &log_line).await,
    }
}

fn has_staff_permissions(member: &PartialMember) -> bool {
    member
        .permissions
        .unwrap_or(Permissions::empty())
        .intersects(
            Permissions::ADMINISTRATOR
                | Permissions::MANAGE_GUILD
                | Permissions::MANAGE_MESSAGES
                | Permissions::MODERATE_MEMBERS,
        )
}

async fn on_reaction(
    ctx: &Context,
    reaction: &twilight_model::gateway::GatewayReaction,
    add: bool,
) -> Result<()> {
    let Some(guild_id) = reaction.guild_id else {
        return Ok(());
    };
    if !ctx.cfg.is_allowed_guild(guild_id.get()) {
        return Ok(());
    }
    if let Some(current) = ctx.cache.current_user() {
        if current.id == reaction.user_id {
            return Ok(());
        }
    }
    if !db::module_enabled(&ctx.pool, guild_id.get(), "reaction_roles").await {
        return Ok(());
    }
    let emoji = match &reaction.emoji {
        twilight_model::channel::message::EmojiReactionType::Unicode { name } => name.clone(),
        _ => return Ok(()),
    };
    let Some(role) = db::find_reaction_role(
        &ctx.pool,
        guild_id.get(),
        reaction.message_id.get(),
        &emoji,
    )
    .await?
    else {
        return Ok(());
    };
    let role_id = Id::new(role);
    if add {
        let _ = ctx
            .http
            .add_guild_member_role(guild_id, reaction.user_id, role_id)
            .await;
    } else {
        let _ = ctx
            .http
            .remove_guild_member_role(guild_id, reaction.user_id, role_id)
            .await;
    }
    Ok(())
}

async fn on_interaction(ctx: &Context, interaction: &Interaction) -> Result<()> {
    let Some(guild_id) = interaction.guild_id else {
        reply(
            ctx,
            interaction,
            "This bot only works inside whitelisted servers.",
            true,
        )
        .await?;
        return Ok(());
    };
    if !ctx.cfg.is_allowed_guild(guild_id.get()) {
        reply(
            ctx,
            interaction,
            "❌ This server is not whitelisted for Ogno Agent.",
            true,
        )
        .await?;
        return Ok(());
    }

    let Some(InteractionData::ApplicationCommand(data)) = &interaction.data else {
        return Ok(());
    };
    let name = data.name.clone();

    if !db::command_enabled(&ctx.pool, guild_id.get(), &name).await {
        reply(
            ctx,
            interaction,
            "Command ini sedang dinonaktifkan.",
            true,
        )
        .await?;
        return Ok(());
    }

    let cfg = db::load_config(&ctx.pool, guild_id.get()).await?;

    if commands::MOD_COMMANDS.contains(&name.as_str()) {
        if !db::module_enabled(&ctx.pool, guild_id.get(), "moderation").await {
            reply(ctx, interaction, "❌ Moderation module is disabled.", true).await?;
            return Ok(());
        }
        if !is_moderator(interaction, &cfg) {
            reply(
                ctx,
                interaction,
                "❌ You need a manager role or moderator permission to use this.",
                true,
            )
            .await?;
            return Ok(());
        }
    }

    commands::dispatch(ctx, interaction, &name, data, &cfg).await
}

pub fn is_moderator(interaction: &Interaction, cfg: &db::GuildConfig) -> bool {
    let Some(member) = &interaction.member else {
        return false;
    };
    let perms = member.permissions.unwrap_or(Permissions::empty());
    if perms.intersects(
        Permissions::ADMINISTRATOR
            | Permissions::MANAGE_GUILD
            | Permissions::MANAGE_MESSAGES
            | Permissions::MODERATE_MEMBERS
            | Permissions::KICK_MEMBERS
            | Permissions::BAN_MEMBERS,
    ) {
        return true;
    }
    let manager_roles: Vec<u64> = cfg
        .manager_role_ids
        .iter()
        .filter_map(|r| r.parse().ok())
        .collect();
    member.roles.iter().any(|role| manager_roles.contains(&role.get()))
}

pub async fn reply(
    ctx: &Context,
    interaction: &Interaction,
    content: impl Into<String>,
    ephemeral: bool,
) -> Result<()> {
    let data = InteractionResponseData {
        content: Some(content.into()),
        flags: ephemeral.then_some(MessageFlags::EPHEMERAL),
        ..Default::default()
    };
    ctx.http
        .interaction(ctx.app_id)
        .create_response(
            interaction.id,
            &interaction.token,
            &InteractionResponse {
                kind: InteractionResponseType::ChannelMessageWithSource,
                data: Some(data),
            },
        )
        .await?;
    Ok(())
}

#[allow(clippy::too_many_arguments)]
pub async fn open_case(
    ctx: &Context,
    interaction: &Interaction,
    kind: &str,
    target_id: u64,
    target_tag: &str,
    reason: &str,
    active: bool,
) -> Result<i64> {
    let Some(guild_id) = interaction.guild_id else {
        return Ok(0);
    };
    let (moderator_id, moderator_tag) = actor(interaction);
    let case_no = db::add_case(
        &ctx.pool,
        db::NewCase {
            guild_id: guild_id.get(),
            kind,
            target_id,
            target_tag,
            moderator_id,
            moderator_tag: &moderator_tag,
            reason,
        },
        active,
    )
    .await?;
    db::bump_metric(&ctx.pool, guild_id.get(), "mod_actions", 1).await;
    ctx.log_action(
        guild_id.get(),
        &format!(
            "📋 **Case #{case_no}** · {kind} · {target_tag} (`{target_id}`) by {moderator_tag}{}",
            if reason.is_empty() {
                String::new()
            } else {
                format!(" · {reason}")
            }
        ),
    )
    .await;
    Ok(case_no)
}

pub fn actor(interaction: &Interaction) -> (u64, String) {
    match &interaction.member {
        Some(member) => match &member.user {
            Some(user) => (user.id.get(), user_tag(user)),
            None => (0, "unknown".into()),
        },
        None => (0, "unknown".into()),
    }
}

pub fn user_tag(user: &twilight_model::user::User) -> String {
    match &user.global_name {
        Some(name) if !name.is_empty() => format!("{name} ({})", user.name),
        _ => user.name.clone(),
    }
}

impl Context {
    pub async fn log_action(&self, guild_id: u64, text: &str) {
        if !db::module_enabled(&self.pool, guild_id, "action_log").await {
            return;
        }
        let Ok(cfg) = db::load_config(&self.pool, guild_id).await else {
            return;
        };
        let Some(channel) = cfg.log_channel_id.as_deref().and_then(parse_id) else {
            return;
        };
        if let Err(source) = self
            .http
            .create_message(Id::new(channel))
            .content(text)
            .await
        {
            warn!(?source, "failed to send action log");
        }
    }

    pub async fn user_tag(&self, user_id: Id<UserMarker>) -> String {
        if let Some(user) = self.cache.user(user_id) {
            return user_tag(&user);
        }
        match self.http.user(user_id).await {
            Ok(response) => match response.model().await {
                Ok(user) => user_tag(&user),
                Err(_) => user_id.to_string(),
            },
            Err(_) => user_id.to_string(),
        }
    }
}

pub fn parse_id(value: &str) -> Option<u64> {
    value.trim().parse().ok()
}

pub fn parse_duration(input: &str) -> Option<i64> {
    let input = input.trim().to_lowercase();
    if input.is_empty() {
        return None;
    }
    let mut total = 0i64;
    let mut number = String::new();
    let mut saw_unit = false;

    for ch in input.chars() {
        if ch.is_ascii_digit() {
            number.push(ch);
            continue;
        }
        let multiplier = match ch {
            's' => 1,
            'm' => 60,
            'h' => 3600,
            'd' => 86400,
            'w' => 604800,
            _ => return None,
        };
        let value: i64 = number.parse().ok()?;
        total += value * multiplier;
        number.clear();
        saw_unit = true;
    }
    if !number.is_empty() {
        let value: i64 = number.parse().ok()?;
        total += if saw_unit { value } else { value * 60 };
    }
    if total <= 0 {
        return None;
    }
    Some(total.min(28 * 86400))
}

pub fn format_duration(seconds: i64) -> String {
    let mut left = seconds;
    let mut parts = Vec::new();
    for (unit, size) in [("d", 86400), ("h", 3600), ("m", 60), ("s", 1)] {
        if left >= size {
            parts.push(format!("{}{unit}", left / size));
            left %= size;
        }
    }
    if parts.is_empty() {
        "0s".into()
    } else {
        parts.join(" ")
    }
}

pub fn avatar_url(user: &twilight_model::user::User) -> String {
    match &user.avatar {
        Some(hash) => format!(
            "https://cdn.discordapp.com/avatars/{}/{hash}.png?size=256",
            user.id
        ),
        None => format!(
            "https://cdn.discordapp.com/embed/avatars/{}.png",
            (user.id.get() >> 22) % 6
        ),
    }
}

async fn tasks(ctx: Context) {
    let mut tick = tokio::time::interval(Duration::from_secs(15));
    loop {
        tick.tick().await;
        if let Err(source) = run_reminders(&ctx).await {
            error!(?source, "reminder task failed");
        }
        if let Err(source) = run_temproles(&ctx).await {
            error!(?source, "temprole task failed");
        }
        db::cleanup_sessions(&ctx.pool).await;
    }
}

async fn run_reminders(ctx: &Context) -> Result<()> {
    for reminder in db::due_reminders(&ctx.pool).await? {
        let content = format!(
            "⏰ <@{}> reminder: {}",
            reminder.user_id, reminder.content
        );
        let _ = ctx
            .http
            .create_message(Id::new(reminder.channel_id))
            .content(&content)
            .await;
        db::mark_reminder_sent(&ctx.pool, reminder.id).await?;
    }
    Ok(())
}

async fn run_temproles(ctx: &Context) -> Result<()> {
    for temprole in db::due_temproles(&ctx.pool).await? {
        let _ = ctx
            .http
            .remove_guild_member_role(
                Id::new(temprole.guild_id),
                Id::new(temprole.user_id),
                Id::new(temprole.role_id),
            )
            .await;
        db::delete_temprole(&ctx.pool, temprole.id).await?;
    }
    Ok(())
}

/// Permission overwrite that denies SEND_MESSAGES for @everyone in a channel.
pub fn lock_overwrite(guild_id: u64, locked: bool) -> PermissionOverwrite {
    PermissionOverwrite {
        allow: locked.then_some(Permissions::empty()),
        deny: Some(Permissions::SEND_MESSAGES),
        id: Id::new(guild_id),
        kind: PermissionOverwriteType::Role,
    }
}

pub fn channel_is_text(kind: ChannelType) -> bool {
    matches!(kind, ChannelType::GuildText | ChannelType::GuildAnnouncement)
}

pub fn online_count(ctx: &Context, guild_id: Id<GuildMarker>) -> usize {
    presence_count(&ctx.cache, guild_id)
}

pub fn presence_count(cache: &InMemoryCache, guild_id: Id<GuildMarker>) -> usize {
    cache
        .guild_presences(guild_id)
        .map(|ids| {
            ids.iter()
                .filter(|user_id| {
                    cache
                        .presence(guild_id, **user_id)
                        .map(|p| {
                            !matches!(
                                p.status(),
                                twilight_model::gateway::presence::Status::Offline
                                    | twilight_model::gateway::presence::Status::Invisible
                            )
                        })
                        .unwrap_or(false)
                })
                .count()
        })
        .unwrap_or(0)
}

pub async fn send_dm(ctx: &Context, user_id: Id<UserMarker>, content: &str) {
    let Ok(channel) = ctx.http.create_private_channel(user_id).await else {
        return;
    };
    let Ok(channel) = channel.model().await else {
        return;
    };
    let _ = ctx.http.create_message(channel.id).content(content).await;
}

pub fn member_tag(member: &Member) -> String {
    user_tag(&member.user)
}

pub fn message_link(guild_id: u64, channel_id: u64, message_id: u64) -> String {
    format!("https://discord.com/channels/{guild_id}/{channel_id}/{message_id}")
}

pub fn message_id_of(id: Id<MessageMarker>) -> u64 {
    id.get()
}
