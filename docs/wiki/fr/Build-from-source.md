## Windows (application de bureau)
<!-- en: windows-desktop bdf58a23 -->

Installez [rustup](https://rustup.rs/), les outils de compilation MSVC C++, le SDK Windows (`fxc.exe` et `rc.exe`), Node.js 24.15 ou plus récent et pnpm.

Clonez [Impulse](https://github.com/tweak-for-me/impulse) et [tweak-ui](https://github.com/tweak-for-me/tweak-ui) dans le même dossier parent. Si `Cargo.toml` référence `../impulse-overlay`, clonez aussi [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) à côté.

Depuis le dépôt Impulse :

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

L'exécutable généré est `target\release\Impulse.exe`. Les DLL de l'overlay en jeu sont téléchargées comme dans la version distribuée ; des DLL placées à côté de l'exécutable sont utilisées à la place.

Depuis la racine du dépôt, lancez `.\scripts\check.ps1` pour le formatage, Clippy, les tests et les vérifications du panneau.

## Télécommande Android
<!-- en: android-remote 4d3c78c9 -->

Installez JDK 17 ou plus récent et Android SDK Platform 37. Définissez `ANDROID_HOME` vers le dossier du SDK Android.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
