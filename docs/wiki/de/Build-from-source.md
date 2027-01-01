## Windows-Desktop
<!-- en: windows-desktop bdf58a23 -->

Installiere [rustup](https://rustup.rs/), die MSVC C++-Buildtools, das Windows SDK (`fxc.exe` und `rc.exe`), Node.js 24.15 oder neuer sowie pnpm.

Klone [Impulse](https://github.com/tweak-for-me/impulse) und [tweak-ui](https://github.com/tweak-for-me/tweak-ui) in denselben übergeordneten Ordner. Wenn `Cargo.toml` auf `../impulse-overlay` verweist, klone auch [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) daneben.

Führe im Impulse-Ordner Folgendes aus:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

Die ausführbare Datei liegt unter `target\release\Impulse.exe`. Die DLLs für das In-Game-Overlay werden wie in einem Release heruntergeladen; eigene DLLs neben der ausführbaren Datei haben Vorrang.

Für Formatierung, Clippy, Tests und Panel-Prüfungen führst du im Repository-Stammordner `.\scripts\check.ps1` aus.

## Android-Remote
<!-- en: android-remote 4d3c78c9 -->

Installiere JDK 17 oder neuer und Android SDK Platform 37. Setze `ANDROID_HOME` auf das Android-SDK-Verzeichnis.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
