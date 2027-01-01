## Windows 데스크톱
<!-- en: windows-desktop bdf58a23 -->

[rustup](https://rustup.rs/), MSVC C++ 빌드 도구, Windows SDK(`fxc.exe` 및 `rc.exe`), Node.js 24.15 이상, pnpm을 설치하세요.

[Impulse](https://github.com/tweak-for-me/impulse)와 [tweak-ui](https://github.com/tweak-for-me/tweak-ui)를 같은 상위 폴더에 클론하세요. `Cargo.toml`이 `../impulse-overlay`를 참조한다면 [impulse-overlay](https://github.com/tweak-for-me/impulse-overlay)도 같은 위치에 클론하세요.

Impulse 저장소 폴더에서 실행하세요:

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

실행 파일은 `target\release\Impulse.exe`에 생성됩니다. 인게임 오버레이 DLL은 릴리스와 마찬가지로 다운로드되며, 실행 파일 옆에 직접 둔 DLL이 있으면 그것을 대신 사용합니다.

저장소 루트에서 `.\scripts\check.ps1`을 실행하면 포맷, Clippy, 테스트, 패널 검사가 진행됩니다.

## Android 원격 앱
<!-- en: android-remote 4d3c78c9 -->

JDK 17 이상과 Android SDK Platform 37을 설치하세요. `ANDROID_HOME`을 Android SDK 디렉터리로 설정하세요.

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
