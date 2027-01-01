## Windows
<!-- en: windows-desktop bdf58a23 -->

Zainstaluj [rustup](https://rustup.rs/), narzędzia kompilacji C++ MSVC, Windows SDK (`fxc.exe` i `rc.exe`), Node.js 24.15 lub nowszy oraz pnpm.

Sklonuj repozytoria [Impulse](https://github.com/tweak-for-me/impulse) i [tweak-ui](https://github.com/tweak-for-me/tweak-ui) do tego samego folderu nadrzędnego. Jeśli `Cargo.toml` wskazuje na `../impulse-overlay`, sklonuj obok nich także [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay).

Z katalogu repozytorium Impulse:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

Plik wykonywalny to `target\release\Impulse.exe`. Pliki DLL nakładki w grze pobierają się tak samo jak w wydaniu; zamiast nich mogą zostać użyte pliki DLL umieszczone obok pliku wykonywalnego.

Z katalogu głównego repozytorium uruchom `.\scripts\check.ps1`, aby sprawdzić formatowanie, Clippy, testy i panel.

## Panel zdalny na Androida
<!-- en: android-remote 4d3c78c9 -->

Zainstaluj JDK 17 lub nowszy oraz Android SDK Platform 37. Ustaw `ANDROID_HOME` na katalog Android SDK.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
