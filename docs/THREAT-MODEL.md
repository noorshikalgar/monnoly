# Threat model

What Monnoly protects, from whom, and how. Read this before putting Monnoly
on the internet. Each claim points to the check that tests it
([SECURITY-CHECKS.md](SECURITY-CHECKS.md)).

## What there is to protect

| Asset | Why it matters |
|---|---|
| **The money plan** | Income, card bills, savings, what was paid and missed. Private to one person. |
| **The account** | The password and sign-in sessions. Taking one over means reading and changing everything. |
| **The amounts on screen** | Seen by people nearby when the app is open in public. |
| **Backups and exports** | Copies of the data outside the app: database snapshots and CSV files. |
| **The server** | The computer Monnoly runs on, usually inside someone's home network. |

## Who might attack

| Who | Can do | Monnoly's answer |
|---|---|---|
| **A stranger on the internet** (only if Monnoly is exposed) | Send any request; guess passwords; try known web attacks | Everything needs a session; sign-in locks after 5 wrong passwords; strict input checks; HTTPS recommended |
| **A malicious website** you visit | Make your browser send requests to Monnoly | SameSite cookies, JSON-only API, no CORS, Content-Security-Policy, no framing |
| **Someone looking at your screen** (train, office, family) | Read amounts over your shoulder | The privacy lock hides amounts; a PIN shows them again |
| **Someone who picks up the unlocked phone, or a copied cookie** | Use an existing session | Hidden amounts need the PIN; the PIN cannot be changed without the password; sign-out and password changes end sessions on the server |
| **Someone with the server's disk or a backup file** | Read the database directly | Out of reach for the app: protect the disk and backups (see below) |

## Trust boundaries

```
 phone / browser  ──(HTTPS or VPN, your choice)──▶  Monnoly server  ──▶  monnoly.db (one SQLite file)
   app code, offline cache, privacy state             API + checks          + backups/ folder
```

- **The browser is not trusted.** Every rule is checked by the server; editing
  requests by hand gets the same answers the app gets.
- **The server and its disk are trusted.** Whoever controls the computer
  controls the data. Monnoly does not encrypt the database at rest; use disk
  encryption on the server if that matters to you.
- **There is one account.** Nobody else can sign in, so there is nothing to
  keep apart between users. Forgetting the password is fixed on the server
  (`monnoly reset-password`), which needs control of the server.

## Threats and what stops them

### Getting in

- **Guessing passwords.** Argon2 password hashes; after 5 wrong attempts a
  name is locked for 1 minute, then longer (up to 16 minutes). Different
  spellings of the same name count together. Wrong passwords given to the PIN
  and password-change forms count too. *Checks: brute force, lock holds.*
- **Finding out the username.** A wrong password and an unknown name get
  exactly the same answer, and take the same time (a real hash is checked
  either way). *Check: account fishing.*
- **Stealing a session.** The session cookie is `HttpOnly` (scripts cannot
  read it) and `SameSite=Lax`; it is stored on the server only as a hash.
  Signing out deletes it; changing the password deletes every other session.
  *Checks: signed-out cookie, password change, forged cookie.*
- **Taking over a new server.** Once the account exists, setup is refused.
  *Check: setup takeover.*

### The privacy lock

The privacy lock is **protection against eyes, not against a signed-in
attacker**:

- Hiding is local to the device (it works offline and needs nothing). Showing
  needs the PIN, checked by the server against an Argon2 hash.
- The PIN is 4 to 6 digits. After 5 wrong PINs the unlock is locked for a
  while, separately from sign-in (so PIN guesses cannot lock you out of your
  account). *Checks: PIN brute force, PIN does not lock the account.*
- Setting, changing or removing the PIN needs the account password, so someone
  holding the unlocked phone cannot just replace it. *Checks: PIN needs the
  password.*
- The PIN hash never leaves the server. *Check: settings leak.*
- **What it does not do:** the API still returns amounts to a signed-in
  session, and they sit in the app's offline cache. Someone with the unlocked
  phone and the browser's developer tools can read them. Use your phone's own
  lock for that.

### Tricks with input

- **SQL injection.** Every query uses bound parameters. *Check: SQL in a month.*
- **Stored scripts (XSS).** The API only returns JSON; the app renders text,
  never HTML; group colours must be plain `#rrggbb`; a strict
  Content-Security-Policy forbids inline and outside scripts. *Checks: stored
  HTML, CSS in a colour.*
- **Spreadsheet formulas in CSV exports.** Text that Excel would run (`=`, `+`,
  `-`, `@`) gets a leading apostrophe. *Check: formula defused.*
- **Huge or broken requests.** Bodies over 2 MB are refused before they are
  read; malformed JSON, wrong types, impossible months, control characters and
  out-of-range amounts are refused with a clear error, never a crash.
  *Checks: 3 MB body, malformed JSON, amounts, months.*
- **Reading files on the server.** Backups are served only by exact snapshot
  names; anything else, including `..` tricks and `monnoly.db`, is "not found".
  *Checks: backup path tricks.*

### Attacks through the browser

- **Cross-site request forgery.** Cookies are `SameSite=Lax`, and the API only
  accepts JSON bodies, which an HTML form on another site cannot send.
  *Check: form post refused (415).*
- **Reading answers from another site.** No CORS headers are sent. *Check: CORS.*
- **Framing (clickjacking).** `frame-ancestors 'self'` and `X-Frame-Options`.
  *Check: headers.*

### On shared devices

- The offline cache of API answers is deleted when you sign out, or when a
  session ends.
- CSV downloads and database backups are never put in the offline cache.

## What Monnoly does not protect against

- **Plain HTTP on a network you do not trust.** Without HTTPS, anyone on the
  same Wi-Fi can read traffic, including the password as it is typed. Use
  HTTPS (Caddy) or a VPN (Tailscale) outside your home and set
  `MONNOLY_SECURE_COOKIES=true`.
- **A compromised server or a stolen backup.** The database and backups are
  not encrypted at rest. Protect the disk and keep backups somewhere safe.
- **A compromised phone or browser extension.** Something that controls the
  browser can do whatever the signed-in person can.
- **Denial of service.** A home server can be flooded; Monnoly limits only
  sign-in and PIN attempts.

## Reporting

Found a way around any of this? See [SECURITY.md](../SECURITY.md).
