"""Generates Monnoly's app icons from its mark: a month page with a tick and a
coin resting on its corner, on a plum tile. Same family as Fennoly (green tile,
leaves) and Pennoly (indigo tile, coin and sprout).

The mark is drawn on a 64-unit grid (same shapes as Logo.svelte and
static/icons/icon.svg) and rendered at 4x, then scaled down for smooth edges.

Run: python web/scripts/make-icons.py
"""

from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parent.parent / "static"
ICONS = OUT / "icons"
ICONS.mkdir(parents=True, exist_ok=True)

TILE = "#6D28D9"
RINGS = "#DDD6FE"
HEAD = "#C4B5FD"
PAGE = "#F5F3FF"
TICK = "#6D28D9"
COIN = "#FDE68A"
COIN_RING = "#E0B243"

SVG = """<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64">
  <rect width="64" height="64" rx="15" fill="#6D28D9"/>
  <rect x="11" y="15" width="32" height="32" rx="5" fill="#C4B5FD"/>
  <rect x="11" y="23" width="32" height="24" rx="5" fill="#F5F3FF"/>
  <rect x="11" y="23" width="32" height="8" fill="#F5F3FF"/>
  <path d="M20 11V18M34 11V18" stroke="#DDD6FE" stroke-width="3.2" stroke-linecap="round"/>
  <path d="M18 33L23 38L31 29" fill="none" stroke="#6D28D9" stroke-width="3.4" stroke-linecap="round" stroke-linejoin="round"/>
  <circle cx="44" cy="44" r="13.5" fill="#6D28D9"/>
  <circle cx="44" cy="44" r="11" fill="#FDE68A"/>
  <circle cx="44" cy="44" r="6.5" fill="none" stroke="#E0B243" stroke-width="2.4"/>
</svg>
"""


def render(size: int, *, rounded: bool, mark_scale: float = 1.0) -> Image.Image:
    """Draws the icon. `mark_scale` < 1 shrinks the mark (maskable safe zone)."""
    s = size * 4
    img = Image.new("RGBA", (s, s), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    if rounded:
        draw.rounded_rectangle((0, 0, s - 1, s - 1), radius=s * 15 / 64, fill=TILE)
    else:
        draw.rectangle((0, 0, s, s), fill=TILE)
    unit = s / 64 * mark_scale
    offset = (s - 64 * unit) / 2

    def p(x, y):
        return (offset + x * unit, offset + y * unit)

    def dot(x, y, w, fill):
        cx, cy = p(x, y)
        draw.ellipse((cx - w / 2, cy - w / 2, cx + w / 2, cy + w / 2), fill=fill)

    def line(points, w, fill):
        pts = [p(x, y) for x, y in points]
        draw.line(pts, fill=fill, width=round(w), joint="curve")
        for x, y in points:
            dot(x, y, w, fill)

    def circle(x, y, r, **kw):
        cx, cy = p(x, y)
        r *= unit
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), **kw)

    # The page: header band, then the body with square top corners.
    draw.rounded_rectangle((*p(11, 15), *p(43, 47)), radius=5 * unit, fill=HEAD)
    draw.rounded_rectangle((*p(11, 23), *p(43, 47)), radius=5 * unit, fill=PAGE)
    draw.rectangle((*p(11, 23), *p(43, 31)), fill=PAGE)
    line([(20, 11), (20, 18)], 3.2 * unit, RINGS)
    line([(34, 11), (34, 18)], 3.2 * unit, RINGS)
    line([(18, 33), (23, 38), (31, 29)], 3.4 * unit, TICK)
    # The coin sits on the corner, cut out of the page by a ring of tile.
    circle(44, 44, 13.5, fill=TILE)
    circle(44, 44, 11, fill=COIN)
    circle(44, 44, 6.5, outline=COIN_RING, width=round(2.4 * unit))
    return img.resize((size, size), Image.LANCZOS)


for px in (192, 512):
    render(px, rounded=True).save(ICONS / f"icon-{px}.png")
# Maskable icons are cropped to a circle or squircle by Android: full-bleed
# background, mark inside the 80% safe zone.
render(512, rounded=False, mark_scale=0.78).save(ICONS / "maskable-512.png")
# iOS adds its own rounded corners and dislikes transparency.
render(180, rounded=False).save(ICONS / "apple-touch-icon.png")
render(64, rounded=True).save(OUT / "favicon.ico", sizes=[(16, 16), (32, 32), (48, 48), (64, 64)])
(ICONS / "icon.svg").write_text(SVG, encoding="utf-8")
print("icons written to", ICONS)
