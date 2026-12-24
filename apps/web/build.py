#!/usr/bin/env python3
"""Build the Zcenery marketing site.

1. Makes the "follow the build" QR code for the poster.
2. Renders the poster (PNG, PDF) and social card with Playwright (node render.js).
   They go straight into site/assets/, the one place the logos and renders live.
3. Turns docs/marketing/legal/*.md into site/legal/*.html, and legal/nl/*.md into site/nl/legal/*.html (D191).
4. Makes site/nl/index.html, the Dutch home page, with nl_index.py (step "nl").
5. Turns docs/marketing/pages/*.md into site/*.html, and pages/nl/*.md into site/nl/*.html: the
   getting-started page (D202) and the weekly What's new page (D222). In them, {up} is the way up to the site's root (for pictures).
   Every page gets a description (front matter `description:`, else its first paragraph), its full
   address, both language versions and link-preview tags, so search engines and chat apps show it well.
6. Writes site/sitemap.xml with every public page (step "sitemap"); site/robots.txt points to it.

Needs: pip install -r apps/web/requirements.txt (markdown, qrcode; the tests need them too) ; Node with Playwright.
Run from anywhere: python3 apps/web/build.py
"""
import html, re, subprocess, sys
from pathlib import Path

import markdown
import qrcode
import qrcode.image.svg

ROOT = Path(__file__).resolve().parent
SITE = ROOT / "site"
REPO = ROOT.parent.parent
BRAND = REPO / "brand"
LEGAL_DIR = REPO / "docs" / "marketing" / "legal"
PAGES_DIR = REPO / "docs" / "marketing" / "pages"
# Read and write UTF-8 with LF line endings on every OS (Windows would use cp1252 and CRLF).
UTF8 = {"encoding": "utf-8", "newline": "\n"}
PAGES = {"start.md": "start.html", "whats-new.md": "whats-new.html", "features.md": "features.html", "help.md": "help.html", "showcase.md": "showcase.html"}
WAITLIST_URL = "https://zcenery.nl/"  # the poster's QR code (the Follow the build section is gone)

# Legal source file -> published page name (links inside the .md files use the page names).
LEGAL = {
    "privacy-policy.md": "privacy.html",
    "licences.md": "licences.html",
    "legal-notice.md": "legal-notice.html",
    "library-rules.md": "library-rules.html",
}
# Legal pages that are built but not in the footer yet: the terms of sale, linked only from the order pages
# while ordering is switched off on the live site.
LEGAL_UNLISTED = {"terms-of-sale.md": "terms.html"}

SITE_URL = "https://zcenery.nl"
# Hand-written pages that search engines should find (no Dutch version yet). Shop pages, the visitor
# count and the old show maker address carry noindex and stay out of the sitemap.
EXTRA_SITEMAP = ["configurator.html", "library.html"]

TEMPLATE = """<!doctype html>
<html lang="{lang}">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{title} · Zcenery</title>
{seo}
<meta name="theme-color" content="#0A0D14">
<link rel="icon" href="{up}assets/favicon.svg" type="image/svg+xml">
<link rel="apple-touch-icon" href="{up}assets/apple-touch-icon.png">
<link rel="stylesheet" href="{up}fonts.css">
<link rel="stylesheet" href="{up}styles.css">
</head>
<body>
<header class="site-header"><div class="wrap">
  <a class="logo" href="{home}" aria-label="Zcenery home"><img src="{up}assets/logo-horizontal-dark.svg" alt="Zcenery" width="190" height="34"></a>
  <button class="menu-toggle" aria-expanded="false" aria-controls="nav">Menu</button>
  <nav class="nav" id="nav" aria-label="{navlabel}">
    {nav}
    <a class="lang" href="{other}" hreflang="{olang}" lang="{olang}">{olabel}</a>
    <a class="btn btn-primary dl-studio" href="https://github.com/ta100rik/zcenery-releases/releases/latest/download/zcenery-studio-setup.exe" data-more="{home}#download">{follow}</a>
  </nav>
</div></header>
<main class="legal"><div class="wrap">
<a class="back" href="{home}">{back}</a>
{body}
</div></main>
<footer><div class="wrap"><div class="led-line"></div>
<p>{links} · <a href="https://github.com/ta100rik/Zcenery">GitHub</a></p>
<p>{foot}</p>
</div></footer>
<script src="{up}main.js" defer></script>
</body>
</html>
"""


def url(path):
    """The full address of a page; index.html pages end in /."""
    return f"{SITE_URL}/{path[:-len('index.html')] if path.endswith('index.html') else path}"


def describe(text, body_html):
    """The page's description: its front matter `description:`, else its first paragraph, cut at ~155 characters."""
    m = re.search(r"^description:\s*(.+)$", text, re.M)
    if m:
        return m.group(1).strip()
    p = re.search(r"<p>(.*?)</p>", body_html, re.S)
    words = re.sub(r"<[^>]+>", "", p.group(1) if p else "").split()
    out = ""
    for w in words:
        if len(out) + len(w) > 150:
            return out.rstrip(".,;:") + "…"
        out += (" " if out else "") + w
    return out


def seo(lang, title, description, en_path, nl_path):
    """Description, canonical address, language versions and link-preview tags for one page."""
    here = en_path if lang == "en" else nl_path
    d = html.escape(description, quote=True)
    t = html.escape(f"{title} · Zcenery", quote=True)
    return "\n".join([
        f'<meta name="description" content="{d}">',
        f'<link rel="canonical" href="{url(here)}">',
        f'<link rel="alternate" hreflang="en" href="{url(en_path)}">',
        f'<link rel="alternate" hreflang="nl" href="{url(nl_path)}">',
        f'<link rel="alternate" hreflang="x-default" href="{url(en_path)}">',
        f'<meta property="og:title" content="{t}">',
        f'<meta property="og:description" content="{d}">',
        f'<meta property="og:url" content="{url(here)}">',
        f'<meta property="og:image" content="{SITE_URL}/assets/og-image.png">',
        '<meta property="og:type" content="website">',
        '<meta property="og:site_name" content="Zcenery">',
        f'<meta property="og:locale" content="{"nl_NL" if lang == "nl" else "en_GB"}">',
        '<meta name="twitter:card" content="summary_large_image">',
    ])


def build_sitemap():
    """sitemap.xml: every public page, with its other language. robots.txt points here."""
    pairs = [("index.html", "nl/index.html")]
    pairs += [(p, "nl/" + p) for p in PAGES.values()]
    pairs += [("legal/" + p, "nl/legal/" + p) for p in LEGAL.values()]
    rows = []
    for en, nl in pairs:
        alt = "".join(f'\n    <xhtml:link rel="alternate" hreflang="{h}" href="{url(p)}"/>'
                      for h, p in (("en", en), ("nl", nl), ("x-default", en)))
        rows += [f"  <url>\n    <loc>{url(p)}</loc>{alt}\n  </url>" for p in (en, nl)]
    rows += [f"  <url>\n    <loc>{url(p)}</loc>\n  </url>" for p in EXTRA_SITEMAP]
    (SITE / "sitemap.xml").write_text(
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">\n'
        + "\n".join(rows) + "\n</urlset>\n", **UTF8)


def make_qr():
    img = qrcode.make(WAITLIST_URL, image_factory=qrcode.image.svg.SvgPathImage, border=0,
                      error_correction=qrcode.constants.ERROR_CORRECT_M)
    img.save(str(BRAND / "poster" / "qr-waitlist.svg"))


def render():
    subprocess.run(["node", str(BRAND / "render.js")], check=True)


LANGS = {
    "en": dict(src=LEGAL_DIR, out=SITE / "legal", up="../", home="../index.html", olang="nl", olabel="NL",
               other="../nl/legal/{page}", follow="Download Studio", back="← Back to zcenery.nl",
               foot="© 2026 Bites &amp; Bytes. Community-built. No cookies, no trackers."),
    "nl": dict(src=LEGAL_DIR / "nl", out=SITE / "nl" / "legal", up="../../", home="../index.html", olang="en", olabel="EN",
               other="../../legal/{page}", follow="Download Studio", back="← Terug naar zcenery.nl",
               foot="© 2026 Bites &amp; Bytes. Gebouwd met een community. Geen cookies, geen trackers."),
}


def build_legal():
    for lang, L in LANGS.items():
        L["out"].mkdir(parents=True, exist_ok=True)
        titles = {}
        for src in {**LEGAL, **LEGAL_UNLISTED}:
            m = re.search(r"^title:\s*(.+)$", (L["src"] / src).read_text(encoding="utf-8"), re.M)
            titles[src] = m.group(1).strip()
        links = " · ".join(f'<a href="{page}">{titles[src]}</a>' for src, page in LEGAL.items())
        for src, page in {**LEGAL, **LEGAL_UNLISTED}.items():
            raw = text = (L["src"] / src).read_text(encoding="utf-8")
            text = re.sub(r"\A---\n.*?\n---\n", "", text, flags=re.S)  # drop front matter
            body = markdown.markdown(text, extensions=["tables", "attr_list"])
            hidden = src in LEGAL_UNLISTED
            about = (f"{titles[src]} van Zcenery en zcenery.nl, door Bites &amp; Bytes." if lang == "nl"
                     else f"{titles[src]} of Zcenery and zcenery.nl, by Bites &amp; Bytes.")
            meta = seo(lang, titles[src], html.unescape(about), "legal/" + page, "nl/legal/" + page)
            if hidden:
                meta = '<meta name="robots" content="noindex">\n' + meta
            (L["out"] / page).write_text(TEMPLATE.format(
                seo=meta, lang=lang, title=titles[src], body=body, links=links, up=L["up"], home=L["home"], olang=L["olang"],
                olabel=L["olabel"], other=L["other"].format(page=page), follow=L["follow"], back=L["back"], foot=L["foot"],
                nav=nav(lang, L["home"], L["up"]), navlabel="Hoofdmenu" if lang == "nl" else "Main"), **UTF8)


NAV = {
    "en": [("index.html#products", "Studio &amp; Live"), ("features.html", "Features"), ("{up}library.html", "Library"),
           ("help.html", "Help"), ("index.html#download", "Download")],
    "nl": [("index.html#products", "Studio &amp; Live"), ("features.html", "Functies"), ("{up}library.html", "Bibliotheek"),
           ("help.html", "Hulp"), ("index.html#download", "Download")],
}


def nav(lang, home, up):
    """The site's top bar links (same 5 as the home page), from a page whose language home is `home`."""
    root = home[: -len("index.html")]
    return "\n    ".join(f'<a href="{(h.format(up=up) if h.startswith("{up}") else root + h)}">{t}</a>' for h, t in NAV[lang])


def build_pages():
    for lang, L in LANGS.items():
        up = "../" if lang == "nl" else ""
        src_dir, out = (PAGES_DIR / "nl", SITE / "nl") if lang == "nl" else (PAGES_DIR, SITE)
        titles = {s: re.search(r"^title:\s*(.+)$", (L["src"] / s).read_text(encoding="utf-8"), re.M).group(1).strip() for s in LEGAL}
        links = " · ".join(f'<a href="legal/{page}">{titles[s]}</a>' for s, page in LEGAL.items())
        for src, page in PAGES.items():
            raw = text = (src_dir / src).read_text(encoding="utf-8")
            title = re.search(r"^title:\s*(.+)$", text, re.M).group(1).strip()
            text = re.sub(r"\A---\n.*?\n---\n", "", text, flags=re.S).replace("{up}", up)
            body = markdown.markdown(text, extensions=["tables", "attr_list", "md_in_html"])
            (out / page).write_text(TEMPLATE.format(
                seo=seo(lang, title, describe(raw, body), page, "nl/" + page), lang=lang, title=title, body=body, links=links, up=up, home="index.html", olang=L["olang"],
                olabel=L["olabel"], other=("nl/" if lang == "en" else "../") + page, follow=L["follow"],
                back=L["back"], foot=L["foot"], nav=nav(lang, "index.html", up), navlabel="Hoofdmenu" if lang == "nl" else "Main"), **UTF8)


def build_nl():
    import nl_index
    nl_index.build()

if __name__ == "__main__":
    steps = sys.argv[1:] or ["qr", "render", "legal", "nl", "pages", "sitemap"]
    if "qr" in steps: make_qr()
    if "render" in steps: render()
    if "legal" in steps: build_legal()
    if "nl" in steps: build_nl()
    if "pages" in steps: build_pages()
    if "sitemap" in steps: build_sitemap()
    print("Built:", ", ".join(steps))
