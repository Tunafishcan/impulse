## Windows desktop

Install [rustup](https://rustup.rs/), the MSVC C++ build tools, the Windows SDK (`fxc.exe` and `rc.exe`), Node.js 24.15 or newer and pnpm.

Clone [Impulse](https://github.com/tweak-for-me/impulse) and [tweak-ui](https://github.com/tweak-for-me/tweak-ui) into the same parent folder. If `Cargo.toml` references `../impulse-overlay`, clone [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) beside them too.

From the Impulse checkout:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

The executable is `target\release\Impulse.exe`. The in-game overlay's DLLs are downloaded as in a release; DLLs you put beside the executable are used instead.

From the repository root, run `.\scripts\check.ps1` for formatting, Clippy, tests and panel checks.

## Android remote

Install JDK 17 or newer and Android SDK Platform 37. Set `ANDROID_HOME` to the Android SDK directory.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
