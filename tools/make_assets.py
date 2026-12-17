#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Hero: schematic transit map (lines + stations by zone) in cyan on dark glass,
mirroring the web UI. The GIF pulses the selected interchange and moves a
train dot along the Blue line.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = "#3fd0ff"
# name, line, zone, x, y (0..100 schematic), boardings, interchange
STATIONS = [
    ("Hilltop", "Blue", "North", 38, 10, 7000, False),
    ("North Gate", "Blue", "North", 50, 18, 15000, False),
    ("Museum", "Blue", "Center", 42, 44, 18000, False),
    ("Central Hub", "Blue", "Center", 50, 50, 42000, True),
    ("Market", "Green", "Center", 56, 58, 26000, True),
    ("University", "Green", "East", 76, 62, 19000, False),
    ("Airport Link", "Green", "East", 92, 70, 12000, False),
    ("Harbor", "Green", "South", 48, 84, 21000, False),
    ("Old Town", "Red", "Center", 60, 40, 17000, False),
    ("Stadium", "Red", "East", 82, 38, 23000, True),
    ("South Park", "Red", "South", 64, 82, 9000, False),
]
LINE_COLORS = {"Blue": (63, 208, 255), "Green": (126, 240, 193), "Red": (255, 122, 122)}
# Draw order per line (schematic path order, Harbor is the Green terminus).
LINE_PATHS = {
    "Blue": ["Hilltop", "North Gate", "Museum", "Central Hub"],
    "Green": ["Harbor", "Market", "University", "Airport Link"],
    "Red": ["South Park", "Old Town", "Stadium"],
}


def font(size, bold=False):
    p = "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf"
    if os.path.exists(p):
        return ImageFont.truetype(p, size)
    return ImageFont.load_default()


def hx(c):
    return tuple(int(c[i:i + 2], 16) for i in (1, 3, 5))


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (3, 16, 26))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(3 + int(5 * y / H), 16 + int(14 * y / H), 26 + int(20 * y / H)))
    d.ellipse([-200, -240, 440, 300], fill=hx(ACCENT) + (52,))
    d.ellipse([840, 430, 1380, 920], fill=(126, 240, 193, 38))
    # top bar pills
    d.rounded_rectangle([48, 36, 620, 92], 28, fill=(255, 255, 255, 18), outline=(63, 208, 255, 90))
    d.text((72, 50), "ARA 1067 · Public Transport Atlas", font=font(25, True), fill=(232, 248, 255))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 930 + i * 72
        d.rounded_rectangle([x, 36, x + 60, 92], 28, fill=hx(ACCENT) if i == 0 else (255, 255, 255, 20))
        d.text((x + 16, 52), lab, font=font(20, True), fill=(3, 34, 47) if i == 0 else (220, 240, 250))
    d.text((52, 118), "Schematic network map · coverage by zone", font=font(29, True), fill=(240, 250, 255))
    # hero map panel
    mx0, my0, mx1, my1 = 48, 180, 700, 690
    d.rounded_rectangle([mx0, my0, mx1, my1], 32, fill=(255, 255, 255, 14), outline=(63, 208, 255, 80), width=2)

    def px(x, y):
        return (mx0 + 30 + (x - 24) / 76 * (mx1 - mx0 - 150), my0 + 34 + y / 100 * (my1 - my0 - 72))

    for g in range(10, 100, 10):
        a, b = px(g, 0), px(g, 100)
        d.line([a, b], fill=(63, 208, 255, 26), width=1)
        a, b = px(0, g), px(100, g)
        d.line([a, b], fill=(63, 208, 255, 26), width=1)
    by_name = {s[0]: s for s in STATIONS}
    for zone, (zx, zy) in {"North": (44, 1), "Center": (30, 32), "East": (82, 27), "South": (36, 95)}.items():
        x, y = px(zx, zy)
        d.text((x - 34, y - 12), zone.upper(), font=font(19, True), fill=hx(ACCENT))
    for line, names in LINE_PATHS.items():
        pts = [px(by_name[n][3], by_name[n][4]) for n in names]
        d.line(pts, fill=LINE_COLORS[line] + (235,), width=9, joint="curve")
    # moving train dot on the Blue line
    blue = [px(by_name[n][3], by_name[n][4]) for n in LINE_PATHS["Blue"]]
    seg = t * (len(blue) - 1)
    i = min(int(seg), len(blue) - 2)
    frac = seg - i
    tx = blue[i][0] + (blue[i + 1][0] - blue[i][0]) * frac
    ty = blue[i][1] + (blue[i + 1][1] - blue[i][1]) * frac
    d.ellipse([tx - 11, ty - 11, tx + 11, ty + 11], fill=(255, 255, 255), outline=hx(ACCENT), width=4)
    for name, line, zone, x, y, boardings, interchange in STATIONS:
        cx, cy = px(x, y)
        r = 7 + math.sqrt(boardings) / 20
        if name == "Central Hub":
            pulse = r + 7 + 5 * math.sin(t * math.pi * 2)
            d.ellipse([cx - pulse, cy - pulse, cx + pulse, cy + pulse], outline=hx(ACCENT) + (200,), width=3)
        fill = (255, 255, 255) if interchange else LINE_COLORS[line]
        d.ellipse([cx - r, cy - r, cx + r, cy + r], fill=fill, outline=(232, 248, 255), width=3)
        lx = cx - r - 6 - d.textlength(name, font=font(16, name == "Central Hub")) if x > 84 else cx + r + 6
        d.text((lx, cy - 10), name, font=font(16, name == "Central Hub"), fill=(217, 244, 255))
    # side cards
    cards = [("STATIONS · LINES · ZONES", "11 · 3 · 4"), ("BOARDINGS / DAY", "209,000"),
             ("ACCESSIBLE", "72.73%"), ("BEST COVERAGE", "Center 86.75")]
    for i, (lab, val) in enumerate(cards):
        y = 180 + i * 132
        d.rounded_rectangle([732, y, 1152, y + 112], 28, fill=(255, 255, 255, 18), outline=(63, 208, 255, 70))
        d.text((762, y + 16), lab, font=font(18, True), fill=hx(ACCENT))
        d.text((762, y + 46), val, font=font(36, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.35).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
