use std::path::PathBuf;

use client::library::GameId;
use gpui_kit::App;
use model::Origin;

/// What Impulse does beside a game. Start game wants nothing of it, so it has none.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Intent {
    Trainer,
    /// No trainer: the overlay, the user's maps and their pins.
    Alone,
}

/// The game a launcher's wrapper handed to Impulse (`--game`), not started yet: `start` starts it and ends Impulse
/// with it.
pub struct Hosted {
    pub exe: PathBuf,
    pub intent: Intent,
    pub start: Box<dyn FnOnce(&mut App) -> bool>,
}

/// The game a start continues, as `app` names it.
pub enum Pending {
    /// By id: a restart as administrator.
    Game(GameId),
    /// By id, already started: the library left it to `HandOver`.
    UnderWay(GameId),
    /// By its executable: a launcher's wrapper started Impulse in the game's place; the library says which game it is.
    Exe(PathBuf),
}

/// Leaves a game's start to what opened Impulse as a library: it opens Impulse again beside the game, for the same intent.
pub type HandOver = Box<dyn Fn(&Origin, &GameId, Intent) -> anyhow::Result<()>>;

/// What `app` knows of administrator rights: a game run as administrator is attached only by an Impulse that runs as one.
pub struct Elevation {
    /// Impulse runs as administrator.
    pub elevated: bool,
    /// What this start continues, once the library lists the game.
    pub resume: Option<(Pending, Intent)>,
    /// Started once the startup notices before the update's let it, then resumed as `resume` is.
    pub hosted: Option<Hosted>,
    /// Under Wine, in a prefix of the library's own, where no game starts.
    pub hand_over: Option<HandOver>,
    /// Starts Impulse again as administrator to go on with the game (blocking: UAC's prompt); `false` when the user declined.
    pub restart: fn(&GameId, Intent) -> anyhow::Result<bool>,
}
