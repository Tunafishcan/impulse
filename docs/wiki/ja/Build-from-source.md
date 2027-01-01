## Windowsデスクトップ版
<!-- en: windows-desktop bdf58a23 -->

[rustup](https://rustup.rs/)、MSVC C++ビルドツール、Windows SDK（`fxc.exe` と `rc.exe`）、Node.js 24.15以降、pnpmをインストールします。

[Impulse](https://github.com/tweak-for-me/impulse) と [tweak-ui](https://github.com/tweak-for-me/tweak-ui) を同じ親フォルダにクローンします。`Cargo.toml` が `../impulse-overlay` を参照している場合は、[impulse-overlay](https://github.com/tweak-for-me/impulse-overlay) も同じ場所にクローンしてください。

Impulseのリポジトリルートから以下を実行します。

```powershell
.\scripts\panel.ps1
cargo build --release --locked
```

実行ファイルは `target\release\Impulse.exe` に出力されます。ゲーム内オーバーレイのDLLはリリース版と同様にダウンロードされますが、実行ファイルと同じ場所に置いたDLLがあればそちらが使われます。

リポジトリルートで `.\scripts\check.ps1` を実行すると、フォーマット、Clippy、テスト、パネルのチェックが行われます。

## Androidリモートアプリ
<!-- en: android-remote 4d3c78c9 -->

JDK 17以降とAndroid SDK Platform 37をインストールし、`ANDROID_HOME` にAndroid SDKのディレクトリを設定します。

```powershell
.\android\gradlew.bat -p android assembleDebug testDebugUnitTest lintDebug
```
