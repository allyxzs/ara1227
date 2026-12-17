#!/usr/bin/env python3
"""Generate print.png and demo.gif (PIL only, offline, deterministic).

Reflects the real UI: dark burnt-orange glass OEE panel, one big OEE dial,
three factor dials (availability/performance/quality) and stat cards.
"""
import math
import os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACCENT = (194, 65, 12)    # burnt orange #c2410c
ACCENT2 = (234, 88, 12)   # #ea580c
AMBER = (245, 158, 11)


def font(size, bold=False):
    p = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf" if bold
         else "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf")
    return ImageFont.truetype(p, size) if os.path.exists(p) else ImageFont.load_default()


def dial(d, cx, cy, r, frac, label, value, width=26):
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=(255, 255, 255, 45), width=width)
    d.arc([cx - r, cy - r, cx + r, cy + r], start=-90, end=-90 + 360 * frac,
          fill=ACCENT2 + (255,), width=width)
    d.text((cx, cy - 8), value, font=font(max(20, r // 3), True),
           fill=(255, 247, 237), anchor="mm")
    d.text((cx, cy + r + 26), label, font=font(19, True), fill=(254, 215, 170), anchor="mm")


def frame(t=0.0):
    W, H = 1200, 750
    img = Image.new("RGB", (W, H), (22, 10, 3))
    d = ImageDraw.Draw(img, "RGBA")
    for y in range(H):
        d.line([(0, y), (W, y)], fill=(22 + int(14 * y / H), 10 + int(6 * y / H), 3))
    d.ellipse([-220, -260, 380, 300], fill=ACCENT + (70,))
    d.ellipse([840, 430, 1400, 920], fill=ACCENT2 + (45,))
    d.rounded_rectangle([48, 34, 620, 92], 28, fill=(255, 255, 255, 18), outline=(255, 255, 255, 45))
    d.text((72, 48), "ARA 1227 · OEE Panel", font=font(27, True), fill=(255, 247, 237))
    for i, lab in enumerate(["EN", "PT", "ES"]):
        x = 928 + i * 72
        d.rounded_rectangle([x, 34, x + 60, 92], 28,
                            fill=ACCENT2 if i == 0 else (255, 255, 255, 20))
        d.text((x + 30, 63), lab, font=font(20, True),
               fill=(255, 247, 237) if i == 0 else (254, 215, 170), anchor="mm")
    d.text((52, 116), "Industrial Production Panel — Line B · Morning",
           font=font(30, True), fill=(255, 247, 237))
    # hero glass panel with big dial + factor dials
    d.rounded_rectangle([48, 172, 1152, 560], 32, fill=(255, 255, 255, 14),
                        outline=(255, 255, 255, 50), width=2)
    oee = 0.921 * (0.82 + 0.18 * t)
    dial(d, 250, 350, 128, oee, "OEE · WORLD CLASS", f"{oee * 100:.1f}%", 34)
    for i, (lab, v) in enumerate([("AVAILABILITY", 0.9625), ("PERFORMANCE", 0.9668),
                                  ("QUALITY", 0.9900)]):
        dial(d, 540 + i * 210, 330, 74, v * (0.85 + 0.15 * t), lab, f"{v * 100:.1f}%", 20)
    # target attainment bar
    d.text((470, 478), "TARGET 4,020 / 4,100 · 98.0%", font=font(21, True), fill=(254, 215, 170))
    d.rounded_rectangle([470, 512, 1090, 538], 13, fill=(255, 255, 255, 35))
    d.rounded_rectangle([470, 512, 470 + 620 * 0.98 * (0.8 + 0.2 * t), 538], 13, fill=AMBER)
    # bottom stat cards
    cards = [("MEAN OEE", "77.3%"), ("PRODUCED / TARGET", "25,160 / 29,000"),
             ("SCRAP", "877"), ("DOWNTIME", "247 min")]
    for i, (lab, val) in enumerate(cards):
        x = 48 + i * 282
        d.rounded_rectangle([x, 588, x + 264, 700], 26, fill=(255, 255, 255, 16),
                            outline=(255, 255, 255, 45))
        d.text((x + 24, 606), lab, font=font(18, True), fill=(253, 186, 116))
        d.text((x + 24, 636), val, font=font(34, True), fill=(255, 255, 255))
    return img


def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(0.4).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(i / 11) for i in range(12)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=140, loop=0)
    print("assets ok")


if __name__ == "__main__":
    main()
