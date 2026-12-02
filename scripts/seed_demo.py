"""Fills an EMPTY Monnoly with a believable person's month, for trying it out
and for screenshots: regulars for cards, home, savings and bills, last
month marked off, this month half done, next month's card bill already in.
Never point it at real data.

    python scripts/seed_demo.py [base-url]      (default http://127.0.0.1:8790)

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


def month(offset):
    t = date.today()
    i = t.year * 12 + t.month - 1 + offset
    return f"{i // 12:04d}-{i % 12 + 1:02d}"


def rs(rupees):
    return rupees * 100


c = Client()
if not c.call("GET", "/setup")["needs_setup"]:
    raise SystemExit("This Monnoly already has an account: the demo only goes into an empty one.")
c.call("POST", "/setup", {"username": "demo", "display_name": "Asha", "password": "demo-password-1", "locale": "en"})
c.call("PATCH", "/me", {"tour_seen": True})
c.call("PATCH", "/settings", {"income": rs(120000), "cushion_pct": 10})

prev, now, nxt = month(-1), month(0), month(1)
REGULARS = [
    # group, name, note, amount, varies, day, every, start
    ("cards", "HDFC Regalia", "card ending 4821", 18450, True, 5, 1, prev),
    ("cards", "ICICI Amazon Pay", "card ending 1107", 6230, True, 12, 1, prev),
    ("cards", "SBI SimplyClick", "card ending 3390", 2940, True, 18, 1, prev),
    ("home", "Home kharcha", "for Ammi", 15000, False, 1, 1, prev),
    ("home", "Parents' medicines", "monthly refill", 2400, False, 3, 1, prev),
    ("savings", "MF SIP · Flexi cap", "auto-debit", 10000, False, 7, 1, prev),
    ("savings", "MF SIP · Nifty 50", "auto-debit", 5000, False, 7, 1, prev),
    ("savings", "PPF", "before the 5th for interest", 5000, False, 4, 1, prev),
    ("savings", "NPS Tier I", None, 4000, False, 15, 1, prev),
    ("bills", "Electricity", "MSEDCL", 1840, True, 20, 1, prev),
    ("bills", "Internet", "Airtel fibre", 999, False, 10, 1, prev),
    ("bills", "Mobile", "Jio postpaid", 449, False, 14, 1, prev),
    ("bills", "Car insurance", "yearly", 14200, False, 22, 12, nxt),
]
ids = {}
for g, name, note, amount, varies, day, every, start in REGULARS:
    r = c.call("POST", "/regulars", {"group_id": g, "name": name, "note": note, "amount": rs(amount), "varies": varies,
                                    "due_day": day, "every_months": every, "start_month": start})
    ids[name] = r["id"]


def rows(m):
    return {i["name"]: i for i in c.call("GET", f"/months/{m}")["items"]}


# Last month: all done; the Nifty SIP skipped, the mobile bill missed.
last = rows(prev)
for name, it in last.items():
    status = {"MF SIP · Nifty 50": "adjusted", "Mobile": "not_paid"}.get(name, "paid")
    body = {"status": status}
    if name == "HDFC Regalia":
        body["amount"] = rs(16920)
    if name == "Electricity":
        body["amount"] = rs(1765)
    c.call("PATCH", f"/items/{it['id']}", body)
c.call("POST", f"/items/{last['Mobile']['id']}/carry")

# This month: the real card bills are in; a few rows done.
cur = rows(now)
c.call("PATCH", f"/items/{cur['HDFC Regalia']['id']}", {"amount": rs(18450)})
c.call("PATCH", f"/items/{cur['ICICI Amazon Pay']['id']}", {"amount": rs(6230)})
c.call("PATCH", f"/items/{cur['Home kharcha']['id']}", {"status": "paid"})
c.call("PATCH", f"/items/{cur["Parents' medicines"]['id']}", {"status": "paid"})
c.call("PATCH", f"/items/{cur['PPF']['id']}", {"status": "paid"})
c.call("PATCH", f"/items/{cur['MF SIP · Nifty 50']['id']}", {"status": "adjusted"})
c.call("POST", f"/months/{now}/items", {"group_id": "home", "name": "Car service", "note": "one-off", "amount": rs(4200), "due_day": 16})

# Next month: the HDFC statement came early.
c.call("PATCH", f"/items/{rows(nxt)['HDFC Regalia']['id']}", {"amount": rs(21780)})
print("Demo ready. Sign in as demo / demo-password-1")
