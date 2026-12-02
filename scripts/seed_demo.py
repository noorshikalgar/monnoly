"""Fills an EMPTY Monnoly with a made-up person's last five years, for trying
it out and for screenshots: a salaried city household with rent, a car loan,
two credit cards, SIPs, insurance, school fees, help, maintenance and
utilities. Amounts grow a little each year, electricity peaks in summer, a
few SIPs are skipped and one or two bills are missed. Never point it at
real data.

    python3 scripts/seed_demo.py [base-url]      (default http://127.0.0.1:8790)

Sign in afterwards as demo / demo-password-1.
"""

import http.cookiejar
import json
import sys
import urllib.request
from datetime import date

BASE = (sys.argv[1] if len(sys.argv) > 1 else "http://127.0.0.1:8790").rstrip("/")


class Client:
    def __init__(self):
        self.opener = urllib.request.build_opener(urllib.request.HTTPCookieProcessor(http.cookiejar.CookieJar()))

    def call(self, method, path, body=None):
        data = json.dumps(body).encode() if body is not None else None
        req = urllib.request.Request(BASE + "/api" + path, data=data, method=method)
        if data is not None:
            req.add_header("content-type", "application/json")
        try:
            with self.opener.open(req) as res:
                text = res.read().decode()
                return json.loads(text) if text else None
        except urllib.error.HTTPError as e:
            raise SystemExit(f"{method} {path}: {e.code} {e.read().decode()}")


def month_at(offset):
    t = date.today()
    i = t.year * 12 + t.month - 1 + offset
    return f"{i // 12:04d}-{i % 12 + 1:02d}"


def rs(rupees):
    return int(round(rupees)) * 100


def wobble(key, spread):
    """A steady pseudo-random factor in [1-spread, 1+spread] for a key."""
    h = 0
    for ch in key:
        h = (h * 131 + ord(ch)) % 1_000_003
    return 1 + spread * ((h % 2001) / 1000 - 1)


TODAY = month_at(0)
YEAR = int(TODAY[:4])
START = f"{YEAR - 4}-01"

c = Client()
if not c.call("GET", "/setup")["needs_setup"]:
    raise SystemExit("This Monnoly already has an account: the demo only goes into an empty one.")
c.call("POST", "/setup", {"username": "demo", "display_name": "Rohan", "password": "demo-password-1", "locale": "en"})
c.call("PATCH", "/me", {"tour_seen": True})

# Take-home pay per year: a raise every April.
PAY = {YEAR - 4: 98000, YEAR - 3: 108000, YEAR - 2: 121000, YEAR - 1: 133000, YEAR: 146000}
c.call("PATCH", "/settings", {"income": rs(PAY[YEAR]), "cushion_pct": 10})


def pay_for(m):
    y, mo = int(m[:4]), int(m[5:])
    return PAY[y] if mo >= 4 or y - 1 not in PAY else PAY[y - 1]


# group, name, note, amount today, varies, day, every, start, end, yearly growth
REGULARS = [
    ("home", "Rent", "2 BHK", 26000, False, 1, 1, START, None, 0.06),
    ("cards", "Car loan EMI", "ends Mar 2029", 14600, False, 5, 1, f"{YEAR - 2}-04", f"{YEAR + 2}-03", 0),
    ("cards", "Rewards card", "statement on the 28th", 17500, True, 15, 1, START, None, 0.09),
    ("cards", "Shopping card", "statement on the 3rd", 5200, True, 22, 1, f"{YEAR - 3}-07", None, 0.1),
    ("savings", "SIP · Index fund", "auto-debit", 10000, False, 7, 1, START, None, 0.15),
    ("savings", "SIP · Flexi cap", "auto-debit", 5000, False, 7, 1, f"{YEAR - 2}-01", None, 0.1),
    ("savings", "Term insurance", "yearly", 18400, False, 25, 12, f"{YEAR - 4}-03", None, 0),
    ("savings", "Health insurance", "family floater, yearly", 27600, False, 10, 12, f"{YEAR - 4}-08", None, 0.08),
    ("home", "School fees", "every quarter", 21000, False, 10, 3, f"{YEAR - 3}-06", None, 0.08),
    ("home", "Household help", None, 4500, False, 1, 1, START, None, 0.07),
    ("home", "Society maintenance", None, 3200, False, 5, 1, START, None, 0.05),
    ("bills", "Electricity", None, 1900, True, 20, 1, START, None, 0.05),
    ("bills", "Cooking gas", None, 950, True, 12, 1, START, None, 0.04),
    ("bills", "Mobile & internet", None, 1400, False, 14, 1, START, None, 0.03),
    ("bills", "Subscriptions", "streaming, cloud", 650, False, 18, 1, f"{YEAR - 3}-01", None, 0.1),
]
GROWTH = {r[1]: r[9] for r in REGULARS}
BASEAMT = {r[1]: r[3] for r in REGULARS}
for g, name, note, amount, varies, day, every, start, end, _ in REGULARS:
    c.call("POST", "/regulars", {"group_id": g, "name": name, "note": note, "amount": rs(amount), "varies": varies,
                                 "due_day": day, "every_months": every, "start_month": start, "end_month": end})


def amount_for(name, m):
    y, mo = int(m[:4]), int(m[5:])
    a = BASEAMT[name] / (1 + GROWTH[name]) ** (YEAR - y)
    if name == "Electricity":
        a *= {4: 1.6, 5: 1.9, 6: 1.7, 7: 1.2, 10: 1.1}.get(mo, 0.9)
    if name in ("Rewards card", "Shopping card"):
        a *= wobble(name + m, 0.25)
        if mo in (10, 11):  # festive shopping
            a *= 1.45
    if name == "Cooking gas":
        a *= wobble(name + m, 0.08)
    return a


# Skipped on purpose, missed (and carried), and one-off rows, by month offset.
SKIP = {-41: "SIP · Index fund", -30: "SIP · Index fund", -19: "SIP · Flexi cap", -14: "SIP · Index fund", -5: "SIP · Flexi cap"}
MISS = {-27: "Shopping card", -8: "Society maintenance"}
ONE_OFF = {
    -45: [("home", "Diwali shopping", 22000)],
    -38: [("home", "Medical bills", 14500)],
    -33: [("home", "Diwali shopping", 26000), ("bills", "Laptop repair", 8200)],
    -26: [("home", "Family trip", 38000)],
    -21: [("home", "Diwali shopping", 28000)],
    -16: [("home", "Wedding gift", 15000)],
    -9: [("home", "Diwali shopping", 31000)],
    -4: [("home", "Family trip", 42000)],
}
NOTES = {
    YEAR - 2: ("Started the second SIP.", "How much the festive months cost.", "Keep three months of expenses aside before the car loan."),
    YEAR - 1: ("Paid every card bill in full.", "Summer electricity bills, again.", "Raise the SIP after the appraisal and plan insurance premiums early."),
}

first = (int(START[:4]) * 12 + int(START[5:]) - 1)
now = YEAR * 12 + int(TODAY[5:]) - 1
for off in range(first - now, 3):
    m = month_at(off)
    if off < 0 and pay_for(m) != PAY[YEAR]:
        c.call("PUT", f"/months/{m}/income", {"amount": rs(pay_for(m))})
    for g, name, amount in ONE_OFF.get(off, []):
        c.call("POST", f"/months/{m}/items", {"group_id": g, "name": name, "amount": rs(amount), "due_day": 20})
    items = c.call("GET", f"/months/{m}")["items"]
    for it in items:
        name = it["name"]
        body = {}
        if name in BASEAMT and off <= 1:
            body["amount"] = rs(amount_for(name, m))
        if off < 0:
            body["status"] = "adjusted" if SKIP.get(off) == name else "not_paid" if MISS.get(off) == name else "paid"
        elif off == 0 and it["due_day"] < date.today().day:
            body["status"] = "adjusted" if name == "SIP · Flexi cap" else "paid"
        if body:
            c.call("PATCH", f"/items/{it['id']}", body)
        if off < 0 and MISS.get(off) == name:
            c.call("POST", f"/items/{it['id']}/carry")

for y, (well, surprised, nxt) in NOTES.items():
    c.call("PUT", f"/reflections/{y}", {"went_well": well, "surprised": surprised, "next_time": nxt})
print("Demo ready. Sign in as demo / demo-password-1")
