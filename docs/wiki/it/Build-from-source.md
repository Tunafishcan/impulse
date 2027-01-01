## Windows desktop
<!-- en: windows-desktop bdf58a23 -->

Installa [rustup](https://rustup.rs/), gli strumenti di compilazione C++ MSVC, Windows SDK (`fxc.exe` e `rc.exe`), Node.js 24.15 o successivo e pnpm.

Clona [Impulse](https://github.com/tweak-for-me/impulse) e [tweak-ui](https://github.com/tweak-for-me/tweak-ui) nella stessa cartella principale. Se `Cargo.toml` fa riferimento a `../impulse-overlay`, clona anche [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) accanto a loro.

Dalla cartella di Impulse:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

L'eseguibile si trova in `target\release\Impulse.exe`. Le DLL dell'overlay in gioco vengono scaricate come in una release; eventuali DLL messe accanto all'eseguibile hanno la precedenza.

Dalla radice del repository, esegui `.\scripts\check.ps1` per formattazione, Clippy, test e controlli del pannello.

## App Android per il pannello remoto
<!-- en: android-remote 4d3c78c9 -->

Installa JDK 17 o successivo e Android SDK Platform 37. Imposta `ANDROID_HOME` sulla cartella dell'Android SDK.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
