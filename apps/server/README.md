# Zcenery website server

Serves `apps/web/site` and the library. The log only has time, path and status.

## The library (D145) and its accounts (D148)

`/api/library` keeps the shows (`.zhow`), artists (`.zinger`) and scenes (`.zcene`) people share, for
`library.html` and Studio. The examples in `data/examples/` (and their artists and
first scenes) are in it from the start and can't be removed. Sharing takes an account; lighting
designers publish under their name and have their own page (`library.html?by=<name>`).

| Call | Does |
|---|---|
| `GET /api/library?q=&kind=&sort=new\|trending\|stars\|pulls\|name&by=&starred=&id=&forks=` | the cards (trending: stars of the last 30 days; `id` = one card, `forks` = the files built on one) (name, who, note, tags, counts, stars, downloads); `by` = one account's files, `starred` = the files it starred |
| `GET /api/library/<id>` · `?download` · `?file` | a card · the file as a download (counted; a show gets `by`, the name on its card, and `from`, its id: D151, D152) · the file |
| `POST /api/library` (signed in; form: `file`, `name`, `note`, `tags`, `changes`, `id`) | shares a file (JSON, at most 2 MB, a real Zcenery file, not shared before); answers its card. Shared again under the same name and kind, it is a new version of the same card (`updated`, `version`, `changes` from the form), keeping link, downloads and stars (D151, D152). A show whose `from` is another account's file is a fork: `fork` names it, and the original counts `forks`. With `id`, one of its owners edits that file: a new version, its kind kept (D153) |
| `POST /api/library/<id>/team` (an owner; JSON `add` or `remove`, an account name) | changes who looks after it: at most 10 owners, always one; answers `{ owners, team }` (D153) |
| `DELETE /api/library/<id>` (one of its owners or an admin) | takes it out again |
| `POST /api/library/<id>/star` (signed in) | stars it, or takes the star back, like GitHub; answers `{ starred, stars }` (D150) |
| `POST /api/library/<id>/report` (signed in) | reports it, once per account; at 3 reports it is hidden for everyone but its owner and the admins |
| `GET /api/library?hidden` · `POST /api/library/<id>/restore` (admins) | what is hidden · show it again and forget its reports |
| `GET /api/sign-in/google?c=&to=library\|admin` · `/google/back` | sends the browser to Google · and back to the page with a ticket (`#sso=`); `c` is the SHA-256 of a secret the page keeps |
| `POST /api/sign-in` (JSON `ticket`, `secret`) | signs in: `{ user, token }`. Someone new gets 202 and sends the same again with `name` and `display`, or with `link`, `name` and `password` to move an account from before |
| `POST /api/sign-in/studio` (signed in; `c`) · `/studio/token` (`ticket`, `secret`) | a ticket for Studio on this computer · Studio trades it for its own sign-in |
| `POST /api/account/signup` · `/login` (JSON `name`, `password`, `display`) | only while Google is off: a new account · sign in |
| `GET` · `PATCH` (`display`, `bio`) · `DELETE` (`password`) `/api/account` | your account, with the ids you starred · change its name on your files and the few words about you · close it with all your files |
| `POST /api/account/logout` · `GET /api/account/<name>` | sign out · anyone's public page (name, bio, number of files, of stars given and of stars on their files) |

**Single sign-on** (`src/sso.ts`, explained step by step at its top): everyone, admins too, signs in with Google. It is
on when `GOOGLE_CLIENT_ID` and `GOOGLE_CLIENT_SECRET` are set (`infra/sso-secret.sh`; `SITE_URL` is where Google sends
people back to). Of what Google sends, only a hash of the account's number is kept: never the email address. Closing an
account needs a sign-in of less than 15 minutes ago. Someone lost their Google account? `src/unlock.ts <name>` gives a
one-time password to link another one with. Without the two settings, accounts work with a name and a password (handy
when trying the site on your own computer).

Signed-in calls send `Authorization: Bearer <token>`: no cookies. An account is a name (3–24 of
`a-z 0-9 - _`) and a Google account; an old password is kept as a scrypt hash with its own salt until the account moves to Google,
tokens only as SHA-256 hashes, valid 90 days. Admins are the account names in `ADMINS`
(comma-separated). Ten sign-in tries and ten reports a minute per address, ten shares a minute per account. Each file
and each account is one JSON file in `LIBRARY_DIR` (accounts in `users/`; default
`apps/server/library/`, git-ignored; in Docker `/data/library`, a volume). The checks and the composing
are in `apps/web/site/library-core.mjs`, shared with the website.

**The admin screen** (`admin.html`, `src/admin.ts`, `src/monitor.ts`): one place to look up every file (also the
words inside it), account and order, and to see visitors, what happened and how the server does. Every
`/api/admin/…` address answers only admins. It never gives out password hashes, sign-in tokens, order keys or who
reported a file.

| Call | Does |
|---|---|
| `GET /api/admin/overview?days=` · `/server` · `/activity` · `/search?q=` | what needs an admin, totals and numbers per day · requests, errors, speed, memory, disk · what happened · one search over everything |
| `GET /api/admin/files?q=&show=shared\|reported\|hidden\|examples&inside` · `/accounts?q=` · `/orders?q=` | the lists (`inside` also reads the files); `/files/<id>` and `/accounts/<name>` give one |
| `POST /api/admin/files/<id>/hide` (`reason`) | hides a file at once; its owners see the reason |
| `POST /api/admin/accounts/<name>/signout` · `/close` (`password`: the name of the account being closed) | signs it out everywhere · deletes it with its files, never an admin's |

Totals per day (`monitor.json`) and what admins did (`admin-log.json`) are kept 90 days, without the names of
accounts looked after; everything else is in memory. `VERSION` (a build argument) is the commit it shows.

**Moderation** (`src/moderate.ts`): when a file has three reports it is hidden, and plain code (no AI
service) searches its card and the text inside it for phone numbers, email addresses, web links and the
words in `src/hate-words.txt`. What it found is written on the card, for the file's owners and the
admins: **remove** (a hateful word in what the sharer typed) or **unsure** (anything else, also when
nothing was found). The file stays hidden either way until an admin presses Show again or takes it out:
code can't see whether a file was copied without permission. Files still waiting are checked when the
server starts. A file's first report and its hiding each send one mail to info@ (`src/mail.ts`, `REPORTS_TO` for another
address) with its name, the result and a link; that needs `SMTP_USER` and `SMTP_PASS`.

```bash
npm ci            # once
npm start         # http://127.0.0.1:8080 (PORT=…, HOST=…)
npm run check     # types (tsc, no build: Node runs the .ts files itself)
npm test
# ofl.json is made by the console's catalogue maker (one file for the console and Studio):
# cargo run -p lc-model --example ofl_index -- /path/to/ofl apps/web/site/assets/ofl.json
```

`make site` in the repository root runs this when Node.js 22.6 or newer is installed. In Docker:
`docker build -t zcenery-site -f apps/server/Dockerfile .` then `docker run -p 8080:8080 -v zcenery-library:/data/library zcenery-site`.
