# Zcenery marketing

Everything around the product: brand, poster, website, legal texts, community copy and the plan. Made with Claude (Anthropic's AI assistant) as an agent; the owner decides what is made and checks the results.

> **Status:** the website is live at [zcenery.nl](https://zcenery.nl); the launch itself has not been announced yet.
>
> Zcenery is made by **Bites & Bytes** together with a community. No foundation, no donations: Bites & Bytes pays for it, later through paid work. Mission: make light design accessible to more people. Every feature is free; the hardware is open for anyone to build and sell.

Since the restructure (D178) the website is in [`apps/web/site`](../../apps/web/site), the logos, poster and brand guidelines are in [`brand/`](../../brand), and this folder keeps the texts: copy and legal. Change the texts in `legal/`, never the pages made from them.

| Folder | What's inside |
|---|---|
| [`brand/`](../../brand) | [Brand guidelines](../../brand/guidelines.md). The logo files (mark, horizontal dark/light, mono white/black, wordmark), favicon and wing illustration live in [`website/assets/`](../../apps/web/site/assets) |
| [`poster/`](../../brand/poster) | HTML sources of the A2 poster and the social card, QR code to the site; `python3 apps/web/build.py render` writes the PNG, print-ready PDF and `og-image.png` into `website/assets/` |
| [`website/`](../../apps/web/site) | Static site: [`index.html`](../../apps/web/site/index.html) (mission, picture-based UI, the line-up (Build, edit a scene, Live), the library, build your own, roadmap, help build it, FAQ, follow-the-build sign-up, press kit) + licences, privacy policy, legal notice. [`library.html`](../../apps/web/site/library.html): the library to browse and download (read-only; sharing is in Zcenery Studio, D187), [`configurator.html`](../../apps/web/site/configurator.html). [`show-maker.html`](../../apps/web/site/show-maker.html) now only says the show maker moved into Studio (D187; the site's tests are in [`tests/`](../../apps/web/tests): `node --test apps/web/tests/*.test.mjs`). No cookies, no trackers |
| [`legal/`](legal) | [Licences](legal/licences.md), [Privacy Policy](legal/privacy-policy.md), [Legal Notice](legal/legal-notice.md), [Library rules](legal/library-rules.md) (draft) |
| [`copy/`](copy) | [Fact sheet](copy/product-sheet.md), [beta pack](copy/beta-pack.md) for the first testers (D172) |

## Decisions

From the owner (12 December 2026):

| # | Decision |
|---|---|
| B1 | **Made by Bites & Bytes, no foundation, no donations** (replaces "non-profit foundation, funded by donations"). Not a product that wants to earn a lot from its users; community and light designers first. |
| B2 | **Every feature free, no tiers.** Nothing locked behind a dongle, subscription or a brand of hardware. |
| B3 | **Hardware is sellable by anyone:** hardware designs under **CERN-OHL-S-2.0**; docs under **CC BY-SA 4.0**. The code is **Apache 2.0**, copyright Bites & Bytes. The Zcenery name and logo stay with Bites & Bytes. |
| B4 | **Why people choose Zcenery:** an interface with more pictures than text; works with gear you have (Enttec, Art-Net, sACN); build-your-own modular executors. |
| B5 | **Accessibility is core:** usable with keys, touch or keyboard only; for disabled light designers and quiet creatives. |
| B6 | **Bites & Bytes earns a living from paid work around Zcenery, not from its users.** It earns from events, official hardware, rental, support and training; the software stays free. |
| B7 | **Open about AI:** Zcenery is developed with Claude (Anthropic) using agentic AI, and will keep being developed that way. Stated on the website (FAQ, roadmap, footer), legal notice, launch texts, fact sheet and brand guidelines. The owner decides what gets built and checks the results; Claude merges a change only once its tests pass (owner, 19 Dec 2026: no approval of every pull request). |
| B8 | **Built to last through modularity:** repair or swap one module, reuse the laptop you own, print spare parts, add instead of replace; it also keeps the business going. Said with specific facts, never the bare word "sustainable" (EU green-claims rules since 27 Sept 2026). |
| B9 | **Founder's promise: community first, day job until it's ready.** The owner keeps his regular job; Zcenery never asks users for money. He goes full-time only when paid work can pay his living and it's better for Zcenery and for him. Said publicly on the website and in the launch texts. |

Proposed, still open:

| # | Proposal |
|---|---|
| P2 | Add "pictures before text" as a UI decision to [`docs/decisions.md`](../decisions.md) so the Step 2 prototype follows it. |
| P3 | Reference design uses an external CE-marked 12 V adapter instead of internal mains wiring (rows 14–15 of the components list), so builders never wire mains. |

## See the website

```bash
make site
```

Serves `apps/web/site/` on http://localhost:8080 and opens it (`bash apps/web/serve.sh` without make). It needs a small web server because the library talks to `server/`. With Node.js 22.6+ it runs `server/` (D76) for the library; without it the pages work as plain static files and the library says it is offline.

## Rebuild

After changing a legal text, the brand files or the poster:

```bash
pip install markdown qrcode
python3 apps/web/build.py
```

This makes the QR code, renders the poster and social card with Playwright, and turns `legal/*.md` into `apps/web/site/legal/*.html`. Run a single step with e.g. `python3 apps/web/build.py legal`.

To preview the site: open `apps/web/site/index.html` in a browser.
