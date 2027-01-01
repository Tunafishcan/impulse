## Desktop Windows
<!-- en: windows-desktop bdf58a23 -->

Instal [rustup](https://rustup.rs/), MSVC C++ build tools, Windows SDK (`fxc.exe` dan `rc.exe`), Node.js 24.15 atau lebih baru, serta pnpm.

Clone [Impulse](https://github.com/tweak-for-me/impulse) dan [tweak-ui](https://github.com/tweak-for-me/tweak-ui) ke dalam folder induk yang sama. Jika `Cargo.toml` merujuk ke `../impulse-overlay`, clone juga [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) di sebelahnya.

Dari folder hasil clone Impulse:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

File yang dihasilkan adalah `target\release\Impulse.exe`. DLL overlay dalam game akan diunduh seperti pada versi rilis; DLL yang Anda taruh di sebelah executable akan digunakan sebagai gantinya.

Dari folder utama repositori, jalankan `.\scripts\check.ps1` untuk pemformatan, Clippy, pengujian, dan pemeriksaan panel.

## Remote Android
<!-- en: android-remote 4d3c78c9 -->

Instal JDK 17 atau lebih baru dan Android SDK Platform 37. Atur `ANDROID_HOME` ke direktori Android SDK.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
