use anyhow::{Context, Result, bail};
use std::env;

#[derive(Clone, Debug)]
pub struct Config {
    pub discord_token: String,
    pub allowed_guilds: Vec<u64>,
    pub web_port: u16,
    pub session_secret: String,
    pub admin_emails: Vec<String>,
    pub google_client_id: String,
    pub google_client_secret: String,
    pub google_redirect_uri: String,
    pub database_url: String,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        dotenvy::dotenv().ok();

        let allowed_guilds = required("ALLOWED_GUILD_IDS")?
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(|s| s.parse::<u64>().with_context(|| format!("invalid guild id: {s}")))
            .collect::<Result<Vec<_>>>()?;

        if allowed_guilds.is_empty() {
            bail!("ALLOWED_GUILD_IDS must contain at least one guild id");
        }

        let admin_emails = required("ADMIN_EMAILS")?
            .split(',')
            .map(|s| s.trim().to_lowercase())
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>();

        if admin_emails.is_empty() {
            bail!("ADMIN_EMAILS must contain at least one email");
        }

        Ok(Self {
            discord_token: required("DISCORD_TOKEN")?,
            allowed_guilds,
            web_port: env::var("WEB_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(8080),
            session_secret: required("SESSION_SECRET")?,
            admin_emails,
            google_client_id: required("GOOGLE_CLIENT_ID")?,
            google_client_secret: required("GOOGLE_CLIENT_SECRET")?,
            google_redirect_uri: required("GOOGLE_REDIRECT_URI")?,
            database_url: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://ogno-agent.db".to_owned()),
        })
    }

    pub fn is_allowed_guild(&self, guild_id: u64) -> bool {
        self.allowed_guilds.contains(&guild_id)
    }

    pub fn is_admin_email(&self, email: &str) -> bool {
        self.admin_emails.iter().any(|e| e == &email.to_lowercase())
    }
}

fn required(name: &str) -> Result<String> {
    env::var(name).with_context(|| format!("missing required environment variable {name}"))
}
