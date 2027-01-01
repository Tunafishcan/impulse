## Windows masaüstü
<!-- en: windows-desktop bdf58a23 -->

[rustup](https://rustup.rs/), MSVC C++ derleme araçları, Windows SDK (`fxc.exe` ve `rc.exe`), Node.js 24.15 veya üzeri ve pnpm kur.

[Impulse](https://github.com/tweak-for-me/impulse) ve [tweak-ui](https://github.com/tweak-for-me/tweak-ui) depolarını aynı üst klasöre klonla. `Cargo.toml` dosyası `../impulse-overlay` yoluna başvuruyorsa [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) deposunu da onların yanına klonla.

Impulse klasöründen çalıştır:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

Çalıştırılabilir dosya `target\release\Impulse.exe` konumundadır. Oyun içi overlay'in DLL'leri hazır sürümdeki gibi indirilir; çalıştırılabilir dosyanın yanına koyduğun DLL'ler varsa onlar kullanılır.

Biçimlendirme, Clippy, testler ve panel kontrolleri için depo kök dizininde `.\scripts\check.ps1` çalıştır.

## Android uzaktan kontrol
<!-- en: android-remote 4d3c78c9 -->

JDK 17 veya üzeri ile Android SDK Platform 37 kur. `ANDROID_HOME` değişkenini Android SDK dizinine ayarla.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
