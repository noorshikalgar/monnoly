#!/usr/bin/env bash
# End-to-end API test against a running Monnoly with an EMPTY database.
#   scripts/smoke.sh [base-url]
# Uses the sandbox by default (scripts/reset-test.sh wipes it). Works in
# months far ahead (2030) so "today" never changes the answers.
set -euo pipefail

BASE="${1:-http://127.0.0.1:8790}"
WORK="$(mktemp -d)"
ME="$WORK/me.jar"
ANON="$WORK/anon.jar"
pass=0
export PYTHONUTF8=1

ok() { pass=$((pass + 1)); printf '  ok  %s\n' "$1"; }
fail() { printf '  FAIL %s\n' "$1"; exit 1; }
jget() { python3 -c "import sys,json; d=json.load(sys.stdin); print(eval('d'+sys.argv[1]))" "$1"; }
# py <expr> : evaluates a Python expression over the JSON on stdin (as d)
py() { python3 -c "import sys,json; d=json.load(sys.stdin); print($1)"; }
# call <jar> <method> <path> [json] -> body, then a last line with the HTTP code
call() {
  local jar=$1 method=$2 path=$3 body=${4:-}
  if [ -n "$body" ]; then
    curl -s -w '\n%{http_code}' -b "$jar" -c "$jar" -X "$method" -H 'content-type: application/json' -d "$body" "$BASE$path"
  else
    curl -s -w '\n%{http_code}' -b "$jar" -c "$jar" -X "$method" "$BASE$path"
  fi
}
code_of() { local out; out=$(call "$@"); printf '%s' "${out##*$'\n'}"; }
api() { # api <jar> <method> <path> [json] -> body; fails on non-2xx
  local out code
  out=$(call "$@"); code=${out##*$'\n'}; out=${out%$'\n'*}
  [[ $code == 2* ]] || { echo "  HTTP $code from $2 $3: $out" >&2; return 1; }
  printf '%s' "$out"
}
expect() { # expect <code> <label> <call args...>
  local want=$1 label=$2; shift 2
  local got; got=$(code_of "$@")
  [ "$got" = "$want" ] || fail "$label: wanted HTTP $want, got $got"
  ok "$label"
}
# item <month> <name> -> that row's JSON
item() { api "$ME" GET "/api/months/$1" | python3 -c "import sys,json; n=sys.argv[1]; print(json.dumps(next(i for i in json.load(sys.stdin)['items'] if i['name']==n)))" "$2"; }
count() { api "$ME" GET "/api/months/$1" | py "len(d['items'])"; }
totals() { api "$ME" GET "/api/outlook?from=$1&n=1" | py "json.dumps(d[0])"; }

echo "Monnoly smoke test against $BASE"
[ "$(curl -sf "$BASE/api/health" | jget "['status']")" = "ok" ] || fail "health"
[ "$(curl -sf "$BASE/api/setup" | jget "['needs_setup']")" = "True" ] || fail "server must be fresh"
ok "fresh server needs setup"

# --- account --------------------------------------------------------------------
expect 400 "setup refuses a short password" "$ME" POST /api/setup '{"username":"asha","display_name":"Asha","password":"short"}'
expect 400 "setup refuses a bad username" "$ME" POST /api/setup '{"username":"a b","display_name":"Asha","password":"longenough1"}'
OUT=$(api "$ME" POST /api/setup '{"username":"Asha","display_name":"Asha Kulkarni","password":"longenough1","locale":"mr"}')
[ "$(echo "$OUT" | jget "['username']")" = "asha" ] && [ "$(echo "$OUT" | jget "['locale']")" = "mr" ] || fail "setup"
[ "$(echo "$OUT" | jget "['currency']")" = "INR" ] && [ "$(echo "$OUT" | jget "['tour_seen']")" = "False" ] || fail "currency and tour"
ok "setup creates the account with language, INR and the welcome tour"
expect 409 "a second setup is refused" "$ANON" POST /api/setup '{"username":"evil","display_name":"Evil","password":"longenough1"}'
expect 400 "wrong password" "$ANON" POST /api/auth/login '{"username":"asha","password":"nope-nope"}'
expect 400 "unknown user gets the same answer" "$ANON" POST /api/auth/login '{"username":"ghost","password":"nope-nope"}'
for p in /api/me /api/groups /api/regulars /api/months/2030-01 /api/outlook /api/settings /api/privacy /api/backups "/api/export/items.csv?from=2030-01&to=2030-12"; do
  [ "$(code_of "$ANON" GET "$p")" = "401" ] || fail "$p without a session"
done
ok "every page needs a session"
api "$ME" PATCH /api/me '{"tour_seen":true,"locale":"en"}' | py "d['tour_seen']" | grep -q True || fail "tour seen"
ok "the tour can be marked seen"

# --- settings -------------------------------------------------------------------
S=$(api "$ME" GET /api/settings)
[ "$(echo "$S" | py "(d['income'], d['cushion_pct'])")" = "(0, 10)" ] || fail "default settings"
api "$ME" PATCH /api/settings '{"income":10000000,"cushion_pct":15}' > /dev/null
[ "$(api "$ME" GET /api/settings | py "(d['income'], d['cushion_pct'])")" = "(10000000, 15)" ] || fail "settings saved"
ok "usual income and cushion are saved"
expect 400 "a cushion over 90% is refused" "$ME" PATCH /api/settings '{"cushion_pct":95}'
expect 400 "a negative income is refused" "$ME" PATCH /api/settings '{"income":-5}'

# --- groups ---------------------------------------------------------------------
GLIST=$(api "$ME" GET /api/groups)
[ "$(echo "$GLIST" | py "len(d)")" = "4" ] || fail "four starter groups"
CARDS=$(echo "$GLIST" | py "d[0]['id']"); BILLS=$(echo "$GLIST" | py "d[3]['id']")
ok "four starter groups"
G=$(api "$ME" POST /api/groups '{"name":"Travel","icon":"plane","color":"#0369a1"}' | jget "['id']")
ok "a group can be added"
expect 400 "an unknown icon is refused" "$ME" POST /api/groups '{"name":"X","icon":"skull-evil","color":"#0369a1"}'
expect 400 "a bad colour is refused" "$ME" POST /api/groups '{"name":"X","icon":"plane","color":"red;}"}'
api "$ME" PUT "/api/groups/$G" '{"name":"Trips","icon":"plane","color":"#be185d"}' | py "d['name']" | grep -q Trips || fail "rename group"
ok "a group can be renamed"
ORDER=$(api "$ME" GET /api/groups | py "json.dumps([g['id'] for g in d][::-1])")
api "$ME" PUT /api/groups/order "$ORDER" > /dev/null
[ "$(api "$ME" GET /api/groups | py "d[0]['id']")" = "$G" ] || fail "reorder"
ok "groups can be reordered"

# --- regulars -------------------------------------------------------------------
reg() { api "$ME" POST /api/regulars "$1" | jget "['id']"; }
CARD=$(reg "{\"group_id\":\"$CARDS\",\"name\":\"Card bill\",\"amount\":3000000,\"due_day\":5,\"start_month\":\"2030-01\"}")
ELEC=$(reg "{\"group_id\":\"$BILLS\",\"name\":\"Electricity\",\"amount\":150000,\"varies\":true,\"due_day\":10,\"start_month\":\"2030-01\"}")
INS=$(reg "{\"group_id\":\"$BILLS\",\"name\":\"Insurance\",\"amount\":2400000,\"due_day\":20,\"every_months\":12,\"start_month\":\"2030-03\"}")
EMI=$(reg "{\"group_id\":\"$G\",\"name\":\"EMI\",\"amount\":500000,\"due_day\":1,\"start_month\":\"2030-01\",\"end_month\":\"2030-02\"}")
ok "regulars: monthly, varying, yearly and with an end month"
expect 400 "every 5 months is refused" "$ME" POST /api/regulars "{\"group_id\":\"$BILLS\",\"name\":\"X\",\"amount\":100,\"due_day\":1,\"every_months\":5}"
expect 400 "due day 0 is refused" "$ME" POST /api/regulars "{\"group_id\":\"$BILLS\",\"name\":\"X\",\"amount\":100,\"due_day\":0}"
expect 400 "a negative amount is refused" "$ME" POST /api/regulars "{\"group_id\":\"$BILLS\",\"name\":\"X\",\"amount\":-100,\"due_day\":1}"
expect 400 "an end before the start is refused" "$ME" POST /api/regulars "{\"group_id\":\"$BILLS\",\"name\":\"X\",\"amount\":100,\"due_day\":1,\"start_month\":\"2030-05\",\"end_month\":\"2030-01\"}"
expect 400 "an unknown group is refused" "$ME" POST /api/regulars '{"group_id":"nope","name":"X","amount":100,"due_day":1}'
expect 409 "a group in use cannot be removed" "$ME" DELETE "/api/groups/$G"

# --- months ---------------------------------------------------------------------
[ "$(count 2030-01)" = "3" ] || fail "January has card, electricity and EMI"
[ "$(count 2030-01)" = "3" ] || fail "opening a month twice adds nothing"
ok "a month gets its regulars once"
[ "$(api "$ME" GET /api/months/2030-03 | py "sorted(i['name'] for i in d['items'])")" = "['Card bill', 'Electricity', 'Insurance']" ] || fail "March: yearly in, EMI out"
ok "yearly payments land in their month; ended ones stop"
expect 400 "a bad month is refused" "$ME" GET /api/months/2030-13

E1=$(item 2030-01 Electricity | jget "['id']")
[ "$(item 2030-02 Electricity | py "(d['amount'], d['estimated'])")" = "(150000, True)" ] || fail "February electricity is an estimate"
api "$ME" PATCH "/api/items/$E1" '{"amount":180000}' > /dev/null
[ "$(item 2030-02 Electricity | py "(d['amount'], d['estimated'])")" = "(180000, True)" ] || fail "estimate follows the real amount"
[ "$(item 2030-01 Electricity | py "d['estimated']")" = "False" ] || fail "a typed amount is not an estimate"
ok "a varying amount: later months follow the latest real one"

# Status and totals. January: card 30,000 + electricity 1,800 + EMI 5,000.
C1=$(item 2030-01 "Card bill" | jget "['id']"); M1=$(item 2030-01 EMI | jget "['id']")
expect 400 "an unknown status is refused" "$ME" PATCH "/api/items/$C1" '{"status":"maybe"}'
api "$ME" PATCH "/api/items/$C1" '{"status":"paid"}' > /dev/null
[ "$(totals 2030-01 | py "(d['out'], d['paid'], d['left'], d['verdict'])")" = "(3680000, 3000000, 6320000, 'bearable')" ] || fail "totals"
api "$ME" PATCH "/api/items/$M1" '{"status":"adjusted"}' > /dev/null
[ "$(totals 2030-01 | py "(d['out'], d['left'])")" = "(3180000, 6820000)" ] || fail "adjusted is not counted"
ok "paid and adjusted rows count the right way"

# Not paid, carried to the next month.
api "$ME" PATCH "/api/items/$E1" '{"status":"not_paid"}' > /dev/null
[ "$(totals 2030-01 | py "d['out']")" = "3180000" ] || fail "not paid still counts"
CARRIED=$(api "$ME" POST "/api/items/$E1/carry" | jget "['id']")
[ "$(api "$ME" GET /api/months/2030-02 | py "[i['amount'] for i in d['items'] if i['carried_from']]")" = "[180000]" ] || fail "carried row"
expect 409 "a row is carried only once" "$ME" POST "/api/items/$E1/carry"
C2=$(item 2030-02 "Card bill" | jget "['id']")
expect 409 "only not-paid rows can be carried" "$ME" POST "/api/items/$C2/carry"
ok "a not-paid row is carried to next month"

# One-offs and removed rows.
ONE=$(api "$ME" POST /api/months/2030-02/items "{\"group_id\":\"$G\",\"name\":\"Car service\",\"amount\":420000,\"due_day\":16}" | jget "['id']")
[ "$(count 2030-02)" = "5" ] || fail "one-off added"
api "$ME" DELETE "/api/items/$ONE" > /dev/null
api "$ME" DELETE "/api/items/$C2" > /dev/null
[ "$(count 2030-02)" = "3" ] || fail "one-off deleted and regular row removed"
[ "$(count 2030-02)" = "3" ] || fail "a removed row stays removed"
ok "one-offs come and go; a removed regular row does not come back"

# Income for one month only.
api "$ME" PUT /api/months/2030-02/income '{"amount":100000}' > /dev/null
[ "$(api "$ME" GET /api/months/2030-02 | py "(d['income'], d['income_own'])")" = "(100000, True)" ] || fail "own income"
[ "$(totals 2030-02 | py "d['verdict']")" = "not_bearable" ] || fail "verdict follows income"
api "$ME" PUT /api/months/2030-02/income '{"amount":null}' > /dev/null
[ "$(api "$ME" GET /api/months/2030-02 | py "(d['income'], d['income_own'])")" = "(10000000, False)" ] || fail "back to usual"
ok "a month can have its own income, and go back to the usual"
[ "$(api "$ME" GET "/api/outlook?from=2030-01&n=12" | py "len(d)")" = "12" ] || fail "outlook"
ok "outlook covers the months asked for"

# Changing a regular for all months, then stopping it.
api "$ME" PUT "/api/regulars/$CARD" "{\"group_id\":\"$CARDS\",\"name\":\"Card bill\",\"amount\":2500000,\"due_day\":5,\"start_month\":\"2030-01\"}" > /dev/null
[ "$(item 2030-04 "Card bill" | py "d['amount']")" = "2500000" ] || fail "new amount ahead"
[ "$(item 2030-01 "Card bill" | py "d['amount']")" = "3000000" ] || fail "paid row keeps its amount"
ok "changing a regular updates untouched months, not paid ones"
api "$ME" DELETE "/api/regulars/$INS" > /dev/null
[ "$(api "$ME" GET /api/months/2031-03 | py "[i['name'] for i in d['items'] if i['name']=='Insurance']")" = "[]" ] || fail "stopped regular"
ok "a removed regular stops appearing"

# --- privacy lock ---------------------------------------------------------------
[ "$(api "$ME" GET /api/privacy | jget "['has_pin']")" = "False" ] || fail "no PIN yet"
expect 400 "a 3-digit PIN is refused" "$ME" PUT /api/privacy/pin '{"pin":"123","password":"longenough1"}'
expect 400 "setting the PIN needs the password" "$ME" PUT /api/privacy/pin '{"pin":"2468","password":"wrong-one"}'
api "$ME" PUT /api/privacy/pin '{"pin":"2468","password":"longenough1"}' > /dev/null
[ "$(api "$ME" GET /api/privacy | jget "['has_pin']")" = "True" ] || fail "PIN set"
expect 400 "a wrong PIN is refused" "$ME" POST /api/privacy/unlock '{"pin":"1111"}'
expect 200 "the right PIN unlocks" "$ME" POST /api/privacy/unlock '{"pin":"2468"}'
expect 400 "removing the PIN needs the password" "$ME" DELETE /api/privacy/pin '{"password":"wrong-one"}'
api "$ME" DELETE /api/privacy/pin '{"password":"longenough1"}' > /dev/null
[ "$(api "$ME" GET /api/privacy | jget "['has_pin']")" = "False" ] || fail "PIN removed"
ok "PIN: set and removed with the password, unlock checks it"

# --- overview -------------------------------------------------------------------
OV=$(api "$ME" GET /api/overview)
[ "$(echo "$OV" | py "(len(d['months']), len(d['prev_months']), len(d['years']), d['year'] == int(d['today'][:4]))")" = "(12, 12, 5, True)" ] || fail "overview shape"
Y=$(echo "$OV" | py "d['year']")
expect 400 "overview refuses a year far ahead" "$ME" GET /api/overview?year=2999
api "$ME" PUT "/api/reflections/$Y" '{"went_well":"  Paid every bill.  ","surprised":"","next_time":"Save more."}' > /dev/null
[ "$(api "$ME" GET /api/overview | py "(d['reflection']['went_well'], d['reflection']['surprised'], d['reflection']['next_time'])")" = "('Paid every bill.', None, 'Save more.')" ] || fail "reflection saved and trimmed"
LONG=$(python3 -c "print('x'*2001)")
expect 400 "a reflection note over 2000 characters is refused" "$ME" PUT "/api/reflections/$Y" "{\"went_well\":\"$LONG\"}"
ok "overview and reflections"

# --- export and backups ---------------------------------------------------------
api "$ME" POST /api/months/2030-05/items "{\"group_id\":\"$G\",\"name\":\"=HYPERLINK(1)\",\"amount\":100,\"due_day\":1}" > /dev/null
CSV=$(api "$ME" GET "/api/export/items.csv?from=2030-01&to=2030-12")
echo "$CSV" | grep -q "Electricity" || fail "CSV rows"
echo "$CSV" | grep -q "'=HYPERLINK" || fail "CSV formula guard"
ok "CSV export, with spreadsheet formulas made harmless"
expect 400 "an export over ten years is refused" "$ME" GET "/api/export/items.csv?from=2000-01&to=2030-12"
NAME=$(api "$ME" POST /api/backups '{}' | jget "['name']")
[ "$(api "$ME" GET /api/backups | py "len(d) >= 1")" = "True" ] || fail "backup listed"
[ "$(code_of "$ME" GET "/api/backups/$NAME")" = "200" ] || fail "backup download"
expect 404 "no path tricks in backup names" "$ME" GET "/api/backups/..%2Fmonnoly.db"
ok "a backup can be made, listed and downloaded"

# --- other income and day-to-day spending --------------------------------------
INC=$(api "$ME" POST /api/incomes '{"name":"Flat rent","amount":1500000,"every_months":1,"start_month":"2031-01","end_month":"2031-02"}' | jget "['id']")
api "$ME" POST /api/incomes '{"name":"Bonus","amount":500000,"every_months":0,"start_month":"2031-02"}' > /dev/null
[ "$(api "$ME" GET /api/months/2031-02 | py "sum(i['amount'] for i in d['extra_income'])")" = "2000000" ] || fail "rent and bonus in February"
[ "$(api "$ME" GET /api/months/2031-03 | py "len(d['extra_income'])")" = "0" ] || fail "rent ended in February"
I2=$(api "$ME" GET "/api/outlook?from=2031-02&n=1" | py "d[0]['income']")
I3=$(api "$ME" GET "/api/outlook?from=2031-03&n=1" | py "d[0]['income']")
[ $((I2 - I3)) = 2000000 ] || fail "the outlook adds other income ($I2 vs $I3)"
ok "other income comes in its months only, and the outlook counts it"
expect 400 "income every 5 months is refused" "$ME" POST /api/incomes '{"name":"X","amount":100,"every_months":5,"start_month":"2031-01"}'
expect 400 "income of 0 is refused" "$ME" POST /api/incomes '{"name":"X","amount":0,"every_months":1,"start_month":"2031-01"}'
expect 404 "an unknown income" "$ME" PUT /api/incomes/nope '{"name":"X","amount":100,"every_months":1,"start_month":"2031-01"}'
api "$ME" PUT "/api/incomes/$INC" '{"name":"Flat rent","amount":1600000,"every_months":1,"start_month":"2031-01","end_month":"2031-02"}' > /dev/null
[ "$(api "$ME" GET /api/incomes | py "[i['amount'] for i in d if i['name']=='Flat rent'][0]")" = "1600000" ] || fail "income edit"
expect 200 "an income can be deleted" "$ME" DELETE "/api/incomes/$INC"

[ "$(api "$ME" GET /api/spend-categories | py "len(d)")" = "7" ] || fail "seven starter categories"
CAT=$(api "$ME" POST /api/spend-categories '{"name":"Kids","icon":"users","color":"#be185d"}' | jget "['id']")
expect 400 "a category with an unknown icon is refused" "$ME" POST /api/spend-categories '{"name":"X","icon":"skull","color":"#be185d"}'
expect 400 "a category with a bad colour is refused" "$ME" POST /api/spend-categories '{"name":"X","icon":"users","color":"red"}'
ok "own categories can be added"
O3=$(api "$ME" GET "/api/outlook?from=2031-03&n=1" | py "d[0]['out']")
S1=$(api "$ME" POST /api/spends "{\"date\":\"2031-03-04\",\"category_id\":\"$CAT\",\"amount\":45050,\"note\":\"=school trip\"}" | jget "['id']")
api "$ME" POST /api/spends '{"date":"2031-03-31","category_id":"food","amount":10000}' > /dev/null
api "$ME" POST /api/spends '{"date":"2031-04-01","category_id":"food","amount":777}' > /dev/null
[ "$(api "$ME" GET /api/months/2031-03 | py "d['spent']")" = "55050" ] || fail "spent in March"
[ "$(api "$ME" GET "/api/spends?month=2031-03" | py "len(d)")" = "2" ] || fail "March list"
[ "$(api "$ME" GET "/api/outlook?from=2031-03&n=1" | py "d[0]['out']")" = "$((O3 + 55050))" ] || fail "the outlook counts spending as going out"
ok "spending adds up by month and counts as going out"
expect 400 "30 February is refused" "$ME" POST /api/spends '{"date":"2031-02-30","category_id":"food","amount":100}'
expect 400 "an unknown category is refused" "$ME" POST /api/spends '{"date":"2031-03-01","category_id":"nope","amount":100}'
expect 400 "spending of 0 is refused" "$ME" POST /api/spends '{"date":"2031-03-01","category_id":"food","amount":0}'
expect 409 "a used category cannot be deleted" "$ME" DELETE "/api/spend-categories/$CAT"
[ "$(api "$ME" PUT "/api/spend-categories/$CAT" '{"name":"Kids","icon":"users","color":"#be185d","hidden":true}' | jget "['hidden']")" = "True" ] || fail "hide"
ok "a used category can be hidden"
CSV=$(api "$ME" GET "/api/export/spends.csv?from=2031-03&to=2031-03")
echo "$CSV" | grep -q "'=school trip" && echo "$CSV" | grep -q "Kids" && ! echo "$CSV" | grep -q "2031-04-01" || fail "spending CSV"
ok "spending CSV has the month, safe from formulas"
api "$ME" PUT "/api/spends/$S1" "{\"date\":\"2031-03-05\",\"category_id\":\"food\",\"amount\":100,\"note\":null}" > /dev/null
[ "$(api "$ME" GET /api/months/2031-03 | py "d['spent']")" = "10100" ] || fail "spend edit"
expect 200 "spending can be deleted" "$ME" DELETE "/api/spends/$S1"
CAT2=$(api "$ME" POST /api/spend-categories '{"name":"Unused","icon":"film","color":"#0369a1"}' | jget "['id']")
expect 200 "an unused category can be deleted" "$ME" DELETE "/api/spend-categories/$CAT2"

# --- password and sign out ------------------------------------------------------
# Wrong passwords above (sign-in, PIN) already count towards the lock-out, so
# this part makes no more mistakes: change, change back, sign out, sign in.
expect 400 "changing the password needs the current one" "$ME" POST /api/me/password '{"current":"wrong-one","new":"evenlonger22"}'
api "$ME" POST /api/me/password '{"current":"longenough1","new":"evenlonger22"}' > /dev/null
api "$ME" POST /api/me/password '{"current":"evenlonger22","new":"longenough1"}' > /dev/null
api "$ME" POST /api/auth/logout > /dev/null
expect 401 "signed out" "$ME" GET /api/me
api "$ME" POST /api/auth/login '{"username":"asha","password":"longenough1"}' > /dev/null
expect 200 "signed in again" "$ME" GET /api/me
ok "password change and sign out"

printf '\nSMOKE OK: %d checks passed.\n' "$pass"
