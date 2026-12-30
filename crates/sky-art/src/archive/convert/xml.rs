//! Strict, bounded AnimData.xml profile. Only ASCII action names become
//! virtual file names. An alias can refer forward, but never to another alias.
use super::{Error, Result, require};
use roxmltree::{Document, Node, ParsingOptions};
use std::collections::BTreeSet;

pub(super) const LIMIT: usize = 256 << 10;

pub(super) struct Sheet {
    pub width: usize,
    pub height: usize,
    pub ends: Vec<u16>,
}

enum Content {
    Frames(Sheet),
    Copy(String),
}

pub(super) struct Action {
    pub name: String,
    pub index: Option<u8>,
    content: Content,
}

impl Action {
    pub fn resolve<'a>(&'a self, all: &'a [Self]) -> Result<(&'a str, &'a Sheet)> {
        let source = match &self.content {
            Content::Frames(_) => self,
            Content::Copy(name) => all.iter().find(|a| a.name == *name).ok_or(Error::Invalid)?,
        };
        match &source.content {
            Content::Frames(sheet) => Ok((&source.name, sheet)),
            Content::Copy(_) => Err(Error::Invalid),
        }
    }
}

fn children<'a>(parent: Node<'a, 'a>, limit: usize) -> Result<Vec<Node<'a, 'a>>> {
    let mut list = Vec::new();
    for node in parent.children() {
        if node.is_comment() || node.is_text() && node.text().is_some_and(|s| s.trim().is_empty()) {
            continue;
        }
        require(
            node.is_element()
                && list.len() < limit
                && node.attributes().len() == 0
                && node.namespaces().len() == 0
                && node.tag_name().namespace().is_none(),
        )?;
        list.push(node);
    }
    Ok(list)
}

fn fields<'a, const N: usize>(
    parent: Node<'a, 'a>,
    keys: [&str; N],
) -> Result<[Option<Node<'a, 'a>>; N]> {
    let mut values = [None; N];
    for child in children(parent, N)? {
        let i = keys
            .iter()
            .position(|&s| child.has_tag_name(s))
            .ok_or(Error::Invalid)?;
        require(values[i].replace(child).is_none())?;
    }
    Ok(values)
}

fn text<'a>(node: Node<'a, 'a>) -> Result<&'a str> {
    let child = node.first_child().ok_or(Error::Invalid)?;
    require(child.is_text() && child.next_sibling().is_none())?;
    Ok(child.text().ok_or(Error::Invalid)?.trim())
}

fn name(node: Node<'_, '_>) -> Result<String> {
    let s = text(node)?;
    require(
        (1..=32).contains(&s.len())
            && s.as_bytes()[0].is_ascii_alphabetic()
            && s.bytes().all(|b| b.is_ascii_alphanumeric()),
    )?;
    Ok(s.to_owned())
}

fn number(node: Node<'_, '_>, low: usize, high: usize) -> Result<usize> {
    let s = text(node)?;
    require((1..=5).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_digit()))?;
    let n: usize = s.parse().map_err(|_| Error::Invalid)?;
    require((low..=high).contains(&n))?;
    Ok(n)
}

// Optional timing fields may be absent, empty, or contain just whitespace.
// Nested elements or attributes are never interpreted as an empty value.
fn blank(node: &Node<'_, '_>) -> bool {
    node.children()
        .all(|n| n.is_text() && n.text().is_some_and(|s| s.trim().is_empty()))
}

fn action(node: Node<'_, '_>) -> Result<Action> {
    let [id, index, alias, width, height, durations, rush, hit, end] = fields(
        node,
        [
            "Name",
            "Index",
            "CopyOf",
            "FrameWidth",
            "FrameHeight",
            "Durations",
            "RushFrame",
            "HitFrame",
            "ReturnFrame",
        ],
    )?;
    let id = name(id.ok_or(Error::Invalid)?)?;
    let index = index
        .filter(|n| !blank(n))
        .map(|n| number(n, 0, 43).map(|v| v as u8))
        .transpose()?;
    let content = if let Some(alias) = alias {
        require(
            [width, height, durations, rush, hit, end]
                .iter()
                .all(Option::is_none),
        )?;
        Content::Copy(name(alias)?)
    } else {
        let width = number(width.ok_or(Error::Invalid)?, 2, 4096)?;
        let height = number(height.ok_or(Error::Invalid)?, 2, 4096)?;
        require((width | height) & 1 == 0)?;
        let mut ends = Vec::new();
        let mut sum = 0u16;
        for node in children(durations.ok_or(Error::Invalid)?, 256)? {
            require(node.has_tag_name("Duration"))?;
            let ticks = number(node, 1, 65535)? as u16;
            sum = sum.checked_add(ticks).ok_or(Error::Invalid)?;
            ends.push(sum);
        }
        require(!ends.is_empty())?;
        for frame in [rush, hit, end].into_iter().flatten().filter(|n| !blank(n)) {
            number(frame, 0, ends.len() - 1)?;
        }
        Content::Frames(Sheet {
            width,
            height,
            ends,
        })
    };
    Ok(Action {
        name: id,
        index,
        content,
    })
}

pub(super) fn parse(bytes: &[u8]) -> Result<Vec<Action>> {
    require(bytes.len() <= LIMIT)?;
    let text = std::str::from_utf8(bytes).map_err(|_| Error::Invalid)?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    require(!text.contains('\0') && !text.contains("<![CDATA["))?;
    // roxmltree consumes Rust UTF-8 strings and ignores the declared encoding.
    if let Some(header) = text.strip_prefix("<?xml")
        && let Some((declaration, _)) = header.split_once("?>")
        && let Some((_, rest)) = declaration.split_once("encoding")
    {
        let value = rest
            .trim_start()
            .strip_prefix('=')
            .ok_or(Error::Invalid)?
            .trim_start();
        let quote = value.chars().next().ok_or(Error::Invalid)?;
        require(
            matches!(quote, '\'' | '"')
                && value[1..]
                    .split_once(quote)
                    .is_some_and(|(v, _)| v.eq_ignore_ascii_case("UTF-8")),
        )?;
    }
    let options = ParsingOptions {
        allow_dtd: false,
        nodes_limit: 32_768,
        entity_resolver: None,
    };
    let doc = Document::parse_with_options(text, options).map_err(|_| Error::Invalid)?;
    let [root] = fields(doc.root(), ["AnimData"])?;
    let [size, animations] = fields(root.ok_or(Error::Invalid)?, ["ShadowSize", "Anims"])?;
    if let Some(size) = size.filter(|n| !blank(n)) {
        number(size, 0, 2)?;
    }
    let mut actions = Vec::new();
    let mut names = BTreeSet::new();
    let mut indices = BTreeSet::new();
    for child in children(animations.ok_or(Error::Invalid)?, 44)? {
        require(child.has_tag_name("Anim"))?;
        let animation = action(child)?;
        require(
            names.insert(animation.name.to_ascii_lowercase())
                && animation.index.is_none_or(|i| indices.insert(i)),
        )?;
        actions.push(animation);
    }
    require(!actions.is_empty())?;
    // The SpriteCollab action_map has four fixed names used by this player.
    // Explicit indices always win, even when declared later. The optional
    // attack at index 4 varies by species and must never be guessed.
    for action in &mut actions {
        if action.index.is_none() {
            action.index = match action.name.as_str() {
                "Walk" => Some(0),
                "Attack" => Some(1),
                "Hurt" => Some(6),
                "Idle" => Some(7),
                _ => None,
            }
            .filter(|i| !indices.contains(i));
        }
    }
    for action in &actions {
        action.resolve(&actions)?;
    }
    Ok(actions)
}
