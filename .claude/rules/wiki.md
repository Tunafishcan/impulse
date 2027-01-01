---
paths:
  - "crates/wiki/**"
  - "docs/wiki/**"
  - "crates/shell/src/help/**"
---

# wiki

`docs/wiki`, the one source of the GitHub wiki and of HELP: `crates/wiki` embeds it and cuts it into sections, `shell`'s `help` draws them.

## Invariants
- `_Sidebar.md` gives the pages' titles, groups and order, on GitHub and in HELP.
- A section starts at `## `, a question is `<details>`, `<summary>..</summary>` and `</details>`, each on a line of its own: anything else stays in the text as it is.
- Under a title, `<!-- open: settings-overlay -->` (a Settings page by its text's id) and `<!-- tour: onboarding -->` are buttons in HELP and nothing on GitHub. Translations take them from English.
- A translation is `docs/wiki/<language>/Page.md`, blocks one for one with the English page; its links keep the English anchors. Its `_Sidebar.md` holds the titles and groups. No marks are written by hand: `scripts\check.ps1` puts `<!-- en: anchor hash -->` under each title.
- A changed English block turns its marks `outdated` and shows in English. Translated again: drop the hash of that mark, or replace the whole page by one without marks. The sync lists what is behind, `README.md` counts it.
- A link to a page is its file (`Maps.md#move-a-pin`), a picture is `images/x.webp`: the `publish` example rewrites them for GitHub, HELP follows them itself.

## Decisions
- On GitHub a translation is a page of its own, `ru/Maps-ru.md`, made only as the wiki is published: a wiki has no languages, but each folder has its own sidebar. Its links go to the same language, its headings keep the English anchors, and the switch at the top opens the same page.
- The texts are in the exe (they work offline and match the version), the pictures load from the published wiki: they weigh twenty times more. A picture renamed there is gone from older versions.
- The search everywhere finds titles only; HELP's own reads the texts: articles would crowd the games out.
