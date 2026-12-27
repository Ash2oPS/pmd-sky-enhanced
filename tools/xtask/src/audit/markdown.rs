//! Repository Markdown subset. Same-line inline links/images and reference
//! definitions, fenced code, inline code, HTML comments, simple ATX headings
//! and named anchors. No network, HTML rendering or full CommonMark parser.
use super::Report;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub(super) struct Page {
    label: String,
    body: bool,
    anchors: BTreeSet<String>,
    links: Vec<(usize, String)>,
}

// Ignore inline examples and comments without disclosing their contents.
fn prose(line: &str, comment: &mut bool) -> String {
    let mut rest = line;
    let mut text = String::new();
    while !rest.is_empty() {
        if *comment {
            let Some((_, tail)) = rest.split_once("-->") else {
                break;
            };
            *comment = false;
            rest = tail;
            continue;
        }
        let Some(pos) = rest.find(['<', '`']) else {
            text.push_str(rest);
            break;
        };
        text.push_str(&rest[..pos]);
        rest = &rest[pos..];
        if let Some(after) = rest.strip_prefix("<!--") {
            *comment = true;
            rest = after;
        } else if let Some(after) = rest.strip_prefix('<') {
            text.push('<');
            rest = after;
        } else {
            let count = rest.bytes().take_while(|b| *b == b'`').count();
            let (ticks, after) = rest.split_at(count);
            rest = if let Some((_, tail)) = after.split_once(ticks) {
                tail
            } else {
                after
            };
        }
    }
    text
}

fn target(raw: &str) -> &str {
    let raw = raw.trim_start();
    if let Some(rest) = raw.strip_prefix('<') {
        return rest.split_once('>').map_or(raw, |(url, _)| url);
    }
    raw.split_whitespace().next().unwrap_or_default()
}

fn links(page: &mut Page, line: &str, number: usize) {
    if let Some((_, value)) = line
        .trim_start()
        .strip_prefix('[')
        .and_then(|s| s.split_once("]:"))
    {
        page.links.push((number, target(value).to_owned()));
    }
    let mut rest = line;
    while let Some((before, after)) = rest.split_once("](") {
        rest = after;
        if !before.contains('[') {
            continue;
        }
        let mut depth = 1;
        for (i, ch) in after.char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => depth -= 1,
                _ => continue,
            }
            if depth == 0 {
                page.links.push((number, target(&after[..i]).to_owned()));
                rest = &after[i + 1..];
                break;
            }
        }
    }
}

fn heading(raw: &str, page: &mut Page) {
    let slug: String = raw
        .trim()
        .trim_end_matches('#')
        .trim_end()
        .to_lowercase()
        .chars()
        .filter(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | ' '))
        .map(|c| if c == ' ' { '-' } else { c })
        .collect();
    if !slug.is_empty() {
        let mut id = slug.clone();
        let mut k = 0;
        while page.anchors.contains(&id) {
            k += 1;
            id = format!("{slug}-{k}");
        }
        page.anchors.insert(id);
    }
}

pub(super) fn parse(text: &str, label: String) -> Page {
    let mut page = Page {
        label,
        ..Page::default()
    };
    let mut fence = None;
    let mut comment = false;
    for (i, raw) in text.lines().enumerate() {
        let line = raw.trim_start();
        if let Some((marker, width)) = fence {
            if line.bytes().take_while(|c| *c == marker).count() >= width
                && line.trim_end().bytes().all(|c| c == marker)
            {
                fence = None;
            }
            continue;
        }
        if !comment && (line.starts_with("```") || line.starts_with("~~~")) {
            let marker = line.as_bytes()[0];
            fence = Some((marker, line.bytes().take_while(|c| *c == marker).count()));
            continue;
        }
        if raw.starts_with("    ") || raw.starts_with('\t') {
            continue;
        }
        let line = prose(line, &mut comment);
        let clean = line.trim();
        if clean.is_empty() {
            continue;
        }
        links(&mut page, clean, i + 1);
        for prefix in ["<a id=\"", "<a name=\"", "<a id='", "<a name='"] {
            if let Some((_, anchor)) = clean.split_once(prefix)
                && let Some((id, _)) = anchor.split_once(['"', '\''])
            {
                page.anchors.insert(id.to_owned());
            }
        }
        let heading_text = clean.trim_start_matches('#');
        if heading_text.len() != clean.len() && heading_text.starts_with(' ') {
            heading(heading_text, &mut page);
            continue;
        }
        let content = clean
            .trim_matches(|c: char| !c.is_alphanumeric())
            .to_lowercase();
        if !clean.starts_with("<a ")
            && !matches!(
                content.as_str(),
                "" | "todo" | "tbd" | "wip" | "placeholder" | "à compléter" | "à rédiger"
            )
            && content.chars().any(char::is_alphabetic)
        {
            page.body = true;
        }
    }
    page
}

fn decode(raw: &str) -> Option<String> {
    let mut out = Vec::new();
    let mut iter = raw.bytes();
    while let Some(byte) = iter.next() {
        let value = if byte == b'%' {
            let hi = char::from(iter.next()?).to_digit(16)?;
            let lo = char::from(iter.next()?).to_digit(16)?;
            (hi * 16 + lo) as u8
        } else {
            byte
        };
        out.push(value);
    }
    String::from_utf8(out).ok()
}

fn resolve(source: &str, path: &str) -> Option<String> {
    let path = decode(path)?;
    if path.is_empty() {
        return Some(source.into());
    }
    if path.starts_with('/') || path.contains(['\\', ':', '\0']) {
        return None;
    }
    let mut parts: Vec<_> = source.split('/').collect();
    parts.pop();
    for piece in path.split('/') {
        match piece {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => parts.push(piece),
        }
    }
    Some(parts.join("/"))
}

fn matches_local(
    source: &str,
    link: &str,
    files: &BTreeSet<String>,
    pages: &BTreeMap<String, Page>,
) -> bool {
    let (path, hash) = link.split_once('#').unwrap_or((link, ""));
    let path = path.split('?').next().unwrap_or_default();
    let Some(name) = resolve(source, path) else {
        return false;
    };
    if name.is_empty() {
        return true;
    }
    if !files.contains(&name) {
        let prefix = format!("{name}/");
        return files
            .range(prefix.clone()..)
            .next()
            .is_some_and(|s| s.starts_with(&prefix));
    }
    if path.ends_with('/') {
        return false;
    }
    let Some(page) = pages.get(&name) else {
        return true;
    };
    let Some(id) = decode(hash) else { return false };
    id.is_empty()
        || !id
            .chars()
            .all(|c| c.is_alphanumeric() || matches!(c, '_' | '-'))
        || page.anchors.contains(&id)
}

pub(super) fn validate(
    files: &BTreeSet<String>,
    pages: &BTreeMap<String, Page>,
    required: &BTreeSet<String>,
    report: &mut Report,
) -> usize {
    let mut count = 0;
    for (source, page) in pages {
        if !page.body {
            report.issue(&page.label, "empty page, heading only or placeholder");
        }
        for (line, link) in &page.links {
            if link.starts_with("https://")
                || link.starts_with("http://")
                || link.starts_with("mailto:")
            {
                continue;
            }
            count += 1;
            if !matches_local(source, link, files, pages) {
                report.issue(
                    &page.label,
                    &format!("line {line} - missing local file, directory or anchor"),
                );
            }
        }
    }
    for name in required {
        if !pages.contains_key(name) {
            report.issue(name, "required Markdown page missing");
        }
    }
    for prefix in ["docs/decisions/ADR-0001-", "docs/experiments/EXP-0001-"] {
        if !pages.keys().any(|name| {
            name.strip_prefix(prefix)
                .and_then(|s| s.strip_suffix(".md"))
                .is_some_and(|slug| !slug.is_empty() && !slug.contains('/'))
        }) {
            report.issue(prefix, "missing numbered Markdown page");
        }
    }
    count
}
