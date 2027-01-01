//! Writes the wiki into a clone of GitHub's: `cargo run -p wiki --example publish -- <folder>`. A translation is
//! `ru/Maps-ru.md`: GitHub opens a page by its file's name alone and shows the sidebar of its folder.

use std::{env, fs, io, path::PathBuf};

use i18n::LANGUAGES;
use wiki::{Page, anchor, pages, picture};

const ENGLISH: &str = "en";
const PUBLISHED: &str = "https://github.com/tweak-for-me/impulse/wiki/";

fn main() -> io::Result<()> {
    let wiki = PathBuf::from(env::args_os().nth(1).expect("the folder to write into"));
    for tag in LANGUAGES.iter().map(|language| language.tag) {
        let folder = if tag == ENGLISH { wiki.clone() } else { wiki.join(tag) };
        fs::create_dir_all(&folder)?;
        fs::write(folder.join("_Sidebar.md"), sidebar(tag))?;
        for (page, english) in pages(tag).iter().zip(pages(ENGLISH)) {
            let text = switch(page.name, tag) + &placed(&text(page, english), tag);
            fs::write(folder.join(named(page.name, tag) + ".md"), text)?;
        }
    }
    Ok(())
}

fn named(page: &str, tag: &str) -> String {
    if tag == ENGLISH { page.to_owned() } else { format!("{page}-{tag}") }
}

fn sidebar(tag: &str) -> String {
    let (mut made, mut group) = (String::new(), "");
    for page in pages(tag) {
        if page.group != group {
            group = page.group;
            made += &format!("\n**{group}**\n");
        }
        let link = format!("[{}]({PUBLISHED}{})", page.title, named(page.name, tag));
        made += &if group.is_empty() { format!("**{link}**\n\n") } else { format!("- {link}\n") };
    }
    made
}

/// The same page in every language, open on the first one.
fn switch(page: &str, tag: &str) -> String {
    let links = LANGUAGES.iter().map(|to| format!("[{}]({PUBLISHED}{})", to.name, named(page, to.tag)));
    let links = links.collect::<Vec<_>>().join(" · ");
    let own = LANGUAGES.iter().find(|language| language.tag == tag).unwrap().name;
    let open = if page == "Home" { " open" } else { "" };
    format!("<details{open}>\n<summary>🌐 {own}</summary>\n\n{links}\n\n</details>\n\n")
}

/// A translated heading keeps the English one's anchor, which the links name.
fn text(page: &Page, english: &Page) -> String {
    let block = |(own, english): (&wiki::Block, &wiki::Block)| match (own.title, own.folds) {
        ("", _) => format!("{}\n\n", own.body),
        (title, true) => format!("<details>\n<summary>{title}</summary>\n\n{}\n\n</details>\n\n", own.body),
        (title, false) if title == english.title => format!("## {title}\n\n{}\n\n", own.body),
        (title, false) => format!("## <a id=\"{}\"></a>{title}\n\n{}\n\n", anchor(english.title), own.body),
    };
    page.blocks.iter().zip(&english.blocks).map(block).collect()
}

/// `text` with its links and pictures by their whole addresses: relative ones do not open from the wiki's front page.
fn placed(text: &str, tag: &str) -> String {
    let pictures = picture("images/");
    let text = text.replace("](images/", &format!("]({pictures}")).replace("src=\"images/", &format!("src=\"{pictures}"));
    pages(ENGLISH)
        .iter()
        .fold(text, |text, page| text.replace(&format!("]({}.md", page.name), &format!("]({PUBLISHED}{}", named(page.name, tag))))
}
