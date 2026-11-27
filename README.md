# Ogno Agent

A private Discord moderation bot with an embedded React admin panel. Built as a single binary — one file to deploy.

## Features

**Moderation**
- Ban, kick, warn, timeout (mute), unmute, unban, softban
- Purge (bulk delete), lock/unlock channels, server lockdown
- Case logging with searchable history and filters
- Warning system with individual/bulk clearing
- Private moderator notes on members

**Community**
- Self-assignable ranks via `/rank`
- Custom commands (up to 25 per server)
- Reaction roles
- Welcome messages and autoroles
- Polls, reminders, AFK, highlights, invite tracking

**Automation**
- Automod (links, invites, spam, caps, zalgo, mention limits)
- Timed roles with persistence across rejoins
- Background tasks: member snapshots, metric aggregation, cleanup

**Admin Panel** (React + GSAP, dark mode)
- Dashboard with live stats, charts (Chart.js), and recent cases
- Module toggles (instant effect on the bot)
- Command toggles per slash command
- Server config: channels, welcome message, autoroles, lockdown channels
- Cases, warnings, notes browsers with filters
- Custom commands, ranks, reaction roles management
- Google OAuth2 sign-in (restricted to `ADMIN_EMAILS`)
- CSRF-protected forms, cookie sessions
- Smooth animations: count-up numbers, scroll reveal, spring toggles, sliding nav indicator, page transitions — all respecting `prefers-reduced-motion`

**Security & Ops**
- Whitelist-only: bot auto-leaves non-whitelisted guilds
- Every interaction validated against guild whitelist
- Admin panel restricted to allowed emails
- Slash commands only (no prefix)
- All config via `.env`
- Single binary (~18 MB release)

## Tech Stack

| Layer | Technology |
|-------|------------|
| Runtime | Rust 2024 edition, Tokio |
| Discord | Twilight 0.16 (gateway, HTTP, cache, interactions) |
| Web Server | Axum 0.8 |
| Database | SQLite via sqlx (compile-checked queries, migrations) |
| Frontend | React 19 + TypeScript + Vite |
| Styling | Tailwind CSS v4 |
| Animations | GSAP 3 + `@gsap/react` + ScrollTrigger |
| Charts | Chart.js 4 |
| Auth | Google OAuth2 (oauth2 crate v5) |
| Embedding | `rust-embed` (frontend baked into binary) |

## Requirements

- Rust 1.85+ (2024 edition)
- Node.js 20+ and npm
- Discord application with:
  - **Privileged Gateway Intents** enabled: Server Members, Presence, Message Content
  - Bot token
  - Application ID
- Google Cloud project with OAuth 2.0 client (Web application type)
- SQLite (file-based, no server needed)

## Configuration

Create a `.env` file in the project root:

```env
# Discord
DISCORD_TOKEN=your_bot_token
APPLICATION_ID=your_application_id
ALLOWED_GUILD_IDS=123456789012345678,987654321098765432  # comma-separated

# Google OAuth2 (admin panel)
GOOGLE_CLIENT_ID=your_google_client_id
GOOGLE_CLIENT_SECRET=your_google_client_secret
GOOGLE_REDIRECT_URI=http://localhost:8080/auth/google/callback  # or your domain

# Admin whitelist (only these emails can sign in)
ADMIN_EMAILS=admin@example.com,other@example.com

# Session
SESSION_SECRET=generate_with_openssl_rand_hex_32  # openssl rand -hex 32

# Database
DATABASE_URL=sqlite://data.db

# Web server
WEB_PORT=8080
```

**OAuth consent screen:** Add the admin emails as test users (or publish the app).  
**Authorized redirect URI:** Must match `GOOGLE_REDIRECT_URI` exactly.

## Development

```bash
# Terminal 1: Frontend dev server (port 5173, proxies /api and /auth to 8080)
cd web && npm install && npm run dev

# Terminal 2: Rust backend (port 8080)
cargo run
```

The frontend at `http://localhost:5173` talks to the Rust API at `http://localhost:8080`.  
Changes to React code hot-reload; Rust changes require `cargo run` restart.

## Building for Production

```bash
# 1. Build the React app (outputs to web/dist)
cd web && npm install && npm run build

# 2. Build the Rust binary (embeds web/dist via rust-embed)
cd .. && cargo build --release
```

The single binary is at `target/release/ogno-agent` (or `.exe` on Windows).  
Run it directly — it serves the admin panel on `WEB_PORT` and connects to Discord.

```bash
./target/release/ogno-agent
```

## Project Structure

```
ogno-agent/
├── Cargo.toml
├── .env                    # secrets (not committed)
├── migrations/             # sqlx migrations
├── src/
│   ├── main.rs             # entry: spawns bot + web, waits for Ctrl+C
│   ├── config.rs           # .env parsing, Config struct
│   ├── db.rs               # schema init, all queries, metrics
│   ├── bot/
│   │   ├── mod.rs          # gateway loop, reconnect, dispatch
│   │   ├── commands.rs     # all slash command definitions/handlers
│   │   ├── moderation.rs   # ban, kick, warn, mute, purge, etc.
│   │   ├── notes.rs
│   │   ├── ranks.rs
│   │   ├── custom_commands.rs
│   │   ├── reaction_roles.rs
│   │   ├── automod.rs
│   │   ├── welcome.rs
│   │   ├── utility.rs
│   │   └── background.rs   # snapshots, metrics, cleanup tasks
│   └── web/
│       ├── mod.rs          # Axum routes, Google OAuth, session, SPA fallback
│       └── api.rs          # JSON API handlers (all /api/*)
├── web/                    # React frontend (Vite + TS)
│   ├── package.json
│   ├── vite.config.ts
│   ├── tsconfig.json
│   ├── index.html
│   └── src/
│       ├── main.tsx
│       ├── App.tsx         # routes + providers
│       ├── index.css       # Tailwind v4 + design tokens
│       ├── components/
│       │   ├── ui.tsx      # Button, Card, Toggle, Field, Badge, PageHead...
│       │   ├── Shell.tsx   # layout, sidebar, mobile nav, animations
│       │   ├── CountUp.tsx # GSAP number animation
│       │   └── LineChart.tsx # Chart.js + ScrollTrigger
│       ├── lib/
│       │   ├── api.ts      # fetch wrapper + CSRF
│       │   ├── types.ts    # TS interfaces matching Rust API
│       │   ├── gsap.ts     # GSAP + plugins registration
│       │   ├── session.tsx # React context for /api/me
│       │   ├── toast.tsx   # animated notifications
│       │   ├── useApi.ts   # data fetching hook
│       │   └── useReveal.ts # scroll reveal hook
│       └── pages/          # 13 page components
│           ├── Login.tsx
│           ├── Dashboard.tsx
│           ├── Settings.tsx
│           ├── Modules.tsx
│           ├── Commands.tsx
│           ├── Config.tsx
│           ├── Cases.tsx
│           ├── CaseDetail.tsx
│           ├── Warnings.tsx
│           ├── Notes.tsx
│           ├── CustomCommands.tsx
│           ├── Ranks.tsx
│           └── ReactionRoles.tsx
└── target/release/ogno-agent  # single binary (after build)
```

## API Endpoints (JSON)

All require `Cookie: ogno_session=<token>` and mutating endpoints require `X-CSRF-Token` header.

| Method | Path | Description |
|--------|------|-------------|
| GET | `/api/me` | Current admin user + CSRF token |
| POST | `/api/logout` | Destroy session |
| GET | `/api/dashboard?period=today\|7\|30` | Stats, chart points, recent cases |
| GET | `/api/settings` | Bot identity, managers, updates channel |
| PUT | `/api/settings` | Update settings |
| GET | `/api/modules` | List modules with enabled state |
| PUT | `/api/modules/:key` | Toggle module |
| GET | `/api/commands` | Grouped command list with enabled state |
| PUT | `/api/commands/:name` | Toggle command |
| GET | `/api/config` | Channels, welcome, autoroles, lockdown |
| PUT | `/api/config` | Update config |
| GET | `/api/cases` | Filtered case list |
| GET | `/api/cases/:caseNo` | Case detail |
| POST | `/api/cases/:id/delete` | Delete case |
| GET | `/api/warnings` | Active warnings |
| POST | `/api/warnings/:id/clear` | Clear warning |
| GET | `/api/notes` | Notes list |
| POST | `/api/notes/:id/delete` | Delete note |
| GET | `/api/custom-commands` | List custom commands |
| POST | `/api/custom-commands` | Add command |
| PUT | `/api/custom-commands/:id` | Edit response |
| DELETE | `/api/custom-commands/:id` | Delete command |
| GET | `/api/ranks` | List ranks |
| POST | `/api/ranks` | Add rank |
| POST | `/api/ranks/:id/delete` | Delete rank |
| GET | `/api/reaction-roles` | List reaction roles |
| POST | `/api/reaction-roles` | Add reaction role |
| POST | `/api/reaction-roles/:id/delete` | Delete reaction role |

## Slash Commands (42 total)

**Moderation** — ban, kick, warn, mute, unmute, unban, softban, modlogs, warnings, delwarn, clearwarn, purge, lock, unlock, lockdown, case, duration, modstats  
**Notes** — note, notes, delnote, clearnotes  
**Timed Roles** — temprole, rolepersist  
**Ranks** — rank, addrank, delrank, ranks  
**Custom Commands** — customcommand (add/edit/delete/list)  
**Reaction Roles** — reactionrole (add/delete/list)  
**Utility** — ping, uptime, serverinfo, whois, avatar, membercount, poll, remindme, afk, highlights, inviteinfo, roll

## Deployment Notes

- The binary must reach Discord gateway (`wss://gateway.discord.gg`) and Google OAuth endpoints.
- `DATA_DIR` (where `data.db` lives) must be writable.
- Reverse proxy (nginx/Caddy) recommended for TLS and custom domain.
- Set `GOOGLE_REDIRECT_URI` to your public HTTPS URL.
- Enable `SECURE` cookies in production (already default in code).

## License

MIT — see [LICENSE](LICENSE) for details.