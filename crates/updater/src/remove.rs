//! Removing Impulse from this PC: a temporary copy of the executable outlives it, removes its data and the executable,
//! and goes itself.

use std::{
    env,
    ffi::{OsStr, OsString},
    fs::{self, File, OpenOptions},
    io::{self, ErrorKind},
    os::windows::{ffi::OsStrExt, fs::OpenOptionsExt, io::AsRawHandle, process::CommandExt},
    path::{Path, PathBuf},
    process::{self, Command, Stdio},
    ptr, thread,
    time::{Duration, Instant},
};

use anyhow::{Context, Result, ensure};
use windows_sys::{
    Win32::{
        Foundation::{GENERIC_READ, GENERIC_WRITE, HANDLE_FLAG_INHERIT, SetHandleInformation},
        Storage::FileSystem::{DELETE, FILE_FLAG_DELETE_ON_CLOSE, FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE},
        System::Threading::CREATE_NO_WINDOW,
        UI::WindowsAndMessaging::{IDRETRY, MB_ICONWARNING, MB_RETRYCANCEL, MB_SETFOREGROUND, MessageBoxW},
    },
    core::w,
};

use crate::install::beside;

/// The copy's flag, followed by the pid it waits for, the executable to remove and what to say of a file in use.
const REMOVE: &str = "--remove";
/// How long files may stay in use after Impulse quit: its browser processes end after it.
const PATIENCE: Duration = Duration::from_secs(15);
const PAUSE: Duration = Duration::from_millis(250);

/// The copy, not started yet. Windows deletes it once the last handle to it closes, dropped here or at its own end.
pub struct Remover {
    exe: PathBuf,
    copy: PathBuf,
    held: File,
}

impl Remover {
    pub fn new(exe: &Path) -> Result<Self> {
        let copy = env::temp_dir().join(format!("impulse-remove-{}.exe", process::id()));
        let mut from = File::open(exe).context("read the executable")?;
        let mut to = OpenOptions::new()
            .access_mode(GENERIC_WRITE)
            .create_new(true)
            .write(true)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_DELETE)
            .open(&copy)
            .context("make the temporary copy")?;
        // Before the copy runs: a running executable cannot be marked for deletion.
        let held = OpenOptions::new()
            .access_mode(GENERIC_READ | DELETE)
            .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE)
            .custom_flags(FILE_FLAG_DELETE_ON_CLOSE)
            .open(&copy)
            .context("hold the temporary copy")?;
        io::copy(&mut from, &mut to).context("write the temporary copy")?;
        Ok(Self { exe: exe.to_owned(), copy, held })
    }

    /// Starts the copy, which waits for this process to end; `in_use` is what it says over the path of a file it cannot
    /// remove.
    pub fn start(self, in_use: &str) -> Result<()> {
        // SAFETY: a live handle of ours.
        let shared = unsafe { SetHandleInformation(self.held.as_raw_handle(), HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT) };
        ensure!(shared != 0, "the temporary copy's handle is not shared: {}", io::Error::last_os_error());
        let mut command = Command::new(&self.copy);
        // Not in a folder that is to go.
        command.arg(REMOVE).arg(process::id().to_string()).arg(&self.exe).arg(in_use).current_dir(env::temp_dir());
        // Not waited for: it outlives this process.
        drop(command.spawn().context("start the temporary copy")?);
        Ok(())
    }
}

/// What a copy was started to remove.
#[derive(Debug, PartialEq)]
pub struct Removal {
    /// The Impulse that is quitting.
    pub pid: u32,
    exe: PathBuf,
    in_use: String,
}

/// The removal `args` name, when this process is a copy that `Remover` started.
pub fn removal(mut args: impl Iterator<Item = OsString>) -> Option<Removal> {
    args.find(|arg| arg == REMOVE)?;
    let pid = args.next()?.to_str()?.parse().ok()?;
    Some(Removal { pid, exe: args.next()?.into(), in_use: args.next()?.into_string().ok()? })
}

impl Removal {
    /// Removes the folder `data`, then the executable: with data left, Impulse can still be opened to try again. What
    /// stays in use is the user's to free, and they may leave it.
    pub fn run(&self, data: &Path) {
        let left = || {
            if settled(|| Ok(disk::erase(data)?)).is_err() {
                return Some(data);
            }
            settled(|| self.erase()).is_err().then_some(self.exe.as_path())
        };
        while left().is_some_and(|path| self.again(path)) {}
    }

    fn erase(&self) -> Result<()> {
        if self.exe.try_exists()? {
            ensure!(same(&self.exe, &env::current_exe()?)?, "another executable is in its place");
        }
        for path in [beside(&self.exe, ".old"), beside(&self.exe, ".new"), self.exe.clone()] {
            match fs::remove_file(path) {
                Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
                _ => {}
            }
        }
        Ok(())
    }

    /// Asks the user to free `path`. `false`: they leave it.
    fn again(&self, path: &Path) -> bool {
        let said: Vec<u16> = OsStr::new(&format!("{}\n\n{}", self.in_use, path.display())).encode_wide().chain([0]).collect();
        // SAFETY: NUL-terminated strings that outlive the call; no window owns it.
        let answer =
            unsafe { MessageBoxW(ptr::null_mut(), said.as_ptr(), w!("Impulse"), MB_RETRYCANCEL | MB_ICONWARNING | MB_SETFOREGROUND) };
        answer == IDRETRY
    }

    /// The last this copy does: a small program of Windows' takes over the handle that deletes the copy and ends after it.
    pub fn vanish(self) {
        let ping = PathBuf::from(env::var_os("SystemRoot").unwrap_or_default()).join(r"System32\ping.exe");
        let mut command = Command::new(ping);
        command.args(["-n", "3", "127.0.0.1"]).creation_flags(CREATE_NO_WINDOW);
        // Nobody is left to tell: a copy in the temporary folder is all that stays.
        let _ = command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
    }
}

/// `work`, tried again while files are in use, `PATIENCE` at most.
fn settled(work: impl Fn() -> Result<()>) -> Result<()> {
    let start = Instant::now();
    loop {
        match work() {
            Err(_) if start.elapsed() < PATIENCE => thread::sleep(PAUSE),
            done => return done,
        }
    }
}

/// Whether two files hold the same bytes.
fn same(a: &Path, b: &Path) -> io::Result<bool> {
    Ok(fs::metadata(a)?.len() == fs::metadata(b)?.len() && fs::read(a)? == fs::read(b)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Option<Removal> {
        removal(list.iter().map(OsString::from))
    }

    #[test]
    fn a_removal_is_read_whole_or_not_at_all() {
        let read = args(&["--remove", "42", r"C:\My Apps\Impulse.exe", "In use."]).unwrap();
        assert_eq!(read, Removal { pid: 42, exe: r"C:\My Apps\Impulse.exe".into(), in_use: "In use.".into() });
        for broken in [&[][..], &["--remove"], &["--remove", "x", "a.exe", "y"], &["--remove", "42", "a.exe"]] {
            assert_eq!(args(broken), None, "{broken:?}");
        }
    }

    #[test]
    fn only_the_executable_this_one_was_copied_from_goes() {
        let temp = tempfile::tempdir().unwrap();
        let exe = temp.path().join("Impulse.exe");
        let removal = Removal { pid: 0, exe: exe.clone(), in_use: String::new() };
        fs::write(&exe, "another").unwrap();
        assert!(removal.erase().is_err());
        assert!(exe.exists());
        fs::copy(env::current_exe().unwrap(), &exe).unwrap();
        fs::write(temp.path().join("Impulse.exe.old"), "old").unwrap();
        fs::write(temp.path().join("theirs.txt"), "x").unwrap();
        removal.erase().unwrap();
        let left: Vec<_> = fs::read_dir(temp.path()).unwrap().map(|entry| entry.unwrap().file_name()).collect();
        assert_eq!(left, ["theirs.txt"]);
        removal.erase().unwrap();
    }

    #[test]
    fn a_copy_that_is_not_started_goes() {
        let remover = Remover::new(&env::current_exe().unwrap()).unwrap();
        let copy = remover.copy.clone();
        assert!(same(&copy, &remover.exe).unwrap());
        drop(remover);
        assert!(!copy.exists());
    }
}
