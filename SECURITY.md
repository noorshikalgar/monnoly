# Security policy

Monnoly keeps a person's monthly money plan, so security problems matter.
Thank you for helping.

## Reporting a vulnerability

**Please do not open a public issue for a security problem.** Report it
privately instead:

1. Go to the repository's **Security** tab and choose
   **Report a vulnerability** (GitHub private vulnerability reporting), or open
   <https://github.com/noorshikalgar/monnoly/security/advisories/new>.
2. Describe what you found, how to reproduce it (the request, the version),
   and what an attacker could do with it.

What happens next:

| When | What |
|---|---|
| Within 3 days | You get a reply confirming the report was received. |
| Within 10 days | You hear whether it is confirmed, and how serious it looks. |
| As soon as it is fixed | A release with the fix, and an advisory that credits you (unless you prefer not). |

If a fix takes longer, you will be kept informed. Please give a reasonable time
to fix the problem before you talk about it publicly; 90 days at most.

## What is in scope

- The Monnoly server (`crates/`) and web app (`web/`) in this repository.
- The published Docker image `ghcr.io/noorshikalgar/monnoly`.
- The example deployment files in `deploy/`.

Especially interesting:

- reading or changing anything without signing in;
- signing in without the password, or keeping a session after sign-out or a
  password change;
- getting past the PIN of the privacy lock without the PIN or the password
  (from the API, not by reading the screen of an unlocked phone's developer
  tools);
- reading files on the server, or running code on it;
- anything that leaks data through backups, CSV exports or the offline cache.

## Out of scope

- Problems that need someone to already control the server or its disk.
- The privacy lock hiding amounts only in the app: by design, the API still
  returns them to a signed-in session (see the threat model).
- Running Monnoly over plain HTTP on an untrusted network (use HTTPS or a VPN
  outside your home).
- Missing rate limits on anything except signing in and the PIN; denial of
  service by flooding a home server.
- Reports from automated scanners without a demonstrated problem.

## Supported versions

Fixes go into the latest release. Monnoly is young (0.x): please stay on the
newest image.

## How Monnoly is tested

[docs/THREAT-MODEL.md](docs/THREAT-MODEL.md) explains what Monnoly protects,
from whom, and how. [docs/SECURITY-CHECKS.md](docs/SECURITY-CHECKS.md) explains
every attack `scripts/pentest.sh` tries.
