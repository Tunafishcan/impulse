## Escritorio de Windows
<!-- en: windows-desktop bdf58a23 -->

Instala [rustup](https://rustup.rs/), las herramientas de compilación C++ de MSVC, el SDK de Windows (`fxc.exe` y `rc.exe`), Node.js 24.15 o posterior y pnpm.

Clona [Impulse](https://github.com/tweak-for-me/impulse) y [tweak-ui](https://github.com/tweak-for-me/tweak-ui) en la misma carpeta padre. Si `Cargo.toml` hace referencia a `../impulse-overlay`, clona también [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) junto a ellos.

Desde la copia de Impulse:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

El ejecutable es `target\release\Impulse.exe`. Las DLL del overlay en juego se descargan como en una versión publicada; si colocas DLL junto al ejecutable, se usarán esas.

Desde la raíz del repositorio, ejecuta `.\scripts\check.ps1` para formato, Clippy, pruebas y comprobaciones del panel.

## Panel remoto en Android
<!-- en: android-remote 4d3c78c9 -->

Instala JDK 17 o posterior y Android SDK Platform 37. Define `ANDROID_HOME` con la ruta del directorio de Android SDK.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
