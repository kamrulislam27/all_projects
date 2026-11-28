# Agent Router — Project Memory

Everything about this project: goals, decisions, files, setup, chat history, and automated session logs.

---

## Project Overview

A Node.js daily automation agent that logs into https://agentrouter.org via GitHub OAuth on a fixed schedule, using Playwright (Brave) for browser control and node-cron for scheduling.

### Goal
Open Brave every day at a scheduled time, navigate to the login page, click "Continue with GitHub", authenticate, and land on the console — fully automated.

---

## Files

| File | Purpose |
|------|---------|
| `agent.js` | Main script — browser launch, login flow, session validation, scheduling, memory logging |
| `.env` | Credentials + config (never committed to git) |
| `.gitignore` | Excludes `node_modules/`, `.env`, `.brave-profile/`, `agent.log`, screenshots |
| `.brave-profile/` | Brave persistent profile storing GitHub + agentrouter session cookies |
| `memory.md` | This file — full project memory and session logs |
| `agent.log` | Timestamped log of every run attempt |
| `package.json` | Node.js manifest with `start` and `now` scripts |
| `error_*.png` | Auto-captured screenshots on failure |
| `run-agent.bat` | One-click launcher: installs deps if needed, runs login now, then starts the daily scheduler |

---

## Setup Commands (already completed)

```
npm init -y
npm install playwright node-cron dotenv
npx playwright install chromium
```

All run from `F:\All Projects\Daily Task agent`.

---

## Technical Decisions & Rationale

### Why Brave instead of Chrome?
Chrome v152 (the installed version) blocks `--remote-debugging-port` when used with the default user-data directory, a security restriction added in Chrome 136. A remote-debugging CDP connection is impossible with the user's normal Chrome profile, making "attach to open Chrome" infeasible. Brave (also Chromium-based) is launched via `launchPersistentContext` with a **dedicated profile directory** (`.brave-profile`), bypassing this restriction entirely while still keeping cookies persistent across runs. The user's normal Brave and Chrome browsing are untouched.

### GitHub OAuth flow (not direct credentials on agentrouter.org)
The agentrouter.org login page has three options: "Continue with GitHub", "Continue with LinuxDO", and "Sign in with Email or Username". The GitHub path was chosen. Clicking the button opens a new tab at `github.com/login` which is Playwright-detected via the `context.waitForEvent('page')` event registered **before** the click (timing bug discovered and fixed during testing — if registered after, the event is missed).

### Two-factor authentication
GitHub requires 2FA on this account. Rather than requiring a TOTP secret in `.env`, the script supports a **manual-2FA-first-run** approach: when the 2FA page appears, the script pauses (up to `TWO_FA_WAIT` seconds, default 240) and waits for the user to complete the prompt in the visible Brave window. After manual completion, the session persists in `.brave-profile` and future runs skip the login entirely until GitHub expires the session.

### Login validation
Instead of checking for a specific DOM element, the script navigates to `CONSOLE_URL` and checks whether the final URL contains `/login` (not logged in) vs `/console` (logged in). This works because agentrouter.org (a new-api fork) automatically redirects unauthenticated users from `/console` to `/login`.

### Always fresh login: logout then login again
Per user request, the script no longer skips when a session already exists. It **always** performs a fresh login:
- If the site session is active, it first logs out via `GET /api/user/logout` (discovered by listening to the network during a manual "Quit" click — the correct method is **GET**, not POST).
- Then it proceeds to the login page and clicks "Continue with GitHub".

### Auto-authorization subtlety
Once GitHub's profile has already authorized the agentrouter.org OAuth app, clicking "Continue with GitHub" opens a GitHub tab that **auto-completes and closes within ~1 second**. Playwright catches the page event but the page is already closed by the time it's inspected — a "GitHub login tab did not open" false error.
**Fix:** after clicking, the script polls existing pages for a github.com URL AND periodically re-checks `isLoggedIn()`; if the login silently auto-completes, that's treated as success.

---

## How agent.js Works (line-by-line summary)

| Lines | Function |
|-------|----------|
| 1-6 | Imports: `fs`, `path`, `crypto`, `dotenv`, `playwright`, `node-cron` |
| 8-16 | `AUTHORS` — CSS/text selectors for GitHub buttons and fields |
| 18-32 | Config constants loaded from `.env` |
| 34-63 | `log()`, `ensureMemoryFile()`, `recordMemory()`, `recordSessionHeader()` — logging infrastructure |
| 65-80 | `validateConfig()` — exits if required env vars are missing |
| 82-112 | `base32Decode()`, `totp()` — zero-dependency TOTP code generator (for optional auto-2FA) |
| 114-129 | `isLoggedIn()` — navigates to CONSOLE_URL, returns true if URL doesn't contain `/login` |
| 131-139 | `fillGitHubLogin()` — fills `#login_field` and `#password`, clicks submit |
| 141-175 | `handleTwoFactor()` — auto-fills TOTP if `GITHUB_2FA_SECRET` is set, otherwise waits for manual completion |
| 177-183 | `authorizeApp()` — clicks "Authorize" on the GitHub OAuth confirmation page |
| 185-207 | `completeGitHubHandshake()` — orchestrates: login → 2FA → authorize, with correct URL matching to avoid false triggers on `/login/oauth/authorize` |
| 209-268 | `runLogin()` — full lifecycle: launch Brave → session check → navigate → click GitHub button → handle popup → complete handshake → verify → save screenshot on error → cleanup |
| 270-290 | `executeWithRetries()` — retries up to `MAX_RETRIES` times with 60s backoff; records each outcome to `memory.md` |
| 292-307 | `main()` — validates config, runs once (`--now`) or starts cron scheduler |

---

## Key Bug Fixes Found During Testing

### 1. Popup event missed (fixed)
**Problem:** `context.waitForEvent('page')` was called *after* clicking the GitHub button, so the new-tab event fired during the intervening 5s wait and was never caught.
**Fix:** Register the `popupPromise` **before** clicking, then await it:
```js
const popupPromise = context.waitForEvent('page', { timeout: 30000 });
await page.click(AUTHORS.LOGIN_BTN);
let popup = await popupPromise;
```

### 2. Wrong submit selector (fixed)
**Problem:** GitHub's login form has no `id="login"`. Selector `#login input[type="submit"]` times out.
**Fix:** Anchor on the field ID: `form:has(#login_field) input[type="submit"]` — reliably matches regardless of form-level attributes.

### 3. Authorize page triggers false login fill (fixed)
**Problem:** The URL `github.com/login/oauth/authorize?...` contains `/login`, causing the script to try filling credentials on the OAuth authorize page (no login fields present).
**Fix:** Use precise regex `github\.com\/login(\?|$)` to match only the actual login page, not sub-paths.

### 4. Chrome 136 remote debugging block (discovered)
**Problem:** Chrome v152 silently ignores `--remote-debugging-port` when the default user-data directory is used. A security restriction added in Chrome 136 prevents CDP attach to the user's primary profile.
**Impact:** Led to switching from Chrome CDP attach to Brave `launchPersistentContext` with a separate profile directory.

---

## One-Click Launcher: run-agent.bat

Double-click `run-agent.bat` to do everything automatically. It:

1. Verifies Node.js is installed (`where node`) and gives a clear error otherwise.
2. Runs `npm install` if `node_modules/` is missing (first run only).
3. Checks that `.env` exists (fails with guidance if not).
4. Calls `npm run now` — logs in immediately (opens Brave).
5. Calls `npm start` — starts the daily scheduler, keeping this window alive until closed.

**Note:** the window must stay open for the scheduler to keep running. Closing it stops the scheduler.

---

## Automated Session Logs

### Session 2026-09-13T18:30:12.483Z
- **2026-09-13T18:30:12.486Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:30:37.031Z** — FAILED — Two-factor authentication required but GITHUB_2FA_SECRET is not set. | Screenshot: F:\All Projects\Daily Task agent\error_1789324234493.png
- **2026-09-13T18:30:38.366Z** — Final result: all attempts failed.

### Session 2026-09-13T18:33:35.629Z
- **2026-09-13T18:33:35.636Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:34:01.484Z** — Waiting for manual two-factor verification in the browser window.
- **2026-09-13T18:34:39.021Z** — LOGIN SUCCESS — authenticated at https://agentrouter.org/console
- **2026-09-13T18:34:40.059Z** — Run completed successfully.
### Session 2026-09-13T18:43:32.502Z
- **2026-09-13T18:43:32.532Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:43:44.215Z** — Session OK — already logged in, no action needed.
- **2026-09-13T18:43:45.998Z** — Run completed successfully.

### Session 2026-09-13T18:50:46.165Z
- **2026-09-13T18:50:46.185Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:51:24.689Z** — FAILED — browserContext.waitForEvent: Timeout 20000ms exceeded while waiting for event "page" | Screenshot: F:\All Projects\Daily Task agent\error_1789325481873.png
- **2026-09-13T18:51:25.862Z** — Final result: all attempts failed.

### Session 2026-09-13T18:54:05.112Z
- **2026-09-13T18:54:05.116Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:55:17.842Z** — FAILED — page.waitForSelector: Timeout (Continue with GitHub button not found — session was still active so /login redirected to /console). | Screenshot: error_1789325717558.png
- **2026-09-13T18:55:18.670Z** — Final result: all attempts failed.

### Session 2026-09-13T18:56:37.950Z
- **2026-09-13T18:56:37.955Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:57:18.909Z** — FAILED — GitHub login tab did not open. | Screenshot: F:\All Projects\Daily Task agent\error_1789325835761.png
- **2026-09-13T18:57:20.105Z** — Final result: all attempts failed.

### Session 2026-09-13T18:58:39.473Z
- **2026-09-13T18:58:39.476Z** — Attempt started (MAX_RETRIES=1).
- **2026-09-13T18:59:39.947Z** — LOGIN SUCCESS — authenticated at https://agentrouter.org/console
- **2026-09-13T18:59:40.990Z** — Run completed successfully.

### Session 2026-09-13T19:01:25.452Z
- **2026-09-13T19:01:25.462Z** — Attempt started (MAX_RETRIES=1).

### Session 2026-09-14T07:28:12.420Z
- **2026-09-14T07:28:12.440Z** — Attempt started (MAX_RETRIES=3).
- **2026-09-14T07:29:02.968Z** — FAILED — page.waitForTimeout: Target page, context or browser has been closed
- **2026-09-14T07:30:03.784Z** — Attempt started (MAX_RETRIES=3).
