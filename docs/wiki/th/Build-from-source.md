## เดสก์ท็อป Windows
<!-- en: windows-desktop bdf58a23 -->

ติดตั้ง [rustup](https://rustup.rs/), เครื่องมือ build ของ MSVC C++, Windows SDK (`fxc.exe` และ `rc.exe`), Node.js 24.15 ขึ้นไป และ pnpm

โคลน [Impulse](https://github.com/tweak-for-me/impulse) และ [tweak-ui](https://github.com/tweak-for-me/tweak-ui) ไว้ในโฟลเดอร์แม่เดียวกัน หาก `Cargo.toml` อ้างอิง `../impulse-overlay` ให้โคลน [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) ไว้ข้างๆ ด้วย

จากโฟลเดอร์ Impulse:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

ไฟล์โปรแกรมที่ได้คือ `target\release\Impulse.exe` ไฟล์ DLL ของโอเวอร์เลย์ในเกมจะถูกดาวน์โหลดเหมือนรุ่นรีลีส หากคุณวาง DLL ไว้ข้างไฟล์โปรแกรม ระบบจะใช้ไฟล์นั้นแทน

จากโฟลเดอร์หลักของรีโพซิทอรี รัน `.\scripts\check.ps1` เพื่อตรวจการจัดรูปแบบ, Clippy, การทดสอบ และการตรวจสอบแผงรีโมต

## รีโมต Android
<!-- en: android-remote 4d3c78c9 -->

ติดตั้ง JDK 17 ขึ้นไป และ Android SDK Platform 37 ตั้งค่า `ANDROID_HOME` ให้ชี้ไปยังโฟลเดอร์ Android SDK

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
