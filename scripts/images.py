#!/usr/bin/env python3
"""Draws the pictures in docs/images, each for a light and a dark page. Run it after a change here: scripts/images.py"""
import pathlib
from html import escape

OUT = pathlib.Path(__file__).resolve().parent.parent / "docs" / "images"
SANS = "-apple-system, 'Segoe UI', Roboto, Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"
THEMES = {
    "light": dict(bg="#FBF8F3", card="#FFFFFF", line="#DFD6CA", ink="#23201C", soft="#665D53", copper="#B0562B",
                  copper_bg="#F8E9DF", patina="#0A8068", patina_bg="#DFF0EB", plain="#B9AFA3"),
    "dark": dict(bg="#171B1A", card="#212726", line="#3B4542", ink="#F1EDE6", soft="#AEB5B0", copper="#CF7443",
                 copper_bg="#38271E", patina="#2BA88C", patina_bg="#17352E", plain="#66706C"),
}


class Picture:
    def __init__(self, name, width, height, title, text, colors, frame=True):
        self.name, self.c = name, colors
        self.parts = [f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" width="{width}" height="{height}" role="img">',
                      f"<title>{escape(title)}</title><desc>{escape(text)}</desc>"]
        if frame:
            self.box(0, 0, width, height, "bg", None, 18)

    def raw(self, svg):
        self.parts.append(svg)

    def box(self, x, y, w, h, fill="card", line="line", r=12):
        stroke = f' stroke="{self.c[line]}" stroke-width="1.5"' if line else ""
        self.raw(f'<rect x="{x}" y="{y}" width="{w}" height="{h}" rx="{r}" fill="{self.c[fill]}"{stroke}/>')

    def text(self, x, y, text, size=18, color="ink", weight=400, font=SANS, anchor="start"):
        for i, line in enumerate(text.split("\n")):
            self.raw(f'<text x="{x}" y="{y + i * size * 1.4:.0f}" font-family="{font}" font-size="{size}" font-weight="{weight}" '
                     f'fill="{self.c[color]}" text-anchor="{anchor}">{escape(line)}</text>')

    def arrow(self, path, color="soft"):
        ident = f"tip-{color}"
        self.raw(f'<defs><marker id="{ident}" viewBox="0 0 10 10" refX="8" refY="5" markerWidth="7" markerHeight="7" orient="auto">'
                 f'<path d="M1 1 9 5 1 9z" fill="{self.c[color]}"/></marker></defs>'
                 f'<path d="{path}" fill="none" stroke="{self.c[color]}" stroke-width="2" marker-end="url(#{ident})"/>')

    def mark(self, x, y, size):
        """An open ring that goes from copper to patina: the loop, with the next decision about to enter it."""
        s = size / 100
        self.raw(f'<defs><linearGradient id="age" x1="1" y1="0" x2="0" y2="1"><stop offset="0.1" stop-color="{self.c["copper"]}"/>'
                 f'<stop offset="0.75" stop-color="{self.c["patina"]}"/></linearGradient></defs><g transform="translate({x} {y}) scale({s})">'
                 f'<path d="M84.3 58.2 A35.3 35.3 0 1 1 58.2 15.7" fill="none" stroke="url(#age)" stroke-width="17" stroke-linecap="round"/>'
                 f'<circle cx="79" cy="26" r="9.5" fill="{self.c["copper"]}"/></g>')

    def save(self, suffix=""):
        (OUT / f"{self.name}{suffix}.svg").write_text("\n".join(self.parts) + "\n</svg>\n", encoding="utf-8", newline="\n")


def banner(c):
    p = Picture("banner", 880, 250, "OpenPatina", "Old decisions rust. Yours can grow a patina. Decision memory for AI coding agents.", c)
    p.mark(48, 48, 154)
    p.text(246, 112, "OpenPatina", 62, weight=700)
    p.text(248, 156, "Old decisions rust. Yours can grow a patina.", 24)
    p.text(248, 192, "Decision memory for AI coding agents, written in Rust", 18, "soft")
    return p


def why(c):
    p = Picture("why", 880, 508, "The same decision, stored in two ways",
                "A plain note is repeated after the world has changed, and jobs are lost. A decision with its condition is checked, "
                "found expired, and replaced.", c)
    for x, color, head, sub in ((30, "copper", "A plain note rusts", "It still sounds right"),
                                (455, "patina", "A decision with its condition", "It says when to stop believing it")):
        p.box(x, 28, 395, 66, f"{color}_bg", None)
        p.text(x + 20, 56, head, 21, weight=700)
        p.text(x + 20, 80, sub, 16, "soft")
        p.box(x, 112, 395, 158)
        p.text(x + 20, 140, "TODAY: ONE SERVER", 14, "soft", 700)
        p.text(x + 20, 168, "Keep the job queue in SQLite.", 18, weight=600)
        p.arrow(f"M{x + 197} 274 V300", "soft")
        p.box(x, 308, 395, 172, "card", color)
        p.text(x + 20, 336, "LATER: TWO SERVERS", 14, "soft", 700)
    p.text(50, 198, "Nothing else is written down.", 17, "soft")
    p.text(475, 198, "holds while: the app runs on one server\ncheck: cat deploy/hosts\ngives up: writes from other servers", 15, "soft", font=MONO)
    p.text(50, 364, "The next agent reads the note and\nbuilds on SQLite again.", 18)
    p.text(50, 430, "Jobs from the second server are lost.", 18, weight=700)
    p.text(475, 364, "The next agent checks, finds two\nservers, and decides again.", 18)
    p.text(475, 430, "The old decision is marked expired,\nwith the reason.", 18, weight=700)
    return p


def loop(c):
    p = Picture("loop", 880, 296, "The loop: ask, measure, act, record, report",
                "The agent asks before a choice, measures the conditions, acts, records a new choice, and later reports how it went. "
                "The next question shows that result.", c)
    steps = (("1  Ask", "before a choice", "recall ask", 0), ("2  Measure", "does it still hold?", "the agent", 1),
             ("3  Act", "note the effect", "recall used", 0), ("4  Decide", "a new choice", "recall decide", 0),
             ("5  Report", "worked or failed", "recall used", 0))
    for i, (name, what, who, own) in enumerate(steps):
        x = 26 + i * 168
        p.box(x, 28, 156, 132, "card", "copper" if own else "patina")
        p.text(x + 14, 60, name, 20, weight=700)
        p.text(x + 14, 88, what, 15, "soft")
        p.box(x + 12, 114, 132, 32, "copper_bg" if own else "patina_bg", None, 7)
        p.text(x + 78, 135, who, 15, font=SANS if own else MONO, anchor="middle")
    p.arrow("M776 164 V200 Q776 214 762 214 H118 Q104 214 104 200 V168", "patina")
    p.text(440, 248, "The next agent sees the result first.", 19, weight=600, anchor="middle")
    p.text(440, 274, "recall never measures by itself. Only the agent can look at the world.", 15, "soft", anchor="middle")
    return p


def outcome(c):
    rows = (("No memory", 16, 39), ("Folder of decision files", 34, 40), ("recall over MCP", 33, 39), ("recall as a hook", 39, 40))
    p = Picture("outcome", 880, 330, "Share of right answers, four models",
                "; ".join(f"{name}: {right} of {of}" for name, right, of in rows), c)
    p.text(30, 48, "Right answers out of about 40, four models together", 20, weight=700)
    p.text(30, 74, "Five made-up questions, two runs each. Small samples: read it as a hint.", 15, "soft")
    left, wide = 250, 520
    for share in (0, 50, 100):
        x = left + wide * share / 100
        p.raw(f'<path d="M{x} 98 V280" stroke="{c["line"]}" stroke-width="1"/>')
        p.text(x, 304, f"{share}%", 14, "soft", anchor="middle")
    for i, (name, right, of) in enumerate(rows):
        y, w = 110 + i * 43, wide * right / of
        p.text(left - 14, y + 17, name, 16, weight=700 if i == 3 else 400, anchor="end")
        p.raw(f'<path d="M{left} {y} h{w - 4:.1f} a4 4 0 0 1 4 4 v16 a4 4 0 0 1 -4 4 h-{w - 4:.1f}z" fill="{c["patina" if i == 3 else "plain"]}"/>')
        p.raw(f'<rect x="{left + w + 4:.1f}" y="{y}" width="76" height="24" fill="{c["bg"]}"/>')
        p.text(left + w + 10, y + 18, f"{right} of {of}", 16, weight=600)
    return p


OUT.mkdir(parents=True, exist_ok=True)
for theme, colors in THEMES.items():
    for draw in (banner, why, loop, outcome):
        draw(colors).save(f"-{theme}")
logo = Picture("logo", 256, 256, "OpenPatina", "An open ring that goes from copper to patina", THEMES["light"], frame=False)
logo.mark(0, 0, 256)
logo.save()
# For the link preview on GitHub, which takes a PNG of 1280 x 640 and only by hand in the settings.
card = Picture("social", 1280, 640, "OpenPatina", "Old decisions rust. Yours can grow a patina.", THEMES["dark"], frame=False)
card.raw(f'<rect width="1280" height="640" fill="{THEMES["dark"]["bg"]}"/>')
card.mark(90, 180, 280)
card.text(430, 300, "OpenPatina", 116, weight=700)
card.text(434, 368, "Old decisions rust. Yours can grow a patina.", 36)
card.text(434, 420, "Decision memory for AI coding agents", 28, "soft")
card.save()
