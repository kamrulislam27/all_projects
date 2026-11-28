const fs = require('fs');
const path = require('path');
const crypto = require('crypto');
require('dotenv').config();
const { chromium } = require('playwright');
const cron = require('node-cron');

const AUTHORS = {
  LOGIN_BTN: 'button:has-text("Continue with GitHub")',
  ID: '#login_field',
  PASSWORD: '#password',
  SUBMIT: 'form:has(#login_field) input[type="submit"]',
  TWO_FA: '#app_totp',
  TWO_FA_SUBMIT: 'form:has(#app_totp) button[type="submit"], form:has(#app_totp) input[type="submit"]',
  AUTHORIZE: 'button:has-text("Authorize")',
};

const AGENT_DIR = __dirname;
const PROFILE_DIR = path.join(AGENT_DIR, '.brave-profile');
const MEMORY_FILE = path.join(AGENT_DIR, 'memory.md');

const LOGIN_URL = process.env.LOGIN_URL || 'https://agentrouter.org/login';
const CONSOLE_URL = process.env.CONSOLE_URL || 'https://agentrouter.org/console';
const BROWSER_PATH = process.env.BROWSER_PATH;
const GITHUB_LOGIN = process.env.GITHUB_LOGIN;
const GITHUB_PASSWORD = process.env.GITHUB_PASSWORD;
const GITHUB_2FA_SECRET = process.env.GITHUB_2FA_SECRET || '';
const LOGIN_CRON = process.env.LOGIN_CRON || '0 9 * * *';
const HEADLESS = String(process.env.HEADLESS).toLowerCase() === 'true';
const MAX_RETRIES = Number(process.env.MAX_RETRIES || 3);
const TWO_FA_WAIT = Number(process.env.TWO_FA_WAIT || 240);
const NAV_TIMEOUT = 45000;

const RUN_ONCE = process.argv.includes('--now');

function log(message) {
  const line = `[${new Date().toISOString()}] ${message}`;
  console.log(line);
  try {
    fs.appendFileSync(path.join(AGENT_DIR, 'agent.log'), line + '\n');
  } catch {}
}

function ensureMemoryFile() {
  if (!fs.existsSync(MEMORY_FILE)) {
    fs.writeFileSync(
      MEMORY_FILE,
      '# Agent Router — Session Memory\n\nAutomated record of every login session run. Do not edit manually.\n\n'
    );
  }
}

function sleep(ms) {
  return new Promise((resolve) => setTimeout(resolve, ms));
}

function cleanError(message) {
  return String(message).replace(/\x1b\[[0-9;]*m/g, '').replace(/\s+/g, ' ').trim().substring(0, 250);
}

function recordMemory(message) {
  try {
    ensureMemoryFile();
    fs.appendFileSync(MEMORY_FILE, `- **${new Date().toISOString()}** — ${message}\n`);
  } catch {}
}

function recordSessionHeader() {
  try {
    ensureMemoryFile();
    fs.appendFileSync(MEMORY_FILE, `\n### Session ${new Date().toISOString()}\n`);
  } catch {}
}

function validateConfig() {
  const missing = [];
  if (!LOGIN_URL) missing.push('LOGIN_URL');
  if (!GITHUB_LOGIN) missing.push('GITHUB_LOGIN');
  if (!GITHUB_PASSWORD) missing.push('GITHUB_PASSWORD');
  if (missing.length) {
    log(`ERROR: Missing env variable(s): ${missing.join(', ')}. Check your .env file.`);
    process.exit(1);
  }
  if (GITHUB_2FA_SECRET) {
    try {
      base32Decode(GITHUB_2FA_SECRET);
    } catch (err) {
      log(`ERROR: Invalid GITHUB_2FA_SECRET: ${err.message}`);
      process.exit(1);
    }
  }
}

function base32Decode(secret) {
  const alphabet = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
  let bits = '';
  const cleaned = secret.toUpperCase().replace(/[^A-Z2-7]/g, '');
  if (!cleaned) throw new Error('secret is empty');
  for (const ch of cleaned) {
    const idx = alphabet.indexOf(ch);
    if (idx < 0) throw new Error('invalid character in base32 secret');
    bits += idx.toString(2).padStart(5, '0');
  }
  const bytes = [];
  for (let i = 0; i + 8 <= bits.length; i += 8) {
    bytes.push(parseInt(bits.slice(i, i + 8), 2));
  }
  return Buffer.from(bytes);
}

function totp(secret) {
  const key = base32Decode(secret);
  const counter = Math.floor(Date.now() / 1000 / 30);
  const buf = Buffer.alloc(8);
  buf.writeBigUInt64BE(BigInt(counter));
  const hmac = crypto.createHmac('sha1', key).update(buf).digest();
  const offset = hmac[hmac.length - 1] & 0x0f;
  const code = (hmac.readUInt32BE(offset) & 0x7fffffff) % 1000000;
  return code.toString().padStart(6, '0');
}

async function isLoggedIn(context) {
  const page = await context.newPage();
  try {
    await page.goto(CONSOLE_URL, { timeout: NAV_TIMEOUT, waitUntil: 'domcontentloaded' });
    await page.waitForTimeout(6000);
    const url = page.url();
    log(`Session check: console URL resolved to "${url}"`);
    return !url.includes('/login') && !url.includes('/register');
  } catch (err) {
    log(`WARN: Session check error: ${err.message}`);
    return false;
  } finally {
    await page.close();
  }
}

async function fillGitHubLogin(popup) {
  await popup.waitForSelector(AUTHORS.ID, { timeout: NAV_TIMEOUT });
  await popup.fill(AUTHORS.ID, GITHUB_LOGIN);
  await popup.fill(AUTHORS.PASSWORD, GITHUB_PASSWORD);
  await Promise.all([
    popup.waitForNavigation({ timeout: NAV_TIMEOUT, waitUntil: 'domcontentloaded' }).catch(() => {}),
    popup.click(AUTHORS.SUBMIT),
  ]);
  log('GitHub credentials submitted.');
}

async function handleTwoFactor(popup) {
  if (GITHUB_2FA_SECRET) {
    await popup.waitForSelector(AUTHORS.TWO_FA, { timeout: 30000 });
    await popup.fill(AUTHORS.TWO_FA, totp(GITHUB_2FA_SECRET));
    await Promise.all([
      popup.waitForNavigation({ timeout: NAV_TIMEOUT, waitUntil: 'domcontentloaded' }).catch(() => {}),
      popup.click(AUTHORS.TWO_FA_SUBMIT),
    ]);
    log('Two-factor code submitted.');
    return;
  }

  log(
    `Two-factor verification is required. Please complete it in the browser window now ` +
      `(e.g. enter your authenticator code). Waiting up to ${TWO_FA_WAIT}s...`
  );
  recordMemory('Waiting for manual two-factor verification in the browser window.');
  const deadline = Date.now() + TWO_FA_WAIT * 1000;
  while (Date.now() < deadline) {
    try {
      const url = popup.url();
      if (!url.includes('/two-factor') && !url.includes('/login')) {
        log(`Two-factor completed manually. Now at: ${url}`);
        return;
      }
    } catch {
      log('Two-factor completed manually (popup closed).');
      return;
    }
    await new Promise((resolve) => setTimeout(resolve, 1500));
  }
  throw new Error('Timed out waiting for manual two-factor verification.');
}

async function authorizeApp(popup) {
  await popup.waitForSelector(AUTHORS.AUTHORIZE, { timeout: 30000 });
  await Promise.all([
    popup.waitForNavigation({ timeout: NAV_TIMEOUT, waitUntil: 'domcontentloaded' }).catch(() => {}),
    popup.click(AUTHORS.AUTHORIZE),
  ]);
  log('GitHub OAuth app authorized.');
}

async function completeGitHubHandshake(popup) {
  let url = popup.url();

  if (/github\.com\/login(\?|$)/.test(url)) {
    await fillGitHubLogin(popup);
    await popup.waitForTimeout(3000);
  }

  url = popup.url();
  if (url.includes('/two-factor')) {
    await handleTwoFactor(popup);
    await popup.waitForTimeout(3000);
  }

  url = popup.url();
  if (url.includes('/login/oauth/authorize')) {
    await authorizeApp(popup);
  }

  log(`Handshake complete. GitHub tab at: ${popup.url()}`);
}

async function logoutFromSite(context) {
  const page = await context.newPage();
  try {
    await page.goto(CONSOLE_URL, { timeout: NAV_TIMEOUT, waitUntil: 'domcontentloaded' });
    await page.waitForTimeout(6000);
    const url = page.url();
    if (url.includes('/login') || url.includes('/register')) {
      log('Session check: already logged out on the site.');
      return false;
    }
    log(`Logged in detected at ${url} — logging out first.`);
    const response = await page.evaluate(() =>
      fetch('/api/user/logout', { method: 'GET', credentials: 'include' }).then((r) => r.text())
    );
    log(`Logout API response: ${response}`);
    await page.waitForTimeout(4000);
    log(`After logout, URL: ${page.url()}`);
    return true;
  } catch (err) {
    log(`WARN: Logout step error: ${err.message}`);
    return false;
  } finally {
    await page.close();
  }
}

async function runLogin() {
  let context = null;
  let page = null;
  try {
    recordMemory(`Attempt started (MAX_RETRIES=${MAX_RETRIES}).`);
    log(`Opening browser (headless=${HEADLESS})...`);
    if (BROWSER_PATH) {
      log(`Using executable: ${BROWSER_PATH}`);
    }
    context = await chromium.launchPersistentContext(PROFILE_DIR, {
      executablePath: BROWSER_PATH || undefined,
      headless: HEADLESS,
      viewport: { width: 1280, height: 800 },
      userAgent:
        'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/120.0.0.0 Safari/537.36',
      args: ['--no-first-run'],
    });
    log('Browser opened. Profile persists at ' + PROFILE_DIR);

    if (await isLoggedIn(context)) {
      log('Session is active — logging out, then performing a fresh login.');
      await logoutFromSite(context);
    } else {
      log('No active session — proceeding straight to login.');
    }

    page = await context.newPage();
    log(`Navigating to login page ${LOGIN_URL}...`);
    await page.goto(LOGIN_URL, { timeout: NAV_TIMEOUT, waitUntil: 'domcontentloaded' });
    await page.waitForTimeout(4000);

    await page.waitForSelector(AUTHORS.LOGIN_BTN, { timeout: NAV_TIMEOUT });
    log('Found "Continue with GitHub" button, clicking...');

    const pending = context.waitForEvent('page', { timeout: 30000 }).catch(() => null);
    await page.click(AUTHORS.LOGIN_BTN);
    log('Waiting for GitHub tab to open...');

    let popup = await pending;
    if (popup) {
      try {
        if (!popup.url().startsWith('https://github.com')) popup = null;
      } catch {
        popup = null;
      }
    }

    let autoLoggedIn = false;
    for (let i = 0; i < 60 && !popup && !autoLoggedIn; i++) {
      popup =
        context
          .pages()
          .find((p) => {
            try {
              return !p.isClosed() && p.url().startsWith('https://github.com');
            } catch {
              return false;
            }
          }) || null;
      if (!popup && i % 6 === 0) {
        autoLoggedIn = await isLoggedIn(context);
      }
      if (!popup && !autoLoggedIn) {
        await new Promise((resolve) => setTimeout(resolve, 500));
      }
    }

    if (autoLoggedIn) {
      log('GitHub OAuth completed automatically (session already authorized).');
    } else if (popup) {
      await completeGitHubHandshake(popup);
    } else {
      throw new Error('GitHub login tab did not open and no session was established.');
    }

    log('Waiting for OAuth callback to finish...');
    await sleep(8000);

    if (!(await isLoggedIn(context))) {
      throw new Error('Login flow completed but session was not established.');
    }

    log(`LOGIN SUCCESS: Authenticated at ${CONSOLE_URL}`);
    recordMemory('LOGIN SUCCESS — authenticated at ' + CONSOLE_URL);
    return true;
  } catch (err) {
    log(`ERROR: ${err.message}`);
    const screenshotRef = await (async () => {
      if (page) {
        try {
          const fileName = path.join(AGENT_DIR, `error_${Date.now()}.png`);
          await page.screenshot({ path: fileName });
          log(`Screenshot saved to ${fileName}`);
          return `Screenshot: ${fileName}`;
        } catch {}
      }
      return '';
    })();
    recordMemory(`FAILED — ${cleanError(err.message)}${screenshotRef ? ' | ' + screenshotRef : ''}`);
    return false;
  } finally {
    if (page) {
      try {
        await page.close();
      } catch {}
    }
    if (context) {
      try {
        await context.close();
        log('Browser closed.');
      } catch {}
    }
  }
}

async function executeWithRetries() {
  recordSessionHeader();
  for (let attempt = 1; attempt <= MAX_RETRIES; attempt++) {
    log(`Attempt ${attempt}/${MAX_RETRIES}`);
    if (await runLogin()) {
      log('Run completed successfully.');
      recordMemory('Run completed successfully.');
      return;
    }
    if (attempt < MAX_RETRIES) {
      log('Waiting 60s before retry...');
      await new Promise((resolve) => setTimeout(resolve, 60 * 1000));
    }
  }
  log('All attempts failed.');
  recordMemory('Final result: all attempts failed.');
}

function main() {
  validateConfig();

  if (RUN_ONCE) {
    log('Running single login check (--now).');
    executeWithRetries();
    return;
  }

  log(`Scheduler started. Next run: "${LOGIN_CRON}". Press Ctrl+C to stop.`);
  cron.schedule(LOGIN_CRON, () => {
    log('Cron trigger fired.');
    executeWithRetries();
  });
}

main();