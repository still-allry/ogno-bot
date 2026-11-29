//! Automod rules: storage, defaults and the checks that run on every message.
//!
//! The panel writes rules through the API in `web::api`, the bot reads them here
//! and turns a matching message into the action the rule asks for.

use crate::db;
use anyhow::Result;
use sqlx::{Row, SqlitePool};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// Every rule type the panel can create: key, label, what it catches.
pub const RULE_TYPES: [(&str, &str, &str); 7] = [
    (
        "all_caps",
        "All Caps",
        "Flags messages written entirely in capital letters.",
    ),
    (
        "bad_words",
        "Bad Words",
        "Flags messages that contain one of the blocked words.",
    ),
    (
        "chat_clearing",
        "Chat Clearing Newlines",
        "Flags messages that flood the chat with blank lines.",
    ),
    (
        "duplicate_text",
        "Duplicate Text",
        "Flags the same message repeated several times in a row.",
    ),
    (
        "character_count",
        "Character Count",
        "Flags messages longer than the allowed length.",
    ),
    (
        "links",
        "Links",
        "Flags links. Add allowed domains to let them through.",
    ),
    (
        "spam",
        "Spam",
        "Flags bursts of messages sent in a short window.",
    ),
];

/// Every punishment a rule can ask for: key, label, what the bot does.
pub const ACTIONS: [(&str, &str, &str); 5] = [
    (
        "warn",
        "Warn",
        "Records a warning and tells the member in chat.",
    ),
    (
        "delete",
        "Delete",
        "Deletes the message and leaves the member alone.",
    ),
    (
        "automute",
        "Automute",
        "Mutes the member for the default duration.",
    ),
    (
        "autoban",
        "Autoban",
        "Bans the member from the server.",
    ),
    (
        "instant_mute",
        "Instant Mute",
        "Deletes the message and mutes the member at once.",
    ),
];

pub fn action_label(value: &str) -> &str {
    ACTIONS
        .iter()
        .find(|(key, _, _)| *key == value)
        .map(|(_, label, _)| *label)
        .unwrap_or("Delete")
}

/// A rule as the bot needs it.
#[derive(Clone, Debug)]
pub struct Rule {
    pub id: i64,
    pub name: String,
    pub rule_type: String,
    pub description: String,
    pub enabled: bool,
    pub action: String,
    pub affected_roles: Vec<String>,
    pub ignored_roles: Vec<String>,
    pub affected_channels: Vec<String>,
    pub ignored_channels: Vec<String>,
    pub log_channel_id: Option<String>,
    pub custom_response: String,
    pub keywords: Vec<String>,
    pub threshold: i64,
}

/// The fields the panel sends when it creates or edits a rule.
#[derive(Clone, Debug)]
pub struct NewRule {
    pub name: String,
    pub rule_type: String,
    pub description: String,
    pub action: String,
    pub affected_roles: Vec<String>,
    pub ignored_roles: Vec<String>,
    pub affected_channels: Vec<String>,
    pub ignored_channels: Vec<String>,
    pub log_channel_id: Option<String>,
    pub custom_response: String,
    pub keywords: Vec<String>,
    pub threshold: i64,
}

/// Module wide defaults from "Manage Default Settings".
#[derive(Clone, Debug)]
pub struct Settings {
    pub default_action: String,
    pub default_log_channel_id: Option<String>,
    pub mute_duration: i64,
    pub delete_message: bool,
    pub ignore_bots: bool,
    pub ignore_staff: bool,
    pub max_warnings: i64,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            default_action: "delete".to_owned(),
            default_log_channel_id: None,
            mute_duration: 600,
            delete_message: true,
            ignore_bots: true,
            ignore_staff: true,
            max_warnings: 3,
        }
    }
}

// ---------------- storage ----------------

fn parse_list(raw: String) -> Vec<String> {
    serde_json::from_str(&raw).unwrap_or_default()
}

fn rule_from_row(row: &sqlx::sqlite::SqliteRow) -> Rule {
    Rule {
        id: row.get("id"),
        name: row.get("name"),
        rule_type: row.get("rule_type"),
        description: row.get("description"),
        enabled: row.get::<i64, _>("enabled") != 0,
        action: row.get("action"),
        affected_roles: parse_list(row.get("affected_roles")),
        ignored_roles: parse_list(row.get("ignored_roles")),
        affected_channels: parse_list(row.get("affected_channels")),
        ignored_channels: parse_list(row.get("ignored_channels")),
        log_channel_id: row.get("log_channel_id"),
        custom_response: row.get("custom_response"),
        keywords: parse_list(row.get("keywords")),
        threshold: row.get("threshold"),
    }
}

pub async fn list_rules(pool: &SqlitePool, guild_id: u64) -> Result<Vec<Rule>> {
    let rows = sqlx::query("SELECT * FROM automod_rules WHERE guild_id = ? ORDER BY id")
        .bind(guild_id.to_string())
        .fetch_all(pool)
        .await?;
    Ok(rows.iter().map(rule_from_row).collect())
}

pub async fn list_enabled_rules(pool: &SqlitePool, guild_id: u64) -> Result<Vec<Rule>> {
    let rows = sqlx::query("SELECT * FROM automod_rules WHERE guild_id = ? AND enabled = 1 ORDER BY id")
        .bind(guild_id.to_string())
        .fetch_all(pool)
        .await?;
    Ok(rows.iter().map(rule_from_row).collect())
}

pub async fn insert_rule(pool: &SqlitePool, guild_id: u64, rule: &NewRule) -> Result<i64> {
    let id = sqlx::query(
        "INSERT INTO automod_rules (guild_id, name, rule_type, description, enabled, action,
         affected_roles, ignored_roles, affected_channels, ignored_channels, log_channel_id,
         custom_response, keywords, threshold, created_at)
         VALUES (?, ?, ?, ?, 1, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(guild_id.to_string())
    .bind(&rule.name)
    .bind(&rule.rule_type)
    .bind(&rule.description)
    .bind(&rule.action)
    .bind(serde_json::to_string(&rule.affected_roles)?)
    .bind(serde_json::to_string(&rule.ignored_roles)?)
    .bind(serde_json::to_string(&rule.affected_channels)?)
    .bind(serde_json::to_string(&rule.ignored_channels)?)
    .bind(&rule.log_channel_id)
    .bind(&rule.custom_response)
    .bind(serde_json::to_string(&rule.keywords)?)
    .bind(rule.threshold)
    .bind(db::now())
    .execute(pool)
    .await?
    .last_insert_rowid();
    Ok(id)
}

pub async fn update_rule(
    pool: &SqlitePool,
    guild_id: u64,
    id: i64,
    rule: &NewRule,
) -> Result<bool> {
    let result = sqlx::query(
        "UPDATE automod_rules SET name = ?, rule_type = ?, description = ?, action = ?,
         affected_roles = ?, ignored_roles = ?, affected_channels = ?, ignored_channels = ?,
         log_channel_id = ?, custom_response = ?, keywords = ?, threshold = ?
         WHERE guild_id = ? AND id = ?",
    )
    .bind(&rule.name)
    .bind(&rule.rule_type)
    .bind(&rule.description)
    .bind(&rule.action)
    .bind(serde_json::to_string(&rule.affected_roles)?)
    .bind(serde_json::to_string(&rule.ignored_roles)?)
    .bind(serde_json::to_string(&rule.affected_channels)?)
    .bind(serde_json::to_string(&rule.ignored_channels)?)
    .bind(&rule.log_channel_id)
    .bind(&rule.custom_response)
    .bind(serde_json::to_string(&rule.keywords)?)
    .bind(rule.threshold)
    .bind(guild_id.to_string())
    .bind(id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn set_rule_enabled(
    pool: &SqlitePool,
    guild_id: u64,
    id: i64,
    enabled: bool,
) -> Result<bool> {
    let result = sqlx::query("UPDATE automod_rules SET enabled = ? WHERE guild_id = ? AND id = ?")
        .bind(i64::from(enabled))
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn delete_rule(pool: &SqlitePool, guild_id: u64, id: i64) -> Result<bool> {
    let result = sqlx::query("DELETE FROM automod_rules WHERE guild_id = ? AND id = ?")
        .bind(guild_id.to_string())
        .bind(id)
        .execute(pool)
        .await?;
    Ok(result.rows_affected() > 0)
}

pub async fn load_settings(pool: &SqlitePool, guild_id: u64) -> Result<Settings> {
    let gid = guild_id.to_string();
    sqlx::query("INSERT OR IGNORE INTO automod_settings (guild_id) VALUES (?)")
        .bind(&gid)
        .execute(pool)
        .await?;
    let row = sqlx::query("SELECT * FROM automod_settings WHERE guild_id = ?")
        .bind(&gid)
        .fetch_one(pool)
        .await?;
    Ok(Settings {
        default_action: row.get("default_action"),
        default_log_channel_id: row.get("default_log_channel"),
        mute_duration: row.get("mute_duration"),
        delete_message: row.get::<i64, _>("delete_message") != 0,
        ignore_bots: row.get::<i64, _>("ignore_bots") != 0,
        ignore_staff: row.get::<i64, _>("ignore_staff") != 0,
        max_warnings: row.get("max_warnings"),
    })
}

pub async fn save_settings(pool: &SqlitePool, guild_id: u64, settings: &Settings) -> Result<()> {
    let gid = guild_id.to_string();
    sqlx::query(
        "INSERT INTO automod_settings (guild_id, default_action, default_log_channel,
         mute_duration, delete_message, ignore_bots, ignore_staff, max_warnings)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)
         ON CONFLICT (guild_id) DO UPDATE SET default_action = excluded.default_action,
         default_log_channel = excluded.default_log_channel,
         mute_duration = excluded.mute_duration,
         delete_message = excluded.delete_message,
         ignore_bots = excluded.ignore_bots,
         ignore_staff = excluded.ignore_staff,
         max_warnings = excluded.max_warnings",
    )
    .bind(&gid)
    .bind(&settings.default_action)
    .bind(&settings.default_log_channel_id)
    .bind(settings.mute_duration)
    .bind(i64::from(settings.delete_message))
    .bind(i64::from(settings.ignore_bots))
    .bind(i64::from(settings.ignore_staff))
    .bind(settings.max_warnings)
    .execute(pool)
    .await?;
    Ok(())
}

// ---------------- checks ----------------

/// How many messages count as spam, and how many repeats count as a duplicate.
pub const SPAM_WINDOW: Duration = Duration::from_secs(5);
pub const DUPLICATE_WINDOW: Duration = Duration::from_secs(30);

/// What the bot knows about the message it is checking.
pub struct Facts<'a> {
    pub channel_id: u64,
    pub content: &'a str,
    pub role_ids: &'a [u64],
}

/// Remembers recent messages per member so spam and duplicates can be spotted.
#[derive(Default)]
pub struct Tracker {
    entries: HashMap<(u64, u64), Vec<(String, Instant)>>,
}

impl Tracker {
    /// Stores the message and returns the recent window of that member.
    pub fn push(&mut self, guild_id: u64, user_id: u64, content: &str) -> Vec<(String, Instant)> {
        let now = Instant::now();
        let list = self.entries.entry((guild_id, user_id)).or_default();
        list.push((content.to_lowercase(), now));
        let cutoff = now - Duration::from_secs(60);
        list.retain(|(_, at)| *at > cutoff);
        if list.len() > 50 {
            let overflow = list.len() - 50;
            list.drain(0..overflow);
        }
        list.clone()
    }
}

/// Checks the role and channel filters of the rule.
pub fn applies(rule: &Rule, facts: &Facts) -> bool {
    let channel = facts.channel_id.to_string();
    if rule.ignored_channels.iter().any(|c| c == &channel) {
        return false;
    }
    if !rule.affected_channels.is_empty()
        && !rule.affected_channels.iter().any(|c| c == &channel)
    {
        return false;
    }
    let roles: Vec<String> = facts.role_ids.iter().map(|r| r.to_string()).collect();
    if roles.iter().any(|r| rule.ignored_roles.contains(r)) {
        return false;
    }
    if !rule.affected_roles.is_empty()
        && !roles.iter().any(|r| rule.affected_roles.contains(r))
    {
        return false;
    }
    true
}

/// Runs the check of one rule. Returns the reason the message broke it.
pub fn evaluate(rule: &Rule, facts: &Facts, recent: &[(String, Instant)]) -> Option<String> {
    if !applies(rule, facts) {
        return None;
    }
    let raw = facts.content;
    let lower = raw.to_lowercase();
    let threshold = rule.threshold;

    match rule.rule_type.as_str() {
        "all_caps" => {
            let letters: Vec<char> = raw.chars().filter(|c| c.is_alphabetic()).collect();
            let min = if threshold > 0 { threshold as usize } else { 12 };
            if letters.len() >= min && letters.iter().all(|c| c.is_uppercase()) {
                Some(format!("{} capital letters", letters.len()))
            } else {
                None
            }
        }
        "bad_words" => {
            let word = rule
                .keywords
                .iter()
                .map(|k| k.to_lowercase())
                .find(|k| !k.is_empty() && lower.contains(k.as_str()))?;
            Some(format!("blocked word `{word}`"))
        }
        "chat_clearing" => {
            let min = if threshold > 0 { threshold } else { 5 };
            let count = raw.matches('\n').count() as i64;
            if count >= min {
                Some(format!("{count} blank lines"))
            } else {
                None
            }
        }
        "duplicate_text" => {
            let min = if threshold > 0 { threshold } else { 3 };
            let now = Instant::now();
            let count = recent
                .iter()
                .filter(|(text, at)| *at > now - DUPLICATE_WINDOW && text == &lower)
                .count() as i64;
            if count >= min {
                Some(format!("the same message {count} times"))
            } else {
                None
            }
        }
        "character_count" => {
            let max = if threshold > 0 { threshold } else { 500 };
            let count = raw.chars().count() as i64;
            if count > max {
                Some(format!("{count} characters"))
            } else {
                None
            }
        }
        "links" => {
            let hosts = extract_links(&lower);
            if hosts.is_empty() {
                return None;
            }
            if !rule.keywords.is_empty() {
                let allowed = rule.keywords.iter().map(|k| k.to_lowercase()).collect::<Vec<_>>();
                let allowed_hit = hosts.iter().all(|host| {
                    allowed
                        .iter()
                        .any(|domain| host == domain || host.ends_with(&format!(".{domain}")))
                });
                if allowed_hit {
                    return None;
                }
            }
            Some(format!("link `{}`", hosts[0]))
        }
        "spam" => {
            let min = if threshold > 0 { threshold } else { 5 };
            let now = Instant::now();
            let count = recent
                .iter()
                .filter(|(text, at)| {
                    *at > now - SPAM_WINDOW
                        && (rule.keywords.is_empty()
                            || rule
                                .keywords
                                .iter()
                                .any(|k| text.contains(&k.to_lowercase())))
                })
                .count() as i64;
            if count >= min {
                Some(format!("{count} messages in {} seconds", SPAM_WINDOW.as_secs()))
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Pulls the hosts out of a message. Accepts schemes, bare domains and Discord invites.
fn extract_links(content: &str) -> Vec<String> {
    let mut hosts: Vec<String> = Vec::new();
    for token in content.split_whitespace() {
        let token = token.trim_start_matches(|c: char| !c.is_alphanumeric());
        let token = token.trim_end_matches(|c: char| !c.is_alphanumeric() && c != '/');
        if token.is_empty() {
            continue;
        }
        let host_part = if let Some(rest) = token.strip_prefix("https://") {
            rest
        } else if let Some(rest) = token.strip_prefix("http://") {
            rest
        } else if let Some(rest) = token.strip_prefix("www.") {
            rest
        } else if token.starts_with("discord.gg/") {
            token
        } else if token.starts_with("discord.com/") {
            token
        } else if looks_like_domain(token) {
            token
        } else {
            continue;
        };
        let host = host_part.split(['/', '?', '#']).next().unwrap_or_default();
        let host = host.strip_prefix("www.").unwrap_or(host);
        if host.is_empty() || !host.contains('.') {
            continue;
        }
        if !hosts.iter().any(|h| h == host) {
            hosts.push(host.to_owned());
        }
    }
    hosts
}

/// Cheap domain check: a label, a dot and a readable ending.
fn looks_like_domain(token: &str) -> bool {
    let Some((label, rest)) = token.split_once('.') else {
        return false;
    };
    if label.len() < 2 || !label.chars().all(|c| c.is_alphanumeric()) {
        return false;
    }
    let ending = rest.rsplit('.').next().unwrap_or_default();
    ending.len() >= 2 && ending.chars().all(|c| c.is_ascii_alphabetic())
}

/// Fills `{user}` and `{reason}` in the rule's custom response. Returns `None`
/// when the rule has no response, so the caller can fall back to its own text.
pub fn build_custom_response(template: &str, user_id: u64, reason: &str) -> Option<String> {
    let template = template.trim();
    if template.is_empty() {
        return None;
    }
    let text = template
        .replace("{user}", &format!("<@{user_id}>"))
        .replace("{reason}", reason);
    Some(text.chars().take(1900).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rule(rule_type: &str, keywords: Vec<String>, threshold: i64) -> Rule {
        Rule {
            id: 1,
            name: "test".into(),
            rule_type: rule_type.into(),
            description: String::new(),
            enabled: true,
            action: "delete".into(),
            affected_roles: vec![],
            ignored_roles: vec![],
            affected_channels: vec![],
            ignored_channels: vec![],
            log_channel_id: None,
            custom_response: String::new(),
            keywords,
            threshold,
        }
    }

    fn facts(content: &str) -> Facts<'_> {
        Facts {
            channel_id: 3,
            content,
            role_ids: &[],
        }
    }

    #[test]
    fn all_caps_needs_letters() {
        let rule = rule("all_caps", vec![], 12);
        assert!(evaluate(&rule, &facts("HELLO WORLD NOW"), &[]).is_some());
        assert!(evaluate(&rule, &facts("hello world"), &[]).is_none());
        assert!(evaluate(&rule, &facts("OK"), &[]).is_none());
    }

    #[test]
    fn bad_words_match_case_insensitively() {
        let rule = rule("bad_words", vec!["BadWord".into()], 0);
        assert!(evaluate(&rule, &facts("say badword now"), &[]).is_some());
        assert!(evaluate(&rule, &facts("say hello now"), &[]).is_none());
    }

    #[test]
    fn links_respect_the_allow_list() {
        let blocked = rule("links", vec![], 0);
        assert!(evaluate(&blocked, &facts("visit https://example.com/x"), &[]).is_some());
        let allowed = rule("links", vec!["example.com".into()], 0);
        assert!(evaluate(&allowed, &facts("visit https://example.com/x"), &[]).is_none());
        assert!(evaluate(&allowed, &facts("visit https://other.net/x"), &[]).is_some());
    }

    #[test]
    fn channels_and_roles_filter() {
        let mut rule = rule("all_caps", vec![], 4);
        rule.affected_channels = vec!["99".into()];
        assert!(evaluate(&rule, &facts("HELLO THERE"), &[]).is_none());
        rule.affected_channels = vec!["3".into()];
        assert!(evaluate(&rule, &facts("HELLO THERE"), &[]).is_some());
    }

    #[test]
    fn character_count_uses_the_threshold() {
        let rule = rule("character_count", vec![], 5);
        assert!(evaluate(&rule, &facts("123456"), &[]).is_some());
        assert!(evaluate(&rule, &facts("12345"), &[]).is_none());
    }

    #[test]
    fn custom_response_fills_placeholders() {
        let text = build_custom_response(" {user}, {reason}. ", 42, "too loud").unwrap();
        assert_eq!(text, "<@42>, too loud.");
        assert!(build_custom_response("   ", 42, "x").is_none());
    }

    /// The migration and the storage calls have to agree, so run both on a
    /// throwaway database.
    #[tokio::test]
    async fn rules_round_trip_through_sqlite() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(sqlx::sqlite::SqliteConnectOptions::new().in_memory(true))
            .await
            .unwrap();
        sqlx::raw_sql(include_str!("../migrations/0002_automod.sql"))
            .execute(&pool)
            .await
            .unwrap();

        let mut new_rule = NewRule {
            name: "No caps".into(),
            rule_type: "all_caps".into(),
            description: String::new(),
            action: "delete".into(),
            affected_roles: vec![],
            ignored_roles: vec!["7".into()],
            affected_channels: vec![],
            ignored_channels: vec![],
            log_channel_id: Some("42".into()),
            custom_response: "{user}, calm down.".into(),
            keywords: vec![],
            threshold: 12,
        };
        let id = insert_rule(&pool, 1, &new_rule).await.unwrap();

        let rules = list_rules(&pool, 1).await.unwrap();
        assert_eq!(rules.len(), 1);
        assert_eq!(rules[0].ignored_roles, vec!["7".to_string()]);
        assert_eq!(rules[0].threshold, 12);
        assert!(list_enabled_rules(&pool, 1).await.unwrap().len() == 1);

        assert!(set_rule_enabled(&pool, 1, id, false).await.unwrap());
        assert!(list_enabled_rules(&pool, 1).await.unwrap().is_empty());

        new_rule.name = "No shouting".into();
        assert!(update_rule(&pool, 1, id, &new_rule).await.unwrap());
        assert_eq!(list_rules(&pool, 1).await.unwrap()[0].name, "No shouting");

        // A rule of another guild stays untouched.
        assert!(!update_rule(&pool, 2, id, &new_rule).await.unwrap());
        assert!(!delete_rule(&pool, 2, id).await.unwrap());

        assert!(delete_rule(&pool, 1, id).await.unwrap());
        assert!(list_rules(&pool, 1).await.unwrap().is_empty());

        let settings = load_settings(&pool, 1).await.unwrap();
        assert_eq!(settings.default_action, "delete");
        assert_eq!(settings.mute_duration, 600);
    }
}
