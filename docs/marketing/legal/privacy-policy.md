---
title: Privacy Policy
updated: 24 December 2026
---

# Privacy Policy

*Last updated: 24 December 2026. This is a translation. The official text is the [Dutch version](../nl/legal/privacy.html); if they differ, the Dutch text applies.*

**The short version:** we only keep what you send us when you write to us, and what you choose to share in the library. We do not use tracking cookies, advertising pixels or analytics that follow you. **Zcenery OS itself collects nothing at all.**

## 1. Who is responsible

The controller of your personal data is **Bites & Bytes**, Weidehof 26, 1403 PL Bussum, the Netherlands. Contact for privacy questions: **privacy@zcenery.nl**.

## 2. What we collect, why, and on what legal basis

| When | Data | Why | Legal basis (GDPR) | How long we keep it |
|---|---|---|---|---|
| You **email us** | Your email address and what you send us | Answer you | Our legitimate interest in answering messages (Art. 6(1)(f)) | 2 years after our last message |
| You visit **zcenery.nl** | IP address and browser data in server logs | Keep the site secure and working | Legitimate interest (Art. 6(1)(f)) | 14 days |
| You **make a library account** | Your account name, the name on your files, a few words about you if you add them, the number of your Google account, scrambled (a hash), and scrambled sign-in tokens | Let you sign in, share files under your name and take them out again | Performing the service you ask for (Art. 6(1)(b)) | Until you close the account on your page (tokens: 90 days) |
| You **share a file in the library** | The file, and the name, note and tags you type with it | Show it to everyone in the library, so they can download it | Performing the service you ask for: sharing it is what you asked us to do (Art. 6(1)(b)) | Until you take it out, close your account, or ask us to |
| You **star a file** | That your account starred it, and when | Count the stars on the file, and show the files you starred on your public page (as on GitHub) | Performing the service you ask for (Art. 6(1)(b)) | Until you take the star back or close your account |
| You **order** on zcenery.nl (not open yet: we are still testing) | Your name, email address, phone number if you give it, delivery address, what you order and your payments (amount, status, the payment's number at Mollie: never your bank or card details) | Handle your order: deliver it, mail you about it, warranty and refunds | Performing the contract (Art. 6(1)(b)); keeping the records is a legal duty (Art. 6(1)(c)) | 7 years, as Dutch tax law requires |
| You **report a file** | That your account reported it | Hide files several people report, until we look | Legitimate interest: a safe library (Art. 6(1)(f)) | Until the file is taken out or shown again |

We never sell your data and we never use it for automated decision-making or profiling.

## 3. Zcenery OS and the console

Zcenery OS is still being built. It is designed to work fully offline:
- **no** account needed, and no request for personal data;
- **no** usage statistics, crash reports or any other data sent to us;
- **no** online update checks (updates come from a USB stick you plug in).

The console has **no online functions**: it never contacts us or anyone else. It uses the wired network only for lighting (Art-Net and sACN). A show from the [library](#library) reaches the console on a USB stick you copy it onto.

Logs and show files stay on your console or USB stick. If you send us a log for support, we only use it to help you.

Building a show happens in **Zcenery Studio** on your own computer (the website's show maker moved there). The files you open in it are read on your computer and are **never uploaded** to us or anyone else, unless you share a show or artist to the library yourself.

**Find fixtures online** in Studio goes straight from your computer to the services that keep the fixture files, not to us: GitHub, where the Open Fixture Library and the QLC+ fixture library keep their lists and files, and, only if you sign in there, **GDTF Share** (gdtf-share.com), with your own GDTF Share account. Your GDTF Share name and password are kept only on your computer, in Studio's data folder, until you sign out. Those services' own privacy policies apply to what they receive (your IP address and what you search for or download).

The **library** holds the shows, artists and scenes people chose to share: they are public, under the names of the accounts that look after them (they need not be real names). Its owners can add you to a file's team by your account name: your name then shows on that file, and you can leave the team again. You sign in with **Google**: we have no password of yours. An account is only a name you pick and the number of your Google account, kept as a hash. Google also sends us your email address, because it does not let a site ask for less: we **do not read, keep or log it**. No real name, no cookie of ours. Google learns that you sign in to Zcenery, and when; what it does with that is in [Google's own privacy policy](https://policies.google.com/privacy). Nothing goes to Google until you click Continue with Google. An account made before we used Google keeps its old password as a scrypt hash until you move it to Google; then the password is deleted. Zcenery Studio signs in through the same page in your browser. Signing in gives your browser a token that it keeps in its own storage (local storage, not a cookie) and sends with your requests; we keep only a hash of it, signing out forgets it, and it stops working after 90 days. On your own page you can take any of your files out, change the name on your files, or close the account: that removes the account, all your files and your stars at once (a file you look after with others stays with them, without your name). Signed in, you can star a file: the number of stars is public, and so is the list of files you starred, on your page (tap the star again to take it back). You can also report a file; when a few people report it, it is hidden until we look, and who reported it is never shown. To look after the library, our admins can look up accounts (name, page, files, stars, when it was made and last signed in, and on how many devices), but not passwords or who reported a file. What an admin does, such as hiding a file or closing an account, is noted for 90 days, with the file's name but without the name of your account. To stop sign-in guessing and sharing too often, the server counts tries per IP address for one minute, in memory only. Finding and downloading in the library sends nothing about you but what any page visit sends. A show file can hold names you typed in it (artists, songs): share only what may be public.
{: #library }

## 4. Cookies

zcenery.nl uses **no tracking cookies and no third-party analytics**. That is why you do not see a cookie banner. If we ever add a cookie that is not strictly necessary, we will ask you first.

We do count visits on our own server, without cookies: which pages are viewed, how many visitors there are per day and which site sent them. A visitor is a hash of the IP address and browser with a salt that changes every day and is never stored, so a visit can't be linked to you or to another day; the address itself is not kept. Bots are not counted. In the same way we count how often the site is used and how well it works (such as downloads, sign-ins, failed sign-ins and errors), without who did it. Only the totals are kept, for 90 days.

## 5. Who we share data with

Only with service providers that help us run the website and send email, under a data processing agreement:

| Provider | Role | Location |
|---|---|---|
| Hetzner Online GmbH | Website and library hosting: the servers that run zcenery.nl and keep the library's files and accounts | Nuremberg, Germany |
| Cloudflare, Inc. | DNS for zcenery.nl, and the backup copies of the library (files and accounts) and of orders, kept 90 days | Backups stored in Western Europe; Cloudflare is a US company |
| Migadu-Mail GmbH | Our mailboxes: when you email us, your message and our reply | Switzerland (EU adequacy decision) |
| Atlassian (Jira Service Management, Confluence) | Our helpdesk: an email to info@, privacy@ or abuse@zcenery.nl becomes a support ticket there, with your email address, name and message; so does a library file that gets reported, with only the file's name, a link to it and what our check found; the help portal and its articles also run there | Atlassian is an Australian company; data may be processed outside the EEA, under the EU Standard Contractual Clauses |
| Mollie B.V. | Payments for orders (not open yet): it gets the amount, the order number and what you enter on its payment page; Mollie handles your bank or card details itself, we never see them | Amsterdam, the Netherlands |
| PostNL | Shipping orders (not open yet): your name and delivery address | The Netherlands |

**Google** (Google Ireland Limited) is not in this list because it does not work for us: when you sign in with Google, it handles your data for itself, under its own privacy policy. We send it nothing about what you do here.

If a provider is outside the European Economic Area, we only use it with an adequacy decision or the EU Standard Contractual Clauses.

## 6. Your rights

You have the right to access, correct, delete, restrict or port your data, to object to processing based on legitimate interest. Email **privacy@zcenery.nl**; we answer within one month.

You may also complain to a data protection authority, for example the Dutch Autoriteit Persoonsgegevens (autoriteitpersoonsgegevens.nl) or the authority where you live.

## 7. Security

We use HTTPS everywhere, keep the number of people with access to personal data to a minimum, and use two-factor authentication on every account that holds it.

## 8. Children

Zcenery is not aimed at children under 16. We do not knowingly collect their data.

## 9. Changes

When we change this policy we update the date at the top. If a change matters to you (for example a new kind of data), we say so on the home page.
