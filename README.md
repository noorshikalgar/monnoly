<div align="center">

<img src="web/static/icons/icon.svg" width="96" height="96" alt="Monnoly logo">

# Monnoly

**Know your month before it starts.**

Rent, EMIs, card bills, SIPs, insurance and utilities in one monthly list that
fills itself, with what is left of your salary, and a yearly look back. On a
computer you own, in English, हिंदी and मराठी.

[![Tests](https://github.com/noorshikalgar/monnoly/actions/workflows/test.yml/badge.svg)](https://github.com/noorshikalgar/monnoly/actions/workflows/test.yml)
[![License: AGPL-3.0](https://img.shields.io/badge/license-AGPL--3.0-6d28d9)](LICENSE)
![Rust](https://img.shields.io/badge/server-Rust-b7410e)
![SvelteKit](https://img.shields.io/badge/web-SvelteKit-ff3e00)
![Languages](https://img.shields.io/badge/languages-English%20%7C%20Hindi%20%7C%20Marathi-6d28d9)

[Website](https://noorshikalgar.github.io/monnoly/) · [Features](#features) · [Overview](#overview) · [Privacy lock](#privacy-lock) · [Install](#install) · [Security](SECURITY.md)

<br>

<img src="docs/screenshots/month.webp" alt="Monnoly's month view: what is left over, the verdict, and each payment with its status" width="900">

</div>

## Why Monnoly

For most salaried households, much of the salary is spoken for before the
month begins: rent, loan EMIs, card bills, SIPs, insurance premiums, school
fees, household help, society maintenance and utilities. Many people keep these
in a spreadsheet or a notes app, add them up against the salary and decide
whether the month works. A card bill is spent the month before it is due, so
next month needs planning too.

That works, but each month is copied by hand, totals break, the electricity
amount is a guess, and the plan lives on someone else's servers.

Monnoly does one thing: it keeps that list for you. Regular payments come back
by themselves, varying ones are estimated, and the top of the screen always
says what is left over and whether the month is **comfortable**, **tight**
or **short**. It is for one person, runs on a small home server, never
talks to your bank or reads your SMS, and keeps everything in one SQLite file you own.

Monnoly is part of the nnoly family with
[Fennoly](https://github.com/noorshikalgar/fennoly) (family documents) and
[Pennoly](https://github.com/noorshikalgar/pennoly) (family money).

## Features

### The month
- **One list per month**, grouped: Cards & loans, Home & family, Savings &
  insurance, Bills & utilities. Rename them, add your own, pick icons and colours, reorder.
- **Left over, and a verdict:** income minus what goes out. "Tight" when less
  than your cushion (10% of income by default) is left.
- **Four states for every row:**

  | State | Meaning | Counts as going out? |
  |---|---|---|
  | **To pay** | Not done yet. Every new row starts here. | Yes |
  | **Paid** | The money went out. | Yes |
  | **Adjusted** | Skipped on purpose this month, like pausing a SIP. | No |
  | **Not paid** | You owed it and missed it. Carry it to next month in one tap. | Yes |

- **Filters** (All, To pay, Paid, Adjusted, Not paid) with counts; the totals
  follow the filter. Sort by due date or by amount.
- **Due soon and overdue** shown on each row; one-off rows for that car
  service.
- **Income per month** when a month is different (bonus, unpaid leave).

### Other income
- **Rent received, freelance, interest, a bonus:** added on top of your
  income, once or every 1, 2, 3, 6 or 12 months, with start and end months.
- Counted in each month's left over, the Ahead page and the Overview.

### Day-to-day spending
- **Add a spend in seconds** on the Spend page: amount, category, a note.
- **Your own categories** with icons and colours (seven to start with). A
  category you used can be hidden; its history stays.
- **Split by category** and listed by day for any month.
- **Safe to spend per day:** what is left this month after everything
  planned, spread over the days left.
- Spending counts as paid in the month, so the verdict and the Overview
  include it.

### Regulars
- Add a payment once and it appears **every month, or every 2, 3, 6 or 12
  months** (insurance).
- **Amounts that change** (electricity, card bills): the next months are
  estimated from the latest real amount and marked *est.* until you type the
  real one.
- **Start and end months**, for an EMI with a last date.
- Change one month only, or the amount for all coming months.
- **Starter ideas** on an empty month: card bill, rent, EMI, SIP, insurance,
  school fees, household help, maintenance, electricity, gas, mobile and
  internet, subscriptions.

### Ahead
- **Next month** on the month page, and up to **12 months** on the Ahead page:
  what goes out, what is left, and the verdict, before the month starts.

### Overview
- **Your year at a glance:** what went out, income, what was left, payments
  skipped on purpose and payments missed.
- **Every month marked** comfortable, tight or short, and a chart of each
  month by group, with your income as a line.
- **Where it went:** each group and its biggest rows, against the same months
  of last year.
- **Five years** side by side: an average month's income and spending, so a
  part-tracked year still compares fairly.
- **Looking back:** plain sentences about the year (best and hardest month,
  what grew most), and three short notes you write and see again next year.
- Nothing is guessed: months you never planned stay empty, months ahead are
  drawn faint and not counted.

<img src="docs/screenshots/overview.webp" alt="The Overview page" width="900">

### Privacy lock
- One tap on the eye **hides every amount** as `₹ •••••`: totals, rows and
  even the field you type in. A new amount typed while hidden stays hidden.
- Showing amounts again needs a **4 to 6 digit PIN**. Setting, changing or
  removing the PIN needs your account password.
- Optionally **start hidden** every time the app opens (per device).
- Five wrong PINs lock it for a while, like sign-in.
- It guards against people looking at your screen. It is not encryption: see
  the [threat model](docs/THREAT-MODEL.md).

### Everything else
- **Phone first, installs as an app** (PWA): its own icon, full screen, and the
  last months you opened still show without a network.
- **English, हिंदी, मराठी**; Light, Dark and Saffron themes.
- **CSV export** of every row and of day-to-day spending, with spreadsheet
  formulas made harmless.
- **Automatic backups** (a copy of the database every 24 hours, 14 kept),
  downloadable from Settings.

### What Monnoly does not do, on purpose
No bank or UPI connection, no SMS reading, no shared accounts, no push
notifications, no charts for their own sake. For a family's shared day-to-day
money, use [Pennoly](https://github.com/noorshikalgar/pennoly).

## On your phone

<img src="docs/screenshots/phones.webp" alt="Monnoly on three phones in Hindi, English and Marathi" width="720">

- **Android:** open Monnoly in Chrome, tap Install (on the welcome tour or in
  Settings).
- **iPhone:** open it in Safari, tap Share, then Add to Home Screen.
- **Computer:** click the install icon in the address bar.

## Install

You need a computer that stays on (a home server, a NAS that runs Docker, a
mini PC or a Raspberry Pi) with Docker. The image runs on Intel/AMD and ARM.
No database server is needed.

**Portainer:** Stacks → Add stack → Web editor, paste
[deploy/portainer-stack.yml](deploy/portainer-stack.yml), Deploy.

**Command line:**

```bash
curl -LO https://raw.githubusercontent.com/noorshikalgar/monnoly/main/deploy/portainer-stack.yml
docker compose -f portainer-stack.yml up -d
```

Open `http://<your-server>:8789`, create your account, type your usual income
and tap the starter ideas to fill your first month.

| Variable | Default | What it does |
|---|---|---|
| `MONNOLY_PORT` | `8789` | Port on the host (Portainer stack). |
| `MONNOLY_SECURE_COOKIES` | `false` | Set `true` when Monnoly is served over HTTPS. |
| `MONNOLY_BACKUP_HOURS` | `24` | Hours between automatic backups; `0` turns them off. |
| `MONNOLY_BACKUP_KEEP` | `14` | Backups to keep. |
| `MONNOLY_BACKUP_DIR` | `/data/backups` | Put backups on another disk. |
| `TZ` | `Asia/Kolkata` | Time zone for "this month" and "due soon". |

**Away from home:** put Monnoly behind HTTPS (for example Caddy) or a private
network such as Tailscale, and set `MONNOLY_SECURE_COOKIES=true`.

**Updating:** pull the new image and restart (Portainer: "Pull and redeploy").
Database changes apply on start.

**Your data** is one file, `monnoly.db`, in the `monnoly-data` volume, with
backups next to it in `backups/`. To restore, stop Monnoly, put a backup in
place of `monnoly.db`, and start it again.

### Forgot something?

- **The PIN:** open Settings → Privacy lock, enter your account password and
  set a new PIN or remove it.
- **The password:** there is only one account, so there is no admin to reset
  it. Stop Monnoly and run the command below (in Portainer: the container's
  console with the same volume). It prints a new password and signs out every
  session. Start Monnoly, sign in, and change the password in Settings.

  ```bash
  docker compose -f portainer-stack.yml run --rm monnoly monnoly reset-password <username>
  ```

## Built with

Rust (axum, sqlx, SQLite, Argon2) for the server; SvelteKit, Svelte 5 and
Tailwind CSS for the app; Lucide icons. One Docker image, about 30 MB.

## Developing

See [docs/DEVELOPMENT.md](docs/DEVELOPMENT.md). In short:

```bash
cargo run -p monnoly-server
MONNOLY_API=http://127.0.0.1:8789 pnpm --dir web dev
```

Tests: `cargo test --workspace`, `pnpm --dir web check && pnpm --dir web test`,
and the end-to-end scripts `scripts/smoke.sh`, `scripts/pentest.sh` and
`scripts/restore-drill.sh` against a fresh sandbox server.

## Licence

[AGPL-3.0](LICENSE). Amounts and names in the screenshots are made up.
