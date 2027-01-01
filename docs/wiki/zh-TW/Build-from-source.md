## Windows 桌面版
<!-- en: windows-desktop bdf58a23 -->

安裝 [rustup](https://rustup.rs/)、MSVC C++ 建置工具、Windows SDK（`fxc.exe` 與 `rc.exe`）、Node.js 24.15 或更新版本，以及 pnpm。

將 [Impulse](https://github.com/tweak-for-me/impulse) 與 [tweak-ui](https://github.com/tweak-for-me/tweak-ui) clone 到同一個上層資料夾。如果 `Cargo.toml` 參照了 `../impulse-overlay`，也請一併將 [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) clone 到旁邊。

在 Impulse 專案資料夾中執行：

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

執行檔會位於 `target\release\Impulse.exe`。遊戲內嵌重疊介面的 DLL 預設會如正式版一樣自動下載；若您自行將 DLL 放在執行檔旁邊，則會優先使用本機檔案。

在儲存庫根目錄執行 `.\scripts\check.ps1`，即可進行格式檢查、Clippy、測試與遠端面板檢查。

## Android 遠端應用程式
<!-- en: android-remote 4d3c78c9 -->

安裝 JDK 17 或更新版本與 Android SDK Platform 37，並將 `ANDROID_HOME` 指向 Android SDK 目錄。

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
