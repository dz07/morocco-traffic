//! Look up articles and phrases in the Moroccan road code, and compute fixed fines.
//!
//! Both texts are compiled into the binary, so it needs no files and no network.
//!
//! Why the search is fuzzy: text extracted from these PDFs has Arabic ligatures in
//! visual order ("املادة" for "المادة", "ثالثمائة" for "ثلاثمائة", "اإلشارة" for
//! "الإشارة"). A plain grep for correctly spelled Arabic misses most hits. Words are
//! compared as bags of letters, so a correctly typed query still matches.

use std::collections::HashMap;
use std::io::Write;
use std::process::ExitCode;

const LAW: &str = include_str!("../../plugins/morocco-traffic/skills/traffic/assets/law-52-05-2024-07-10.txt");
const DECREE: &str = include_str!("../../plugins/morocco-traffic/skills/traffic/assets/decree-2-10-420.txt");

const USAGE: &str = "traffic: Moroccan road code lookup (Law 52.05, consolidated 10 July 2024; Decree 2.10.420)

Usage:
  traffic article 186                  article text + PDF page (law)
  traffic article 42 --doc decree      same, in the decree
  traffic search \"تغيير الاتجاه\"        every line containing the phrase
  traffic page 82 [--doc decree]       dump one PDF page
  traffic toc [--doc decree]           headings and article -> page index
  traffic fine 3 --offence 2026-11-10 [--paid 2026-11-12]
  traffic fine 2 --notified 2026-11-10 [--paid ...]     radar notice by post
                                       class: 1, 2, 3 or pedestrian

Law PDF pages = printed footer + 1. Decree PDF pages = printed pages.";

type Out = Result<String, String>;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let result = run(&args);
    // Write once and ignore a closed pipe, so `traffic toc | head` does not panic.
    let (text, code) = match result {
        Ok(s) => (s, ExitCode::SUCCESS),
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(1);
        }
    };
    let _ = std::io::stdout().write_all(text.as_bytes());
    code
}

fn run(args: &[String]) -> Out {
    let (pos, flags) = parse(args)?;
    let doc = flags.get("doc").map(String::as_str).unwrap_or("law");
    let text = match doc {
        "law" => LAW,
        "decree" => DECREE,
        other => return Err(format!("--doc must be law or decree, not {other}")),
    };
    let arg = |i: usize, what: &str| pos.get(i).cloned().ok_or(format!("missing {what}\n\n{USAGE}"));
    match pos.first().map(String::as_str) {
        Some("article") => article(text, doc, &arg(1, "article number")?),
        Some("search") => search(text, &pos[1..].join(" ")),
        Some("page") => page(text, doc, &arg(1, "page number")?),
        Some("toc") => Ok(toc(text)),
        Some("fine") => fine(&arg(1, "class")?, &flags),
        _ => Ok(format!("{USAGE}\n")),
    }
}

/// Positional arguments, and `--key value` flags.
fn parse(args: &[String]) -> Result<(Vec<String>, HashMap<String, String>), String> {
    let (mut pos, mut flags) = (Vec::new(), HashMap::new());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "-h" || a == "--help" {
            pos.clear();
            break;
        }
        match a.strip_prefix("--") {
            Some(key) => {
                let value = it.next().ok_or(format!("--{key} needs a value"))?;
                flags.insert(key.to_string(), value.clone());
            }
            None => pos.push(a.clone()),
        }
    }
    Ok((pos, flags))
}

fn pages(text: &str) -> Vec<&str> {
    text.split('\u{c}').collect()
}

/// Article label if the line is an article header alone on its line:
/// "املادة 186", "المادة 37", "املادة221". "املادة 1 - 61" is article 61-1 printed right to left.
fn header(line: &str) -> Option<String> {
    let blank = [' ', '\t'];
    let s = line.trim_matches(blank);
    let rest = s.strip_prefix("املادة").or_else(|| s.strip_prefix("المادة"))?;
    let (a, rest) = digits(rest.trim_start_matches(blank))?;
    let rest = rest.trim_start_matches(blank);
    if rest.is_empty() {
        return Some(a.to_string());
    }
    let (b, rest) = digits(rest.strip_prefix('-')?.trim_start_matches(blank))?;
    rest.is_empty().then(|| format!("{b}-{a}"))
}

fn digits(s: &str) -> Option<(&str, &str)> {
    let end = s.find(|c: char| !c.is_ascii_digit()).unwrap_or(s.len());
    (end > 0).then(|| s.split_at(end))
}

/// Byte offset and label of every article header on a page.
fn headers(page: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    let mut at = 0;
    for line in page.split_inclusive('\n') {
        if let Some(label) = header(line.trim_end_matches(['\n', '\r'])) {
            out.push((at, label));
        }
        at += line.len();
    }
    out
}

/// (PDF page, text) of every occurrence of the article.
fn find_article(text: &str, number: &str) -> Vec<(usize, String)> {
    let pages = pages(text);
    let mut hits = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        let hs = headers(page);
        for (k, (start, label)) in hs.iter().enumerate() {
            if label != number {
                continue;
            }
            let body = match hs.get(k + 1) {
                Some((end, _)) => page[*start..*end].to_string(),
                None => {
                    let mut body = page[*start..].to_string();
                    if let Some(next) = pages.get(i + 1) {
                        // The article runs onto the next page.
                        let end = headers(next).first().map_or(next.len(), |h| h.0);
                        body += &format!("\n[continues on page {}]\n{}", i + 2, &next[..end]);
                    }
                    body
                }
            };
            hits.push((i + 1, body.trim().to_string()));
        }
    }
    hits
}

fn article(text: &str, doc: &str, number: &str) -> Out {
    let hits = find_article(text, number);
    if hits.is_empty() {
        return Err(format!("Article {number} not found in {doc}. Try: traffic toc --doc {doc}"));
    }
    Ok(hits
        .iter()
        .map(|(p, body)| format!("=== {doc} | article {number} | PDF page {p} ===\n{body}\n"))
        .collect())
}

/// Order-insensitive form of a word, tolerant of hamza and alef variants.
fn canon(word: &str) -> String {
    let mut chars: Vec<char> = word
        .chars()
        .filter(|&c| c != '\u{640}') // tatweel
        .map(|c| match c {
            'أ' | 'إ' | 'آ' => 'ا',
            'ى' => 'ي',
            c => c,
        })
        .collect();
    chars.sort_unstable();
    chars.into_iter().collect()
}

fn words(line: &str) -> Vec<String> {
    line.split(|c: char| !('\u{621}'..='\u{64a}').contains(&c))
        .filter(|w| !w.is_empty())
        .map(canon)
        .collect()
}

fn search(text: &str, phrase: &str) -> Out {
    let query = words(phrase);
    if query.is_empty() {
        return Err("Give an Arabic phrase to search for.".into());
    }
    let mut out = String::new();
    let mut found = 0;
    for (i, page) in pages(text).iter().enumerate() {
        for line in page.lines() {
            if words(line).windows(query.len()).any(|w| w == query.as_slice()) {
                out += &format!("[page {}] {}\n", i + 1, line.trim());
                found += 1;
            }
        }
    }
    out += &format!(
        "-- {found} line(s) matched. A phrase split across two lines will not match; \
         retry with fewer words if this looks too low.\n"
    );
    Ok(out)
}

fn page(text: &str, doc: &str, number: &str) -> Out {
    let pages = pages(text);
    match number.parse::<usize>() {
        Ok(n) if (1..=pages.len()).contains(&n) => Ok(format!("{}\n", pages[n - 1])),
        _ => Err(format!("{doc} has {} pages.", pages.len())),
    }
}

fn toc(text: &str) -> String {
    let mut out = String::new();
    for (i, page) in pages(text).iter().enumerate() {
        let lines: Vec<&str> = page.lines().collect();
        for (k, line) in lines.iter().enumerate() {
            if is_heading(line) {
                let title = lines.get(k + 1).map_or("", |l| l.trim());
                out += &format!("p.{:<4} {} : {}\n", i + 1, line.trim(), title);
            }
            if let Some(label) = header(line) {
                out += &format!("p.{:<4}   art. {}\n", i + 1, label);
            }
        }
    }
    out
}

fn is_heading(line: &str) -> bool {
    let s = line.trim();
    s.chars().count() < 40
        && ["الكتاب", "القسم", "الباب", "الفرع"].iter().any(|k| {
            s.strip_prefix(k)
                .is_some_and(|r| r.starts_with(char::is_whitespace) && !r.trim().is_empty())
        })
}

// ---------- fixed fines (Law 52.05 Art. 184-187, 219, 221, 222, 227) ----------

struct Class {
    name: &'static str,
    article: &'static str,
    court: (u32, u32),
    fixed: u32,
    /// (same day, within 15 days); the pedestrian fine has no reductions.
    reduced: Option<(u32, u32)>,
}

fn class(id: &str) -> Option<Class> {
    let c = |name, article, court, fixed, reduced| Class { name, article, court, fixed, reduced };
    Some(match id {
        "1" => c("class 1, الدرجة الأولى", "Art. 184, law PDF p. 76", (700, 1400), 700, Some((400, 500))),
        "2" => c("class 2, الدرجة الثانية", "Art. 185, law PDF p. 79", (500, 1000), 500, Some((300, 350))),
        "3" => c("class 3, الدرجة الثالثة", "Art. 186, law PDF p. 82", (300, 600), 300, Some((150, 200))),
        "pedestrian" | "p" => c("pedestrian rules", "Art. 187, law PDF p. 82", (20, 50), 25, None),
        _ => return None,
    })
}

/// Amount due when paid `day` days after the start date, and the window it falls in.
/// Officer ticket: the start is the offence day; "same day" is that day.
/// Radar notice: the start is the notification day; "same day" is the 24 hours counted
/// from the next day, so the reduced windows shift by one day.
fn amount(c: &Class, day: i64, radar: bool) -> (Option<u32>, &'static str) {
    let shift = i64::from(radar);
    match (day, c.reduced) {
        (d, _) if d < 0 => (None, "before the start date: check the dates"),
        (d, Some((same, _))) if d <= shift => (Some(same), "same day (Art. 219)"),
        (d, Some((_, fifteen))) if d <= 15 + shift => (Some(fifteen), "within 15 days (Art. 219)"),
        (d, _) if d <= 30 => (Some(c.fixed), "fixed fine, within 30 days (Art. 219, 221, 222)"),
        _ => (None, "after 30 days: no fixed fine, the file goes to the prosecutor (Art. 227)"),
    }
}

fn fine(id: &str, flags: &HashMap<String, String>) -> Out {
    let c = class(id).ok_or("class must be 1, 2, 3 or pedestrian")?;
    let (start, radar) = match (flags.get("offence"), flags.get("notified")) {
        (Some(d), None) => (date(d)?, false),
        (None, Some(d)) => (date(d)?, true),
        _ => return Err("give exactly one of --offence YYYY-MM-DD (officer) or --notified YYYY-MM-DD (radar)".into()),
    };
    let shift = i64::from(radar);
    let mut out = format!(
        "{} ({}): court {}-{} DH, fixed fine {} DH (Art. 219, law PDF p. 93)\n",
        c.name, c.article, c.court.0, c.court.1, c.fixed
    );
    out += &format!("{} {}\n", if radar { "Notified" } else { "Offence" }, fmt(start));
    if let Some((same, fifteen)) = c.reduced {
        out += &format!("  until {}: {same} DH (same day)\n", fmt(start + shift));
        out += &format!("  until {}: {fifteen} DH (within 15 days)\n", fmt(start + 15 + shift));
    }
    out += &format!("  until {}: {} DH (fixed fine)\n", fmt(start + 30), c.fixed);
    out += &format!(
        "  after: prosecutor, court range {}-{} DH, doubled for a repeat within a year\n",
        c.court.0, c.court.1
    );
    if let Some(paid) = flags.get("paid") {
        let day = date(paid)? - start;
        let (due, why) = amount(&c, day, radar);
        let due = due.map_or("no fixed amount".into(), |a| format!("{a} DH"));
        out += &format!("Paid {paid} (day {day}): {due}, {why}\n");
    }
    out += "No fixed fine for a repeat class 1 offence, or when a délit accompanies the contravention (Art. 219).\n";
    Ok(out)
}

/// Days since 1970-01-01 (proleptic Gregorian, Hinnant's algorithm).
fn date(s: &str) -> Result<i64, String> {
    let bad = || format!("bad date {s}, expected YYYY-MM-DD");
    let p: Vec<i64> = s.split('-').map(|x| x.parse().map_err(|_| bad())).collect::<Result<_, _>>()?;
    let [y, m, d] = p[..] else { return Err(bad()) };
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return Err(bad());
    }
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    // Reject 2026-02-30 and friends by round-tripping.
    (fmt(days) == format!("{y:04}-{m:02}-{d:02}", y = p[0])).then_some(days).ok_or_else(bad)
}

fn fmt(days: i64) -> String {
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!("{y:04}-{m:02}-{d:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scrambled_ligatures_match() {
        assert_eq!(canon("المادة"), canon("املادة"));
        assert_eq!(canon("الإشارة"), canon("اإلشارة"));
    }

    #[test]
    fn headers() {
        assert_eq!(header("املادة 186").as_deref(), Some("186"));
        assert_eq!(header("  المادة 37 ").as_deref(), Some("37"));
        assert_eq!(header("املادة221").as_deref(), Some("221"));
        assert_eq!(header("املادة 1 - 61").as_deref(), Some("61-1"));
        assert_eq!(header("المادة 37 من القانون"), None);
    }

    #[test]
    fn articles_on_known_pages() {
        // Pages checked by hand against the PDFs.
        let page = |text, n| find_article(text, n).first().map(|h| h.0);
        assert_eq!(page(LAW, "186"), Some(82));
        assert_eq!(page(LAW, "219"), Some(93));
        assert_eq!(page(LAW, "184"), Some(76));
        assert_eq!(page(DECREE, "37"), Some(15));
        assert_eq!(page(DECREE, "42"), Some(16));
        assert_eq!(page(DECREE, "78"), Some(27));
    }

    #[test]
    fn search_finds_misspelled_extraction() {
        let out = search(LAW, "المادة 186").unwrap();
        assert!(out.contains("[page 82]"), "{out}");
    }

    #[test]
    fn dates_round_trip() {
        for s in ["1970-01-01", "2024-02-29", "2026-12-31", "2027-01-01"] {
            assert_eq!(fmt(date(s).unwrap()), s);
        }
        assert_eq!(date("2026-03-01").unwrap() - date("2026-02-28").unwrap(), 1);
        assert!(date("2026-02-30").is_err());
        assert!(date("2026-13-01").is_err());
    }

    #[test]
    fn officer_ticket_windows() {
        let c = class("3").unwrap();
        let due = |d| amount(&c, d, false).0;
        assert_eq!(due(0), Some(150));
        assert_eq!(due(1), Some(200));
        assert_eq!(due(15), Some(200));
        assert_eq!(due(16), Some(300));
        assert_eq!(due(30), Some(300));
        assert_eq!(due(31), None);
        assert_eq!(due(-1), None);
    }

    #[test]
    fn radar_notice_windows() {
        let c = class("1").unwrap();
        let due = |d| amount(&c, d, true).0;
        assert_eq!(due(1), Some(400));
        assert_eq!(due(2), Some(500));
        assert_eq!(due(16), Some(500));
        assert_eq!(due(17), Some(700));
        assert_eq!(due(30), Some(700));
        assert_eq!(due(31), None);
    }

    #[test]
    fn pedestrian_has_no_reduction() {
        let c = class("pedestrian").unwrap();
        assert_eq!(amount(&c, 0, false).0, Some(25));
        assert_eq!(amount(&c, 31, false).0, None);
    }
}
