## Desktop Windows
<!-- en: windows-desktop bdf58a23 -->

Instale o [rustup](https://rustup.rs/), as ferramentas de build C++ do MSVC, o Windows SDK (`fxc.exe` e `rc.exe`), Node.js 24.15 ou mais recente e pnpm.

Clone [Impulse](https://github.com/tweak-for-me/impulse) e [tweak-ui](https://github.com/tweak-for-me/tweak-ui) na mesma pasta pai. Se o `Cargo.toml` referenciar `../impulse-overlay`, clone também o [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) ao lado deles.

Dentro da pasta do Impulse:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

O executável sai em `target\release\Impulse.exe`. As DLLs do overlay no jogo são baixadas como em uma release; se você colocar DLLs ao lado do executável, elas são usadas no lugar.

Na raiz do repositório, rode `.\scripts\check.ps1` para formatação, Clippy, testes e verificações do painel.

## Remoto Android
<!-- en: android-remote 4d3c78c9 -->

Instale o JDK 17 ou mais recente e o Android SDK Platform 37. Defina `ANDROID_HOME` como a pasta do Android SDK.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
