mod automod;
mod bot;
mod config;
mod db;
mod web;

use anyhow::Result;
use std::sync::Arc;
use tokio::signal;
use tracing::{error, info};
use tracing_subscriber::EnvFilter;
use twilight_cache_inmemory::InMemoryCache;
use twilight_http::Client;

#[tokio::main]
async fn main() -> Result<()> {
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("ogno_agent=info")),
        )
        .init();

    if rustls::crypto::ring::default_provider()
        .install_default()
        .is_err()
    {
        // Another crypto provider was already installed; either one works for twilight.
    }

    let cfg = Arc::new(config::Config::from_env()?);
    let pool = db::init(&cfg.database_url).await?;
    db::cleanup_sessions(&pool).await;

    let http = Arc::new(Client::new(cfg.discord_token.clone()));
    let app_id = http.current_user_application().await?.model().await?.id;
    let cache = Arc::new(InMemoryCache::new());

    let ctx = bot::Context {
        http: http.clone(),
        cache: cache.clone(),
        pool: pool.clone(),
        cfg: cfg.clone(),
        app_id,
        started: std::time::Instant::now(),
        automod: Arc::new(std::sync::Mutex::new(automod::Tracker::default())),
    };

    bot::register_commands(&ctx).await?;

    let web_state = web::AppState::new(cfg.clone(), pool.clone(), http.clone(), cache.clone(), app_id);
    let web_handle = tokio::spawn(async move {
        if let Err(source) = web::serve(web_state).await {
            error!(?source, "web server stopped");
        }
    });

    let bot_handle = tokio::spawn(async move {
        if let Err(source) = bot::run(ctx).await {
            error!(?source, "bot stopped");
        }
    });

    // Wait for Ctrl+C
    signal::ctrl_c().await?;
    info!("shutdown signal received");

    // Abort tasks
    bot_handle.abort();
    web_handle.abort();

    // Give them a moment to clean up
    let _ = tokio::join!(bot_handle, web_handle);
    info!("shutdown complete");
    Ok(())
}
