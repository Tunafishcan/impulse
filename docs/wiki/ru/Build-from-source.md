## Windows (настольное приложение)
<!-- en: windows-desktop bdf58a23 -->

Установите [rustup](https://rustup.rs/), инструменты сборки MSVC C++, Windows SDK (`fxc.exe` и `rc.exe`), Node.js 24.15 или новее и pnpm.

Склонируйте [Impulse](https://github.com/tweak-for-me/impulse) и [tweak-ui](https://github.com/tweak-for-me/tweak-ui) в одну общую папку. Если в `Cargo.toml` указан `../impulse-overlay`, склонируйте рядом и [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay).

Из папки репозитория Impulse выполните:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

Исполняемый файл появится в `target\release\Impulse.exe`. DLL для внутриигрового оверлея скачиваются так же, как в релизе; если положить их рядом с `.exe`, будут использоваться они.

Из корня репозитория запустите `.\scripts\check.ps1` для проверки форматирования, Clippy, тестов и пульта.

## Android (пульт)
<!-- en: android-remote 4d3c78c9 -->

Установите JDK 17 или новее и Android SDK Platform 37. Укажите путь к каталогу Android SDK в переменной `ANDROID_HOME`.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
