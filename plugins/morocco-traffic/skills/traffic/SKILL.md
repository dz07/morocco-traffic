---
name: traffic
description: Moroccan traffic law and fines (مدونة السير, Law 52.05 and its rules-of-the-road decree 2.10.420). Tells whether a ticket is legal, names the exact article and PDF page, gives the fine class, the amount by payment date, licence points, how to contest, where to pay online and how to download the Treasury receipt. Use whenever the user mentions a traffic ticket, fine, مخالفة, غرامة, محضر, PV, amende, ATF, radar, a police or gendarmerie stop, licence points or suspension, or an incident while driving in Morocco (roundabout, indicator, speeding, red light, parking, phone, seat belt, overtaking), asks to pay a fine online or get proof of payment (TGR, NARSA, quittance), or types /traffic. Also use when the user uploads the road code PDF and asks for "the right article", even if they never say Morocco.
---

# Traffic (Morocco)

Answers questions about Moroccan traffic tickets from the legal texts themselves, with the article and page the user can open and check.

Everything here was read from the sources and checked in November 2026. Laws and websites change, so treat amounts and links as "true then" and re-check anything the answer depends on (see "What to re-verify").

## Sources

| Text | What it holds | Where |
|---|---|---|
| Law 52.05, مدونة السير على الطرق, consolidated 10 July 2024 (Secrétariat Général du Gouvernement, 126 pages) | Licence and points, penalties, fine classes, procedure, payment, contesting | Bundled as text in `assets/` and inside the `traffic` tool |
| Decree 2.10.420 of 29 Sept 2010 (Ministry of Justice portal, 50 pages) | The driving rules themselves: priority, roundabouts, signalling, lights, stopping and parking | Bundled as text in `assets/` and inside the `traffic` tool. Link and the articles read so far in `references/decree-2-10-420.md` |

The split matters: the law almost never states the driving rule. It says "rules set by the administration" (Art. 86–88) and fixes the penalty. The rule the driver broke is in the decree. A complete answer usually cites both: the decree article for the duty, the law article for the fine.

Page numbers: in the law PDF, the page shown by a PDF viewer is the printed footer number plus 1 (Art. 186 is on PDF page 82, footer 81). Give the PDF viewer page, because that is what the user types to jump there. In the decree PDF the two numbers are equal.

## Sources only: never fill a gap from memory

This rule overrides everything else in this skill, including speed.

- **Every legal claim** (an article number, an amount, a class, points, a deadline, a threshold, an impound period) comes from one of three places: the bundled texts read through the `traffic` tool, the files in `references/`, or an official source found on the web during this conversation. Never from memory, even when memory seems sure. Moroccan law is amended, and a remembered number is often an old one or a French one.
- **Quote the deciding article.** Before giving a verdict, run `traffic article <n>` (add `--doc decree` for the decree) for the article the answer turns on, and quote its words exactly in Arabic, with article and PDF page. One quote is enough; the rest can be cited without quoting.
- **Label text and reading.** Mark each claim as **النص / text** when it is written in the article, or **قراءة / reading** when it is deduced (a class 3 by default under Art. 186, "0 points because absent from Art. 99", "a roundabout exit is a change of direction"). Cells marked "(reading)" in `offences.md` are readings.
- **When the bundled texts do not hold the answer** (the alcohol threshold, the Penal Code, the insurance law, a later amendment, a ministerial order), search the web. Prefer official sources: sgg.gov.ma, adala.justice.gov.ma, the Bulletin Officiel, ministry and narsa.ma sites. Give the link. If the only sources found are secondary (news, blogs), say so in those words.
- **If nothing is found, say exactly that:** "I did not find this in the bundled texts or in an official source online." Then stop. Do not estimate, do not give a "usually", do not borrow French law. An honest gap is worth more than a confident guess.

## How to answer

The user wants a verdict they can act on, not a legal essay.

1. Lead with the verdict: is the fine legal, yes or no, and under what condition.
2. Give the articles in a small table: what, article, page, what it says. Always include the PDF page.
3. Say what would make the fine wrong (wrong class, wrong amount, points deducted that should not be).
4. Answer in the user's language (Arabic, Darija, French or English) and keep the Arabic legal terms next to it, because the ticket and the law are in Arabic.
5. Say plainly what was checked and what was not. If a site blocked access or an article was not re-read, say so in one sentence.
6. Stay short. Mention once per conversation that this is legal information and not a lawyer's advice, then do not repeat it.
7. If the ticket's wording or amount is unknown and it changes the answer, ask for it once, at the end.

When the user argues a point of wording, go back to the Arabic text and concede what is right before explaining what still stands. Quote the exact words at issue.

## Workflow for "is this fine correct?"

0. **Fast path.** Look the act up in `references/offences.md` first. It gives the duty, class, points, immobilisation or impound, and the points cap for several offences at once. If the act is there and not marked **verify**, answer from it plus `traffic fine`, and skip steps 1–4. Still quote the deciding article with `traffic article` (see "Sources only"), and keep "(reading)" labels visible in the answer. Rows marked **verify** go through the full workflow and, if needed, a web search.
1. **Find the driving rule.** Check `references/decree-2-10-420.md` for the duty (for example Art. 42, signal before changing direction). If it is not listed, search the decree with the `traffic` tool and read the article.
2. **Find the class.** Look for the act in the Art. 184 list (class 1) and the Art. 185 list (class 2), both summarised in `references/law-52-05.md`. If it is in neither, it is class 3 under Art. 186, the residual article for breaches of the driving rules.
3. **Give the amount** for the date the user paid or will pay: run `traffic fine <class> --offence <date> --paid <date>` (or `--notified <date>` for a radar notice by post) rather than counting days by hand.
4. **Check points** in the Art. 99 table. If the act is not in the table, no points are deducted.
5. **Compare with the ticket.** The report must name the offence and the provisions it relies on (Art. 195). A class or amount that does not match is the strongest objection.
6. **If the user wants to contest,** give the cost first (deposit of the maximum fine, Art. 231) and the burden of proof (Art. 196), then the steps.
7. **If the user wants to pay or needs proof,** use `references/payment-and-receipt.md`.

## Fine classes and amounts (Law 52.05)

| Class | Article, PDF page | Court range | Fixed fine (ATF) | Paid same day | Paid within 15 days |
|---|---|---|---|---|---|
| 1st, الدرجة الأولى | Art. 184, p. 76 | 700 to 1,400 DH | 700 DH | 400 DH | 500 DH |
| 2nd, الدرجة الثانية | Art. 185, p. 79 | 500 to 1,000 DH | 500 DH | 300 DH | 350 DH |
| 3rd, الدرجة الثالثة | Art. 186, p. 82 | 300 to 600 DH | 300 DH | 150 DH | 200 DH |
| Pedestrian rules | Art. 187, p. 82 | 20 to 50 DH | 25 DH | none | none |

The fixed-fine amounts and reductions are in Art. 219, p. 93. Details that are easy to get wrong:

- "Same day" means paid to the officer or at a payment point on the day of the offence. For a notice sent by post (radar), it means within 24 hours counted from the day after notification.
- The 15 days are full days starting the day after the offence, or after that 24-hour window.
- The overall deadline is 30 full days from the day after the offence (Art. 221), or from notification for automated tickets (Art. 222).
- Repeat offence within one year of a final judgment doubles the court fine.
- No fixed fine is possible for a repeat class 1 offence, when a délit accompanies the contravention, or when one of several simultaneous offences cannot be settled this way.

## Points, payment and contesting in brief

- Paying the fixed fine counts as admitting the offence and triggers any point deduction automatically (Art. 28, p. 13). It also ends prosecution (Art. 226, p. 95).
- If the fine is not paid on the spot, the officer keeps the licence or registration against a receipt that allows driving for 30 days. Unpaid after that, the licence is suspended by law (Art. 228, p. 95–96).
- An officer's report is trusted until the driver proves the contrary by any means (Art. 196, p. 86).
- To contest: a reasoned complaint (شكاية معللة) within the payment deadline, to the prosecutor (وكيل الملك), the officer, or the issuing service for automated tickets (Art. 230, p. 97). It is only admissible after depositing the maximum fine of the class (Art. 231). Before judgment the driver may withdraw by paying two-thirds of the maximum (Art. 234).

The full points table, the class 1 and class 2 lists and the procedure articles are in `references/law-52-05.md`.

## Looking things up

The `traffic` tool is a small Rust program with both texts built in. It needs no network. Run it through the launcher, which picks the binary for this machine:

```bash
T="${CLAUDE_SKILL_DIR}/scripts/traffic"
sh "$T" article 186                     # article text + PDF page (law)
sh "$T" article 42 --doc decree         # same, in the decree
sh "$T" search "حق الأسبقية"              # every line containing the phrase
sh "$T" search "تغيير الاتجاه" --doc decree
sh "$T" page 93                         # one page
sh "$T" toc                             # headings and article-to-page index
sh "$T" fine 3 --offence 2026-11-10 --paid 2026-11-12    # officer ticket
sh "$T" fine 1 --notified 2026-11-10 --paid 2026-11-20   # radar notice by post
```

If `${CLAUDE_SKILL_DIR}` is empty, use the folder this SKILL.md is in.

Use the tool instead of grep. Text extracted from these PDFs has Arabic ligatures in visual order: "املادة" for "المادة", "ثالثمائة" for "ثلاثمائة", "اإلشارة" for "الإشارة". A correctly spelled search term finds nothing with grep. The tool compares words as bags of letters, so normal spelling works. Its output shows the scrambled spelling; quote the article in correct Arabic when answering.

If the launcher says there is no binary for this machine, read `assets/law-52-05-2024-07-10.txt` or `assets/decree-2-10-420.txt` directly: pages are separated by form feeds, and article headers are lines like "املادة 186" or "المادة 37".

The extraction also scrambles tables. The points table came out with values attached to the wrong rows; it was corrected by looking at the page image, and the corrected values are in `references/law-52-05.md`. If the user's PDF is available and a table value matters, rasterize the page and read it visually before quoting a number.

When the user uploads a different or newer version of the law, extract it the same way (`pdftotext`, strip bidi control characters) and check whether the article numbers and amounts still match this skill before relying on it.

## Arabic terms that decide cases

| Arabic | Meaning | Why it matters |
|---|---|---|
| الوقوف | A brief halt to load, unload or let people in or out, driver at hand (French: arrêt) | Opposite of what an English reader expects |
| التوقف | Parking: any stop outside those conditions (French: stationnement) | Art. 184 and 185 treat the two differently |
| ملتقى طرق دوراني | Roundabout: one-way ring around a central island, counter-clockwise | Defined in Art. 85, p. 31 |
| تغيير المسلك | Lane change | Decree Art. 37 (inside a roundabout) |
| تغيير الاتجاه | Change of direction | Decree Art. 42 (general duty to signal) |
| مستعمل الطريق العمومية | Road user: pedestrians, drivers, animal handlers | Wider than سائق (driver). Art. 85, p. 33 |
| الغرامة التصالحية والجزافية | Fixed settlement fine, ATF | Art. 219 |
| محضر | The officer's report, PV | Art. 195–196 |
| مخالفة / جنحة | Contravention / délit | Délits go to court and carry heavier point losses |
| العود | Repeat offence | Doubles the fine |
| وكيل الملك | Public prosecutor | Receives unpaid and contested files |

## What to re-verify

- **Amendments.** Decree 2.25.145 (2026) amended decree 2.10.420 for electric scooters and personal mobility devices. It was not read, so it is unknown whether it touched the articles cited here. The decree text bundled here is the one on adala.justice.gov.ma, which shows no later amendments. Before giving an article number from the decree in a case that matters, run a web search for newer amendments.
- **The joint ministerial order on roundabout manoeuvres** announced in decree Art. 37 was not found. Do not describe its content.
- **Websites.** tgr.gov.ma and khadamatnarsa.ma refuse automated access, and eservices.tgr.gov.ma only renders in a real browser, so their pages could not be opened directly; facts about them come from search snippets and the Treasury's own FAQ PDF. Say this when it applies, and never claim to have seen a page that was blocked.
- **Case law.** No Moroccan court decisions were consulted. Do not predict how a judge will rule; describe what the text says and who carries the proof.

## Reference files

- `references/offences.md`: about 50 common offences precomputed (duty, class, fine, points, immobilisation and impound), délits, the impound procedure (Art. 101–117), and points calculation with caps and recovery. Read it first for any ticket question.
- `references/law-52-05.md`: map of the law with PDF pages, class 1 and class 2 lists, points table, procedure, contesting. Read it for any question about classes, points, deadlines or procedure.
- `references/decree-2-10-420.md`: the driving rules read so far (intersections, roundabouts, signalling, horn, parking) with pages and the source link. Read it when the question is "was I required to do X?".
- `references/payment-and-receipt.md`: official sites to pay, download the receipt and check a record, plus the sites that do not apply. Read it for anything about paying or proof of payment.
- `references/cases.md`: worked examples. Read it first when a new question resembles one, so the answer stays consistent.

## Keeping this skill current

An installed plugin cannot edit itself. When a conversation establishes something new and verified (a moved link, an amended article, a useful worked example), offer to write it up as a change for the plugin's GitHub repository: the file to edit, the text to add with its date and source. Record only what was read in a source, mark anything else as unverified, and leave out names, plate numbers, ticket numbers and other personal details.
