## Windows 桌面端
<!-- en: windows-desktop bdf58a23 -->

安装 [rustup](https://rustup.rs/)、MSVC C++ 生成工具、Windows SDK（含 `fxc.exe` 和 `rc.exe`）、Node.js 24.15 或更高版本，以及 pnpm。

将 [Impulse](https://github.com/tweak-for-me/impulse) 和 [tweak-ui](https://github.com/tweak-for-me/tweak-ui) 克隆到同一个父目录。如果 `Cargo.toml` 引用了 `../impulse-overlay`，也把 [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) 克隆到同级目录。

在 Impulse 仓库目录中运行：

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

生成的可执行文件为 `target\release\Impulse.exe`。游戏内悬浮窗的 DLL 会与正式版一样自动下载；如果可执行文件旁边已有 DLL，则会直接使用本地文件。

在仓库根目录运行 `.\scripts\check.ps1`，可执行代码格式化、Clippy 检查、测试和面板检查。

## Android 远程端
<!-- en: android-remote 4d3c78c9 -->

安装 JDK 17 或更高版本及 Android SDK Platform 37，并将 `ANDROID_HOME` 设为 Android SDK 目录。

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
