# What the security checks test

Monnoly is tested three ways, all against a real running server (the sandbox,
never real data):

- **`scripts/smoke.sh`** (53 checks) uses the app the way a person would and
  checks every answer: setup, settings, groups, regulars, months, statuses,
  carrying, income, the outlook, the PIN, exports and backups.
- **`scripts/pentest.sh`** (72 checks) behaves like an attacker and tries to
  get past each protection in the [threat model](THREAT-MODEL.md). A pass
  means the attack was refused the right way; a failure prints `HOLE`.
- **`scripts/restore-drill.sh`** takes a backup through the API, starts a
  second server on that file and checks it holds the same data.

Run them yourself against a fresh sandbox:

```bash
scripts/reset-test.sh
MONNOLY_DATA_DIR=./data-test MONNOLY_BIND=127.0.0.1:8790 cargo run -p monnoly-server &
scripts/smoke.sh && scripts/pentest.sh && MONNOLY_BIN=target/debug/monnoly scripts/restore-drill.sh
```

## The 72 attacks, grouped

| Group | Checks | What is tried | What must happen |
|---|---|---|---|
| **No session** | 24 | Every kind of request (months, rows, regulars, groups, settings, the PIN, exports, backups, the password) without signing in, and with a made-up session cookie | 401, nothing read or changed |
| **Signing in and sessions** | 11 | A wrong password; an unknown name (to learn who has an account); 5 guesses then another; the same name in capitals with spaces; the cookie's flags; running setup again; a copied cookie after a password change and after signing out; changing the username through the profile | Same answer for wrong password and unknown name; locked after 5 (429), whatever the spelling; cookie `HttpOnly` + `SameSite=Lax`; setup refused (409); old sessions dead (401), the current one kept; username unchanged |
| **The PIN lock** | 8 | setting a PIN; 5 wrong PINs then the right one; whether PIN guesses lock the account; letters and Devanagari digits as a PIN; removing the PIN without the password; looking for the PIN hash in settings | Right PIN waits (429); sign-in still works; 400; refused; the hash never leaves the server |
| **Bad input** | 20 | SQL in a month; impossible months; amounts too large, negative, fractional; a due day of 32; an unknown group; control characters; a name too long; CSS in a colour; broken JSON; a form post instead of JSON; unknown ids; a 3 MB body; HTML in a name; `..` in a backup name; the live database as a backup name; a formula in a name, then exporting CSV | 400/404/413/415/422, never 500; stored HTML comes back as JSON data; the formula is defused |
| **Headers and edges** | 9 | Response headers; a request from another website's origin; an unknown API path; a wrong method | `nosniff`, `SAMEORIGIN`, `frame-ancestors 'self'`, `same-origin` referrer, permissions policy; no CORS; a JSON 404; 405 |

## Adding a check

When you fix a security problem, add the attack to `scripts/pentest.sh` first,
watch it print `HOLE`, then fix it and watch it pass.
