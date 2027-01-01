//! A launcher's wrapper starts Impulse in a game's place: `--game <exe> [arguments]`. Impulse starts the game, so
//! the two share a Wine session, and ends with it. Under Wine it may also open Impulse as a library, `--library`, in a prefix
//! where no game runs: a launch is written down for it, and it opens Impulse again beside the game, `--beside <play>`.
//! Only Impulse reads a `<play>`: the wrapper passes it on as written, for the two update apart.

use std::{
    env,
    ffi::OsString,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context as _, bail};
use client::library::GameId;
use gpui_kit::App;
use model::Origin;
use shell::{HandOver, Intent, Pending};

/// Ends our own arguments: the game and its own follow.
pub const GAME: &str = "--game";

pub const LIBRARY: &str = "--library";
const BESIDE: &str = "--beside";
/// A restart as administrator: `--launch <play>`.
pub const LAUNCH: &str = "--launch";
/// Has the Impulse of this prefix quit: its game is gone.
pub const QUIT: &str = "--quit";

/// Goes before the game's id when no trainer is wanted; no id starts so.
const ALONE: &str = "alone ";

/// A game and what Impulse does beside it, as one argument.
pub fn play(game: &GameId, intent: Intent) -> String {
    match intent {
        Intent::Trainer => game.to_string(),
        Intent::Alone => format!("{ALONE}{game}"),
    }
}

fn parse_play(text: &str) -> Option<(GameId, Intent)> {
    let (game, intent) = match text.strip_prefix(ALONE) {
        Some(game) => (game, Intent::Alone),
        None => (text, Intent::Trainer),
    };
    Some((GameId::parse(game)?, intent))
}

/// The play a start continues, by the flag that names it.
pub fn pending(args: impl Iterator<Item = OsString>) -> Option<(Pending, Intent)> {
    let mut args = args.skip_while(|arg| arg != LAUNCH && arg != BESIDE);
    let flag = args.next()?;
    let (game, intent) = parse_play(args.next()?.to_str()?)?;
    Some((if flag == BESIDE { Pending::UnderWay(game) } else { Pending::Game(game) }, intent))
}

/// Writes the launch down for the wrapper in `file`: the store's id of the game, then the play.
pub fn hand_over(file: PathBuf) -> HandOver {
    Box::new(move |origin, game, intent| {
        let Origin::Launcher(id) = origin else { bail!("no launcher starts this game") };
        let launch = format!("{id}\n{}\n", play(game, intent));
        for file in [&copy_of(&file), &file] {
            fs::write(file, &launch).with_context(|| format!("write {}", file.display()))?;
        }
        Ok(())
    })
}

/// The launch for an Impulse that Steam's tool starts by `--game`: the wrapper removes its own before Steam starts.
fn copy_of(file: &Path) -> PathBuf {
    file.with_extension("play")
}

/// What the library wanted of the game Steam started this Impulse for, by the copy of the launch in `file`. Taken
/// once: the next start is the user's own.
pub fn handed_over(file: &Path) -> Intent {
    let file = copy_of(file);
    let (Ok(launch), Ok(app)) = (fs::read_to_string(&file), env::var("SteamGameId")) else { return Intent::Trainer };
    let Some(intent) = intent_for(&app, &launch) else { return Intent::Trainer };
    if let Err(e) = fs::remove_file(&file) {
        log::warn!("{} not removed: {e}", file.display());
    }
    intent
}

/// `None`: the launch is of another game than Steam's `app`.
fn intent_for(app: &str, launch: &str) -> Option<Intent> {
    let (store, play) = launch.split_once('\n')?;
    let (_, intent) = parse_play(play.trim_end())?;
    (store.strip_prefix("steam:") == Some(app)).then_some(intent)
}

pub struct Hosted {
    pub exe: PathBuf,
    command: Command,
}

impl Hosted {
    /// The game named after the flag, in its folder; not started yet.
    pub fn parse() -> Option<Self> {
        let mut args = env::args_os().skip(1);
        args.find(|arg| arg == GAME)?;
        let exe = PathBuf::from(args.next()?);
        let mut command = Command::new(&exe);
        // `wand` points it to the WebView2 every prefix shares: the game's own launcher has its own.
        command.args(args).env_remove("WEBVIEW2_BROWSER_EXECUTABLE_FOLDER");
        if let Some(dir) = exe.parent().filter(|dir| !dir.as_os_str().is_empty()) {
            command.current_dir(dir);
        }
        Some(Self { exe, command })
    }

    /// Starts the game alone: another Impulse is up, and this one ends.
    pub fn hand_over(mut self) {
        if let Err(e) = self.command.spawn() {
            log::warn!("the game {} did not start: {e}", self.exe.display());
        }
    }

    /// Starts the game and quits Impulse once nothing it started runs, as Proton ends the session: a game's own
    /// launcher may start the game and be gone. `false`: it did not start.
    pub fn start(self, cx: &mut App) -> bool {
        let game = match agent::start(self.command) {
            Ok(game) => game,
            Err(e) => {
                log::warn!("the game {} did not start: {e:#}", self.exe.display());
                return false;
            }
        };
        cx.spawn(async move |cx| {
            let ended = match game {
                Some(game) => game.ended().await,
                None => return log::warn!("the game cannot be followed; Impulse stays"),
            };
            match ended {
                Ok(()) => cx.update(|cx| cx.quit()),
                Err(e) => log::warn!("the game cannot be followed; Impulse stays: {e:#}"),
            }
        })
        .detach();
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ID: &str = r"store:steam:1@z:\steam\steamapps\common\the game";

    fn asked(args: &[&str]) -> Option<(Pending, Intent)> {
        pending(args.iter().map(OsString::from))
    }

    #[test]
    fn a_play_keeps_its_game_and_intent_through_a_command_line() {
        let game = GameId::parse(ID).unwrap();
        for intent in [Intent::Trainer, Intent::Alone] {
            let play = play(&game, intent);
            assert!(matches!(asked(&[BESIDE, &play]), Some((Pending::UnderWay(id), meant)) if id == game && meant == intent));
            let restarted = asked(&["--restarted", "7", LAUNCH, &play]);
            assert!(matches!(restarted, Some((Pending::Game(id), meant)) if id == game && meant == intent));
        }
    }

    #[test]
    fn a_bare_id_wants_the_trainer_and_no_id_continues_nothing() {
        assert!(matches!(asked(&[BESIDE, ID]), Some((Pending::UnderWay(_), Intent::Trainer))));
        let none: [&[&str]; 5] = [&[], &[LIBRARY], &[BESIDE], &[BESIDE, ""], &[BESIDE, ALONE]];
        for args in none {
            assert!(asked(args).is_none(), "{args:?}");
        }
    }

    #[test]
    fn a_launch_is_taken_only_by_its_own_game() {
        let launch = |play: &str| format!("steam:1\n{play}\n");
        let alone = launch(&format!("{ALONE}{ID}"));
        assert_eq!(intent_for("1", &alone), Some(Intent::Alone));
        assert_eq!(intent_for("2", &alone), None);
        assert_eq!(intent_for("1", &launch(ID)), Some(Intent::Trainer));
        assert_eq!(intent_for("1", &launch("")), None, "an older build wrote no play");
    }
}
