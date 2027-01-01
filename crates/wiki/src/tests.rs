use std::{
    collections::BTreeSet,
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
};

use super::*;

/// The wiki's address for people: a link to it is written as a file, so that HELP follows it.
const PUBLISHED: &str = "github.com/tweak-for-me/impulse/wiki";

fn path(file: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/wiki").join(file)
}

fn targets(page: &str) -> impl Iterator<Item = &str> {
    let after = |mark: &'static str, end: char| page.split(mark).skip(1).filter_map(move |rest| rest.split(end).next());
    after("](", ')').chain(after("src=\"", '"'))
}

fn verdict(complaints: Vec<String>) {
    assert!(complaints.is_empty(), "\n{}\n", complaints.join("\n"));
}

#[test]
fn every_sidebar_lists_every_page_once() {
    let names = |language| FILES.iter().filter(move |(of, ..)| *of == language).map(|(_, name, _)| *name);
    let written: BTreeSet<_> = names(ENGLISH).filter(|name| *name != SIDEBAR).collect();
    for (language, ..) in FILES.iter().filter(|(_, name, _)| *name == SIDEBAR) {
        assert!(path(&format!("../../locales/{language}.ftl")).exists(), "{language} is no language of ours");
        let listed: Vec<_> = listed(file(language, SIDEBAR)).iter().map(|(name, ..)| *name).collect();
        assert_eq!(listed.iter().copied().collect::<BTreeSet<_>>(), written, "{language}");
        assert_eq!(listed.len(), written.len(), "{language}");
    }
}

#[test]
fn every_link_and_picture_is_there() {
    let pictures: BTreeSet<_> = fs::read_dir(path("images"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| !name.starts_with('.'))
        .collect();
    let mut unused = pictures.clone();
    let mut complaints = Vec::new();
    for (language, name, text) in FILES {
        for target in targets(text) {
            let there = if let Some(picture) = target.strip_prefix("images/") {
                unused.remove(picture);
                pictures.contains(picture)
            } else if target.contains("://") {
                !target.contains(PUBLISHED)
            } else {
                follow(target).is_some()
            };
            if !there {
                complaints.push(format!("{language}, {name}.md: {target}"));
            }
        }
    }
    complaints.extend(unused.iter().map(|picture| format!("images/{picture}: no page shows it")));
    verdict(complaints);
}

/// `page`, a translation without marks, with an anchor under each of its titles: they are found by their places, so its
/// blocks have to be those of the English page.
fn marked(page: &'static str, english: &[Block]) -> Option<String> {
    let shape = |blocks: &[Block]| blocks.iter().map(|block| (block.title.is_empty(), block.folds)).collect::<Vec<_>>();
    let mut marks = english.iter().map(|block| format!("<!-- en: {} -->\n", block.anchor()));
    let mut made = if english[0].title.is_empty() { marks.next()? + "\n" } else { String::new() };
    for line in page.lines() {
        made += &format!("{line}\n");
        if heads(line.trim()).is_some() {
            made += &marks.next()?;
        }
    }
    (shape(&cut(page)) == shape(english)).then_some(made)
}

/// `page` with its marks brought to English: one of an anchor alone, as a translator leaves it, takes the hash of now,
/// one of another text, or of a title gone, says it is outdated. A mark no block ever had, or made twice, is a complaint.
fn followed(page: &str, english: &[Block], complaints: &mut Vec<String>) -> String {
    let mut seen = BTreeSet::new();
    let mark = |line: &str| {
        let Some(mark) = line.trim().strip_prefix("<!-- en: ").and_then(|line| line.strip_suffix(" -->")) else { return line.to_owned() };
        let (anchor, hash) = mark.split_once(' ').unwrap_or((mark, ""));
        let hash = hash.trim_end_matches("outdated").trim_end();
        if !seen.insert(anchor.to_owned()) {
            complaints.push(format!("`{anchor}` is translated twice"));
        }
        match english.iter().find(|block| block.anchor() == anchor).map(Block::mark) {
            Some(now) if hash.is_empty() || now.ends_with(hash) => format!("<!-- en: {now} -->"),
            None if hash.is_empty() => {
                complaints.push(format!("no English section `{anchor}`"));
                line.to_owned()
            }
            _ => format!("<!-- en: {anchor} {hash} outdated -->"),
        }
    };
    page.lines().map(mark).map(|line| line + "\n").collect()
}

/// `IMPULSE_BLESS=1`, as `scripts\check.ps1` has it, writes the marks. Without it only a mark never made fails: an
/// outdated translation is no error, its English shows: a sync lists them.
#[test]
fn translations_follow_english() {
    let bless = env::var("IMPULSE_BLESS").is_ok_and(|bless| bless == "1");
    let (mut complaints, mut behind) = (Vec::new(), String::new());
    for (language, name, text) in FILES.iter().filter(|(language, name, _)| *language != ENGLISH && *name != SIDEBAR) {
        let (file_name, mut wrong) = (format!("{language}/{name}.md"), Vec::new());
        let english = cut(file(ENGLISH, name));
        let bare = cut(text).iter().all(|block| block.translates().is_none());
        let made = if bare { marked(text, &english) } else { Some((*text).to_owned()) };
        if let Some(made) = made.map(|made| followed(&made, &english, &mut wrong)) {
            if bless && made != *text {
                fs::write(path(&file_name), &made).unwrap();
            }
            let left = cut(if bless { made.leak() } else { text });
            let own: Vec<_> = left.iter().filter_map(Block::translates).collect();
            for block in english.iter().filter(|block| !own.contains(&block.mark().as_str())) {
                behind += &format!("to translate: docs/wiki/{file_name}, {}\n", block.anchor());
            }
            let unmarked = left.iter().filter(|block| block.translates().is_none_or(|mark| !mark.contains(' ')));
            wrong.extend(unmarked.map(|block| format!("`{}` has no whole `<!-- en: -->`: run scripts\\check.ps1", block.title)));
        } else {
            wrong.push("its sections are not those of the English page, one for one".to_owned());
        }
        complaints.extend(wrong.into_iter().map(|wrong| format!("{file_name}: {wrong}")));
    }
    if bless {
        // Past the test runner, which keeps what a passed test prints.
        io::stdout().write_all(behind.as_bytes()).unwrap();
    }
    verdict(complaints);
}

#[test]
fn a_mark_takes_its_hash_once_and_tells_when_english_moved_on() {
    let (old, new) = (cut("## Maps\n\nOld.\n"), cut("## Maps\n<!-- open: settings-app -->\n\nNew.\n"));
    let mut complaints = Vec::new();
    let made = followed("## Karten\n<!-- en: maps -->\n\nAlt.\n", &old, &mut complaints);
    assert_eq!(made, format!("## Karten\n<!-- en: {} -->\n\nAlt.\n", old[0].mark()));
    let outdated = followed(&made, &new, &mut complaints);
    assert_eq!(outdated, made.replace(" -->", " outdated -->"));
    assert_eq!(followed(&outdated, &new, &mut complaints), outdated);
    assert_eq!(followed(&outdated, &old, &mut complaints), made, "English came back");
    assert_eq!(followed(&made, &cut("## Atlas\n\nOld.\n"), &mut complaints), outdated, "a title gone");
    let (_, hash) = made.split_once("maps ").unwrap();
    assert_eq!(followed(&outdated.replace(&hash[..8], ""), &old, &mut complaints), made, "translated again");
    assert_eq!(complaints, [""; 0]);
    followed("<!-- en: maps -->\n<!-- en: maps -->\n<!-- en: pins -->\n", &old, &mut complaints);
    assert_eq!(complaints.len(), 2);
}

#[test]
fn a_copy_without_marks_takes_them_by_place() {
    let english = cut("Intro.\n\n## Maps\n\nText.\n\n<details>\n<summary>Why?</summary>\n\nSo.\n\n</details>\n");
    let copy = "Anfang.\n\n## Karten\n\nText.\n\n<details>\n<summary>Warum?</summary>\n\nDarum.\n\n</details>\n";
    let own = cut(marked(copy, &english).unwrap().leak());
    assert_eq!(own.iter().map(|block| block.translates().unwrap()).collect::<Vec<_>>(), ["top", "maps", "why"]);
    assert_eq!(own.iter().map(|block| block.body).collect::<Vec<_>>(), ["Anfang.", "Text.", "Darum."]);
    assert_eq!(marked("## Karten\n\nText.\n", &english), None);
    assert_eq!(marked(&copy[copy.find("##").unwrap()..], &english), None);
}

/// A mark names a section by its anchor.
#[test]
fn a_page_names_each_section_once() {
    for page in pages(ENGLISH) {
        let anchors: BTreeSet<_> = page.blocks.iter().map(Block::anchor).collect();
        assert_eq!(anchors.len(), page.blocks.len(), "{}", page.name);
        assert!(page.blocks.iter().skip(1).all(|block| !block.title.is_empty()), "{}: a text after a question", page.name);
    }
}

#[test]
fn a_button_does_not_outdate_a_translation() {
    let mark = |text| cut(text)[0].mark();
    assert_eq!(mark("## Maps\n\nText.\n"), mark("## Maps\r\n<!-- open: settings-app -->\r\n\r\nText.\r\n"));
    assert_ne!(mark("## Maps\n\nText.\n"), mark("## Maps\n\nText\n"));
}

#[test]
fn a_link_to_the_first_section_is_not_the_pages_top() {
    let block = |link| follow(link).unwrap().block;
    assert_eq!((block("Games-and-trainers.md"), block("Games-and-trainers.md#find-a-missing-game")), (None, Some(0)));
}

#[test]
fn a_page_is_cut_at_its_headings_and_its_folds() {
    let block = |title, folds, body| Block { title, folds, body, notes: Vec::new() };
    let text = "Intro.\n\n## Games\n\n<details>\n<summary>Missing?</summary>\n<!-- open: settings-app -->\n\nAdd it.\n\n</details>\n\nAfter.\n\n## Maps\r\n\r\n### Pins\r\nText.\r\n";
    assert_eq!(
        cut(text),
        [
            block("", false, "Intro."),
            block("Games", false, ""),
            Block { notes: vec![("open", "settings-app")], ..block("Missing?", true, "Add it.") },
            block("", false, "After."),
            block("Maps", false, "### Pins\r\nText."),
        ]
    );
}

#[test]
fn no_mark_is_left_in_a_text() {
    let left = |text: &&str| ["<details", "</details", "<summary", "<!--"].iter().any(|mark| text.contains(mark));
    let texts = FILES.iter().filter(|(_, name, _)| *name != SIDEBAR).flat_map(|(.., text)| cut(text)).map(|block| block.body);
    assert_eq!(texts.filter(left).collect::<Vec<_>>(), [""; 0]);
}

#[test]
fn a_title_that_says_it_comes_before_a_text_and_every_word_counts() {
    let title = |place: &Place| place.block.map_or("", |block| pages(ENGLISH)[place.page].blocks[block].title);
    let found = search(ENGLISH, "SHOW overlay");
    assert_eq!(title(&found[0]), "The overlay doesn't show");
    assert!(found.len() > 1 && found.len() < search(ENGLISH, "overlay").len());
    assert!(search(ENGLISH, "overlay nosuchword").is_empty());
}
