//! The wiki (`docs/wiki`) inside the exe: its pages in the sidebar's order, each cut into the blocks HELP shows and the
//! searches find. A language's folder holds its translation of some; what it lacks or has outdated is in English.

#[cfg(test)]
mod tests;

use std::{
    collections::BTreeMap,
    sync::{LazyLock, OnceLock},
};

/// Every file by its language and name.
const FILES: &[(&str, &str, &str)] = include!(concat!(env!("OUT_DIR"), "/pages.rs"));
const ENGLISH: &str = "en";
const SIDEBAR: &str = "_Sidebar";
/// Where the published wiki keeps its pictures.
const PICTURES: &str = "https://raw.githubusercontent.com/wiki/tweak-for-me/impulse/";

pub struct Page {
    /// Its file's, the same in every language.
    pub name: &'static str,
    pub title: &'static str,
    /// The sidebar's head over it; empty for the first ones.
    pub group: &'static str,
    pub blocks: Vec<Block>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    /// A heading or a question; empty for a text under neither.
    pub title: &'static str,
    /// A `<details>`: its title is shown, its body on demand.
    pub folds: bool,
    pub body: &'static str,
    /// The `<!-- kind: value -->` lines under its title, which GitHub does not show: a button of HELP's, or what a
    /// translation translates (`en`).
    pub notes: Vec<(&'static str, &'static str)>,
}

/// A block of a page, by their places, the same in every language; without one, the page from its top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub page: usize,
    pub block: Option<usize>,
}

/// The pages as `language` reads them, in English for one with no folder.
pub fn pages(language: &str) -> &'static [Page] {
    static READ: LazyLock<BTreeMap<&str, OnceLock<Vec<Page>>>> =
        LazyLock::new(|| FILES.iter().map(|(language, ..)| (*language, OnceLock::new())).collect());
    let (language, pages) = READ.get_key_value(language).unwrap_or_else(|| READ.get_key_value(ENGLISH).unwrap());
    pages.get_or_init(|| read(language))
}

/// How much of the wiki, in whole percent of its blocks, `language` has in its own words.
pub fn percent(language: &str) -> usize {
    let blocks = |language| pages(language).iter().flat_map(|page| &page.blocks);
    let own = blocks(language).zip(blocks(ENGLISH)).filter(|(own, english)| own != english).count();
    own * 100 / blocks(ENGLISH).count()
}

/// Where a page's link leads in the wiki; its anchor is the English heading's.
pub fn follow(link: &str) -> Option<Place> {
    let (file, at) = link.split_once('#').unwrap_or((link, ""));
    let pages = pages(ENGLISH);
    let page = pages.iter().position(|page| file.strip_suffix(".md") == Some(page.name))?;
    let block = match at {
        "" => None,
        _ => Some(pages[page].blocks.iter().position(|block| !block.folds && anchor(block.title) == at)?),
    };
    Some(Place { page, block })
}

/// The address of a picture as a page names it.
pub fn picture(url: &str) -> String {
    if url.starts_with("images/") { format!("{PICTURES}{url}") } else { url.to_owned() }
}

/// The titled blocks that say every word of `query`, in `language` or in English, page by page: those whose titles say
/// it come first. A text under no title is its page's.
pub fn search(language: &str, query: &str) -> Vec<Place> {
    let query = query.to_lowercase();
    let says = |text: &str| query.split_whitespace().all(|word| text.contains(word));
    let mut found: Vec<Vec<(bool, Place)>> = Vec::new();
    for (at, (page, english)) in pages(language).iter().zip(pages(ENGLISH)).enumerate() {
        let hits = page.blocks.iter().zip(&english.blocks).enumerate().filter_map(|(block, (shown, original))| {
            let titles =
                [(page, shown), (english, original)].map(|(page, block)| format!("{}\n{}", page.title, block.title).to_lowercase());
            let titled = titles.iter().any(|title| says(title));
            let mut texts = titles.iter().zip([shown, original]).map(|(title, block)| format!("{title}\n{}", block.body.to_lowercase()));
            let place = Place { page: at, block: (!shown.title.is_empty()).then_some(block) };
            (titled || texts.any(|text| says(&text))).then_some((!titled, place))
        });
        let mut hits: Vec<_> = hits.collect();
        hits.sort_by_key(|(deep, _)| *deep);
        found.push(hits);
    }
    found.sort_by_key(|hits| hits.first().is_none_or(|(deep, _)| *deep));
    found.into_iter().flatten().map(|(_, place)| place).collect()
}

/// A heading's anchor as GitHub makes it.
pub fn anchor(heading: &str) -> String {
    let kept = heading.to_lowercase();
    kept.chars().filter(|c| c.is_alphanumeric() || " -_".contains(*c)).map(|c| if c == ' ' { '-' } else { c }).collect()
}

fn file(language: &str, name: &str) -> &'static str {
    FILES.iter().find(|(of, file, _)| (*of, *file) == (language, name)).map_or("", |(.., text)| text)
}

fn read(language: &str) -> Vec<Page> {
    let named = listed(file(language, SIDEBAR));
    let page = |(name, title, group)| {
        let (_, title, group) = named.iter().find(|(own, ..)| *own == name).copied().unwrap_or((name, title, group));
        let own = cut(file(language, name));
        let translated = |block: Block| {
            let mark = block.mark();
            match own.iter().find(|own| own.translates() == Some(&mark)) {
                Some(own) => Block { title: own.title, body: own.body, ..block },
                None => block,
            }
        };
        Page { name, title, group, blocks: cut(file(ENGLISH, name)).into_iter().map(translated).collect() }
    };
    listed(file(ENGLISH, SIDEBAR)).into_iter().map(page).collect()
}

impl Block {
    /// The mark of the English block a translation is of.
    fn translates(&self) -> Option<&'static str> {
        self.notes.iter().find(|(kind, _)| *kind == ENGLISH).map(|(_, mark)| *mark)
    }

    /// What a translation of it names: its anchor (`top` under no title) and a hash of its words, so that a change of
    /// them outdates it.
    fn mark(&self) -> String {
        let words = self.title.bytes().chain(*b"\n").chain(self.body.bytes()).filter(|byte| *byte != b'\r');
        // FNV-1a: the same in every build.
        let hash = words.fold(0x811c_9dc5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193));
        format!("{} {hash:08x}", self.anchor())
    }

    fn anchor(&self) -> String {
        if self.title.is_empty() { "top".to_owned() } else { anchor(self.title) }
    }
}

/// The pages `sidebar` links, each with its title and its group: a bold line without a link heads those below it.
fn listed(sidebar: &'static str) -> Vec<(&'static str, &'static str, &'static str)> {
    let (mut pages, mut group) = (Vec::new(), "");
    for line in sidebar.lines().filter(|line| !line.trim().is_empty()) {
        let links: Vec<_> = line.split('[').skip(1).filter_map(|link| link.split_once("](")).collect();
        if links.is_empty() {
            group = line.trim().trim_matches('*');
        }
        pages.extend(links.into_iter().filter_map(|(title, rest)| Some((rest.split_once(".md)")?.0, title, group))));
    }
    pages
}

/// The title a line gives to the block below it, and whether that folds.
fn heads(line: &str) -> Option<(&str, bool)> {
    let question = line.strip_prefix("<summary>").and_then(|line| line.strip_suffix("</summary>"));
    question.map(|title| (title, true)).or(line.strip_prefix("## ").map(|title| (title, false)))
}

fn cut(text: &'static str) -> Vec<Block> {
    let mut blocks = Vec::new();
    let (mut title, mut folds, mut from, mut at) = ("", false, 0, 0);
    let mut end = |title: &'static str, folds, body: &'static str| {
        let (mut body, mut notes) = (body.trim(), Vec::new());
        while let Some((note, rest)) = body.strip_prefix("<!-- ").and_then(|body| body.split_once(" -->")) {
            notes.extend(note.split_once(": "));
            body = rest.trim_start();
        }
        if !(title.is_empty() && body.is_empty()) {
            blocks.push(Block { title, folds, body, notes });
        }
    };
    for line in text.split_inclusive('\n') {
        let start = at;
        at += line.len();
        let line = line.trim();
        let next = match heads(line) {
            Some(next) => next,
            None if line == "<details>" || line == "</details>" => ("", false),
            None => continue,
        };
        end(title, folds, &text[from..start]);
        ((title, folds), from) = (next, at);
    }
    end(title, folds, &text[from..]);
    blocks
}
