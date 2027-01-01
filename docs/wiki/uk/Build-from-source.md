## Windows
<!-- en: windows-desktop bdf58a23 -->

Встановіть [rustup](https://rustup.rs/), інструменти збірки MSVC C++, Windows SDK (`fxc.exe` і `rc.exe`), Node.js 24.15 або новішої версії та pnpm.

Клонуйте [Impulse](https://github.com/tweak-for-me/impulse) і [tweak-ui](https://github.com/tweak-for-me/tweak-ui) в одну спільну папку. Якщо `Cargo.toml` посилається на `../impulse-overlay`, клонуйте поруч і [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay).

З папки Impulse виконайте:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

Готовий виконуваний файл: `target\release\Impulse.exe`. DLL-файли оверлея у грі завантажуються так само, як у релізі, але файли, які ви покладете поруч із ним, матимуть пріоритет.

З кореня репозиторію запустіть `.\scripts\check.ps1`, щоб виконати перевірку форматування, Clippy, тести й перевірки пульта.

## Пульт для Android
<!-- en: android-remote 4d3c78c9 -->

Встановіть JDK 17 або новішої версії та Android SDK Platform 37. Задайте шлях до папки Android SDK у змінній `ANDROID_HOME`.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
