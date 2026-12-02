#!/usr/bin/env bash
# A real restore, without touching the running Monnoly:
#   1. takes a backup through the API and downloads it,
#   2. starts a second Monnoly on that file, on another port,
#   3. signs in to both and checks they hold the same months and regulars.
#
#   scripts/restore-drill.sh [base-url] [user] [password]
# Needs a built server: MONNOLY_BIN (default target/release/monnoly, then
# target-prod/debug/monnoly). Run it against the sandbox, or your own
# server when you want proof that its backups restore.
set -euo pipefail

BASE="${1:-http://127.0.0.1:8790}"
USER_NAME="${2:-asha}"
PASS="${3:-longenough1}"
PORT="${DRILL_PORT:-8799}"
WORK="$(mktemp -d)"
LIVE="$WORK/live.jar"; COPY="$WORK/copy.jar"
export PYTHONUTF8=1
cd "$(dirname "$0")/.."

BIN="${MONNOLY_BIN:-}"
for b in target/release/monnoly target/release/monnoly.exe target-prod/debug/monnoly target-prod/debug/monnoly.exe; do
  [ -z "$BIN" ] && [ -x "$b" ] && BIN="$b"
done
[ -n "$BIN" ] || { echo "Build the server first (cargo build --release -p monnoly-server) or set MONNOLY_BIN."; exit 2; }

say() { printf '\n== %s\n' "$1"; }
login() { curl -sf -c "$1" -H 'content-type: application/json' -d "{\"username\":\"$USER_NAME\",\"password\":\"$PASS\"}" "$2/api/auth/login" > /dev/null; }
fingerprint() { # what the account holds, as one line per kind of thing
  local jar=$1 base=$2
  {
    curl -sf -b "$jar" "$base/api/settings" | python3 -c "import sys,json; d=json.load(sys.stdin); print('income Rs {:,.0f}, cushion {}%'.format(d['income']/100, d['cushion_pct']))"
    curl -sf -b "$jar" "$base/api/groups" | python3 -c "import sys,json; print('groups', [g['name'] for g in json.load(sys.stdin)])"
    curl -sf -b "$jar" "$base/api/regulars" | python3 -c "import sys,json; print('regulars', sorted((r['name'], r['amount']) for r in json.load(sys.stdin)))"
    for m in 2030-01 2030-02 2030-03; do
      curl -sf -b "$jar" "$base/api/months/$m" | python3 -c "import sys,json; d=json.load(sys.stdin); print(d['month'], sorted((i['name'], i['amount'], i['status']) for i in d['items']))"
    done
  }
}

say "1. Take a backup of $BASE and download it"
login "$LIVE" "$BASE"
NAME=$(curl -sf -b "$LIVE" -X POST -H 'content-type: application/json' -d '{}' "$BASE/api/backups" | python3 -c "import sys,json; print(json.load(sys.stdin)['name'])")
mkdir -p "$WORK/restored"
curl -sf -b "$LIVE" -o "$WORK/restored/monnoly.db" "$BASE/api/backups/$NAME"
echo "   $NAME, $(wc -c < "$WORK/restored/monnoly.db") bytes"
fingerprint "$LIVE" "$BASE" > "$WORK/live.txt"

say "2. Start a second Monnoly from that file, on port $PORT"
MONNOLY_DATA_DIR="$WORK/restored" MONNOLY_BIND="127.0.0.1:$PORT" MONNOLY_BACKUP_HOURS=0 MONNOLY_WEB_DIR= "$BIN" > "$WORK/server.log" 2>&1 &
PID=$!
trap 'kill $PID 2>/dev/null || true' EXIT
for _ in $(seq 1 50); do curl -sf "http://127.0.0.1:$PORT/api/health" > /dev/null && break; sleep 0.2; done
curl -sf "http://127.0.0.1:$PORT/api/health" > /dev/null || { cat "$WORK/server.log"; exit 1; }
echo "   running (pid $PID)"

say "3. Sign in to the copy with the same password and compare"
login "$COPY" "http://127.0.0.1:$PORT" || { echo "   could not sign in to the restored copy"; exit 1; }
fingerprint "$COPY" "http://127.0.0.1:$PORT" > "$WORK/copy.txt"
sed 's/^/   /' "$WORK/copy.txt"
if diff -u "$WORK/live.txt" "$WORK/copy.txt"; then
  printf '\nRESTORE OK: the backup holds the same settings, groups, regulars and months.\n'
else
  printf '\nRESTORE DIFFERS (see above). Something changed between the backup and the check, or the backup is wrong.\n'
  exit 1
fi
