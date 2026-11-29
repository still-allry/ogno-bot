mod api;

use crate::config::Config;
use crate::db;
use anyhow::Result;
use axum::extract::{Query, Request, State};
use axum::http::header::{CONTENT_TYPE, COOKIE, SET_COOKIE};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Redirect, Response};
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use oauth2::basic::{BasicClient, BasicErrorResponseType, BasicTokenType};
use oauth2::{
    AuthUrl, AuthorizationCode, ClientId, ClientSecret, CsrfToken, EmptyExtraTokenFields,
    EndpointNotSet, EndpointSet, RedirectUrl, RevocationErrorResponseType, Scope,
    StandardErrorResponse, StandardRevocableToken, StandardTokenIntrospectionResponse,
    StandardTokenResponse, TokenResponse, TokenUrl,
};
use rand::RngExt;
use rust_embed::RustEmbed;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::SqlitePool;
use std::sync::Arc;
use twilight_cache_inmemory::InMemoryCache;
use twilight_http::Client;
use twilight_model::id::Id;
use twilight_model::id::marker::ApplicationMarker;

const SESSION_COOKIE: &str = "ogno_session";
const OAUTH_STATE_COOKIE: &str = "ogno_oauth_state";

/// The React build (`web/dist`) is embedded into the binary at compile time.
/// Run `npm run build` inside `web/` before `cargo build --release`.
#[derive(RustEmbed)]
#[folder = "web/dist/"]
struct Assets;

#[derive(Clone)]
pub struct AppState {
    pub cfg: Arc<Config>,
    pub pool: SqlitePool,
    pub http: Arc<Client>,
    pub cache: Arc<InMemoryCache>,
    pub app_id: Id<ApplicationMarker>,
    pub reqwest: reqwest::Client,
}

impl AppState {
    pub fn new(
        cfg: Arc<Config>,
        pool: SqlitePool,
        http: Arc<Client>,
        cache: Arc<InMemoryCache>,
        app_id: Id<ApplicationMarker>,
    ) -> Self {
        Self {
            cfg,
            pool,
            http,
            cache,
            app_id,
            reqwest: reqwest::Client::new(),
        }
    }
}

pub async fn serve(state: AppState) -> Result<()> {
    let protected = Router::new()
        .route("/api/me", get(api::me))
        .route("/api/logout", post(logout))
        .route("/api/dashboard", get(api::dashboard))
        .route("/api/settings", get(api::get_settings).put(api::put_settings))
        .route("/api/modules", get(api::list_modules))
        .route("/api/modules/{key}", axum::routing::put(api::set_module))
        .route("/api/automod/rules", get(api::list_automod_rules).post(api::add_automod_rule))
        .route(
            "/api/automod/rules/{id}",
            axum::routing::put(api::edit_automod_rule).delete(api::delete_automod_rule),
        )
        .route(
            "/api/automod/rules/{id}/enabled",
            axum::routing::put(api::toggle_automod_rule),
        )
        .route(
            "/api/automod/settings",
            get(api::get_automod_settings).put(api::put_automod_settings),
        )
        .route("/api/automod/context", get(api::automod_context))
        .route("/api/commands", get(api::list_commands))
        .route("/api/commands/{name}", axum::routing::put(api::set_command))
        .route("/api/config", get(api::get_config).put(api::put_config))
        .route("/api/cases", get(api::list_cases))
        .route("/api/cases/{case_no}", get(api::get_case))
        .route("/api/cases/{id}/delete", post(api::delete_case))
        .route("/api/warnings", get(api::list_warnings))
        .route("/api/warnings/{id}/clear", post(api::clear_warning))
        .route("/api/notes", get(api::list_notes))
        .route("/api/notes/{id}/delete", post(api::delete_note))
        .route(
            "/api/custom-commands",
            get(api::list_custom_commands).post(api::add_custom_command),
        )
        .route(
            "/api/custom-commands/{id}",
            axum::routing::put(api::edit_custom_command).delete(api::delete_custom_command),
        )
        .route("/api/ranks", get(api::list_ranks).post(api::add_rank))
        .route("/api/ranks/{id}/delete", post(api::delete_rank))
        .route(
            "/api/reaction-roles",
            get(api::list_reaction_roles).post(api::add_reaction_role),
        )
        .route("/api/reaction-roles/{id}/delete", post(api::delete_reaction_role))
        .layer(middleware::from_fn_with_state(state.clone(), require_auth));

    let app = Router::new()
        .route("/auth/google", get(google_login))
        .route("/auth/google/callback", get(google_callback))
        .route("/health", get(|| async { "ok" }))
        .merge(protected)
        .fallback(spa)
        .with_state(state.clone());

    let listener = tokio::net::TcpListener::bind(("0.0.0.0", state.cfg.web_port)).await?;
    tracing::info!(port = state.cfg.web_port, "admin panel listening");
    axum::serve(listener, app).await?;
    Ok(())
}

/// Serves the embedded React app. Unknown paths fall back to `index.html`
/// so client-side routes like `/cases/12` work on reload.
async fn spa(uri: Uri) -> Response {
    let requested = uri.path().trim_start_matches('/');
    let name = if requested.is_empty() { "index.html" } else { requested };
    let file = match Assets::get(name) {
        Some(file) => Some((name, file)),
        None => Assets::get("index.html").map(|file| ("index.html", file)),
    };
    match file {
        Some((name, file)) => {
            let mime = mime_guess::from_path(name).first_or_octet_stream();
            ([(CONTENT_TYPE, mime.to_string())], file.data.into_owned()).into_response()
        }
        None => (StatusCode::NOT_FOUND, "Frontend not built.").into_response(),
    }
}

// ---------------- auth ----------------

#[derive(Clone)]
pub struct AuthUser {
    email: String,
    csrf: String,
}

async fn require_auth(State(state): State<AppState>, mut request: Request, next: Next) -> Response {
    let session = match get_cookie(request.headers(), SESSION_COOKIE) {
        Some(token) => {
            let hash = token_hash(&state.cfg.session_secret, &token);
            db::get_session(&state.pool, &hash).await.ok().flatten()
        }
        None => None,
    };
    match session {
        Some(session) => {
            request.extensions_mut().insert(AuthUser {
                email: session.email,
                csrf: session.csrf,
            });
            next.run(request).await
        }
        None => (
            StatusCode::UNAUTHORIZED,
            Json(json!({ "error": "Sign in required." })),
        )
            .into_response(),
    }
}

async fn google_login(State(state): State<AppState>) -> Response {
    let client = match oauth_client(&state) {
        Ok(client) => client,
        Err(_) => return redirect_error("OAuth configuration is invalid."),
    };
    let (url, csrf) = client
        .authorize_url(CsrfToken::new_random)
        .add_scope(Scope::new("openid".into()))
        .add_scope(Scope::new("email".into()))
        .add_scope(Scope::new("profile".into()))
        .url();
    let mut response = Redirect::to(url.as_str()).into_response();
    let cookie = format!(
        "{OAUTH_STATE_COOKIE}={}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=600",
        csrf.secret()
    );
    if let Ok(value) = HeaderValue::from_str(&cookie) {
        response.headers_mut().append(SET_COOKIE, value);
    }
    response
}

#[derive(Deserialize)]
struct CallbackQuery {
    code: Option<String>,
    state: Option<String>,
    error: Option<String>,
}

async fn google_callback(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(query): Query<CallbackQuery>,
) -> Response {
    if let Some(error) = query.error {
        return redirect_error(&format!("Google login failed: {error}"));
    }
    let (Some(code), Some(oauth_state)) = (query.code, query.state) else {
        return redirect_error("Missing OAuth code or state.");
    };
    let cookie_state = get_cookie(&headers, OAUTH_STATE_COOKIE);
    if cookie_state.as_deref() != Some(oauth_state.as_str()) {
        return redirect_error("OAuth state mismatch. Try again.");
    }

    let client = match oauth_client(&state) {
        Ok(client) => client,
        Err(_) => return redirect_error("OAuth configuration is invalid."),
    };
    let token = match client
        .exchange_code(AuthorizationCode::new(code))
        .request_async(&state.reqwest)
        .await
    {
        Ok(token) => token,
        Err(_) => return redirect_error("Google token exchange failed."),
    };

    let access_token = token.access_token().secret().to_owned();
    let userinfo = match google_userinfo(&state, &access_token).await {
        Ok(user) => user,
        Err(_) => return redirect_error("Could not read your Google profile."),
    };
    let Some(email) = userinfo.email else {
        return redirect_error("Google did not return an email address.");
    };
    if userinfo.email_verified == Some(false) {
        return redirect_error("Your Google email is not verified.");
    }
    if !state.cfg.is_admin_email(&email) {
        return redirect_error("This Google account is not on the admin whitelist.");
    }

    let session_token = random_token();
    let csrf = random_token();
    let expires = db::now() + 86_400;
    let hash = token_hash(&state.cfg.session_secret, &session_token);
    if db::create_session(&state.pool, &hash, &email, &csrf, expires)
        .await
        .is_err()
    {
        return redirect_error("Could not create a session.");
    }

    let mut response = Redirect::to("/").into_response();
    let session_cookie = format!(
        "{SESSION_COOKIE}={session_token}; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=86400"
    );
    let clear_state =
        format!("{OAUTH_STATE_COOKIE}=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0");
    for value in [session_cookie, clear_state] {
        if let Ok(value) = HeaderValue::from_str(&value) {
            response.headers_mut().append(SET_COOKIE, value);
        }
    }
    response
}

async fn logout(
    State(state): State<AppState>,
    Extension(user): Extension<AuthUser>,
    headers: HeaderMap,
) -> Response {
    let csrf = headers
        .get("x-csrf-token")
        .and_then(|value| value.to_str().ok())
        .unwrap_or_default();
    if csrf != user.csrf {
        return (
            StatusCode::FORBIDDEN,
            Json(json!({ "error": "Invalid CSRF token." })),
        )
            .into_response();
    }
    if let Some(token) = get_cookie(&headers, SESSION_COOKIE) {
        let hash = token_hash(&state.cfg.session_secret, &token);
        let _ = db::delete_session(&state.pool, &hash).await;
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    let clear = format!("{SESSION_COOKIE}=; HttpOnly; Secure; SameSite=Lax; Path=/; Max-Age=0");
    if let Ok(value) = HeaderValue::from_str(&clear) {
        response.headers_mut().append(SET_COOKIE, value);
    }
    response
}

#[derive(Deserialize)]
struct GoogleUser {
    email: Option<String>,
    email_verified: Option<bool>,
}

async fn google_userinfo(state: &AppState, access_token: &str) -> Result<GoogleUser> {
    let response = state
        .reqwest
        .get("https://openidconnect.googleapis.com/v1/userinfo")
        .bearer_auth(access_token)
        .send()
        .await?
        .error_for_status()?;
    Ok(response.json::<GoogleUser>().await?)
}

type ConfiguredClient = oauth2::Client<
    StandardErrorResponse<BasicErrorResponseType>,
    StandardTokenResponse<EmptyExtraTokenFields, BasicTokenType>,
    StandardTokenIntrospectionResponse<EmptyExtraTokenFields, BasicTokenType>,
    StandardRevocableToken,
    StandardErrorResponse<RevocationErrorResponseType>,
    EndpointSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointNotSet,
    EndpointSet,
>;

fn oauth_client(state: &AppState) -> Result<ConfiguredClient> {
    let client = BasicClient::new(ClientId::new(state.cfg.google_client_id.clone()))
        .set_client_secret(ClientSecret::new(state.cfg.google_client_secret.clone()))
        .set_auth_uri(AuthUrl::new(
            "https://accounts.google.com/o/oauth2/v2/auth".into(),
        )?)
        .set_token_uri(TokenUrl::new(
            "https://oauth2.googleapis.com/token".into(),
        )?)
        .set_redirect_uri(RedirectUrl::new(
            state.cfg.google_redirect_uri.clone(),
        )?);
    Ok(client)
}

fn token_hash(secret: &str, token: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(secret.as_bytes());
    hasher.update(token.as_bytes());
    hex::encode(hasher.finalize())
}

fn random_token() -> String {
    let bytes: [u8; 32] = rand::rng().random();
    hex::encode(bytes)
}

fn get_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    let header = headers.get(COOKIE)?.to_str().ok()?;
    header.split(';').find_map(|part| {
        let part = part.trim();
        part.strip_prefix(name)
            .and_then(|rest| rest.strip_prefix('='))
            .map(str::to_owned)
    })
}

fn redirect_error(message: &str) -> Response {
    let encoded = url::form_urlencoded::byte_serialize(message.as_bytes()).collect::<String>();
    Redirect::to(&format!("/login?error={encoded}")).into_response()
}
