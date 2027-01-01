## ゲームとトレーナー
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>ライブラリにゲームが出てこない</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[ライブラリの絞り込み](Games-and-trainers.md#find-a-missing-game)を確認し、必要なら **+ 追加** でゲームの `.exe` を選んでください。

</details>

<details>
<summary>ゲーム起動中なのに「ゲームの起動待ち」のまま</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

選択中のゲーム・ストア・エディションが実際に起動したものと一致しているか確認してください。ランチャーやMODマネージャー経由で起動した場合は、ゲームのメインメニューまで待ってください。**プロセスを選択** が出たらゲーム本体を選びます。

</details>

<details>
<summary>ゲーム更新後にチート項目が効かない</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

[トレーナーのバージョン](Games-and-trainers.md#pick-a-wand-trainer)を確認してください。ゲームを再起動してその項目だけ試します。次にImpulseを閉じて、同じトレーナーをWandで、または同じテーブルをCheat Engineで試してください。そこでも効かない場合は作成者へ連絡してください。

</details>

<details>
<summary>ゲームが落ちる・音が出ない・応答なしになる</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

[オーバーレイをOFF](Overlay.md#turn-off-the-overlay)にし、他のチート項目も付けずに[チート項目なしで起動](Games-and-trainers.md#start-the-game-first)してみてください。後付けのアタッチに対応したトレーナーなら、メインメニューに着いてから **アタッチ** を押してください。

</details>

<details>
<summary>ホットキーが効かない</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

チート項目用ならトレーナーが動いているか確認します。**設定 > ホットキー** でホットキーがONになっていることを確認してください。**有効範囲** が **ゲーム内** の場合はゲームが最前面にある必要があります。2つの項目でキーが被っているときは[ホットキーを変更](Hotkeys-and-collections.md)してください。

</details>

<details>
<summary>オーバーレイが表示されない</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

**設定 > オーバーレイ > モード** とゲームページの **⋯ > オーバーレイモード** を確認してください。どちらも **OFF** でないなら、ボーダーレスウィンドウにするか[オーバーレイモードを変更](Overlay.md#which-mode-should-i-use)してみてください。

[オーバーレイは開くのにマップピンが出ない](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>アタッチ後にゲームがセーブできなくなる</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

セキュリティソフトのランサムウェア保護履歴で、セーブがブロックされていないか確認してください。記録されたファイルとアプリ名を控えます。保護機能自体を切ったり、ゲームフォルダ全体を除外したりはしないでください。

</details>

<details>
<summary>「保存」がONなのに値が元に戻る</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

起動前に[保存済み](Hotkeys-and-collections.md#restore-mods-next-time)を確認してください。トレーナーによっては特定のチート項目を復元できません。スライダーなら代わりに[値設定のホットキー](Hotkeys-and-collections.md#switch-between-two-values)をお試しください。

</details>

## ログインとアップデート
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>違うWandアカウントが読み込まれた</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

お使いのビルドで **設定 > ソース** に **Wand** タブがある場合は、そこで **ログアウト** してから使いたいアカウントで **ログイン** してください。Wandアプリ側のログイン状態は維持されます。

</details>

<details>
<summary>Google連携でWandを使っていてパスワードがない</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Wandのログイン画面で **パスワードをお忘れですか？** を選び、Wand用パスワードを設定してください。Googleのパスワードは入力しないでください。

</details>

<details>
<summary>セキュリティチェックやコンポーネントのダウンロードに失敗する</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

**WebView2 Runtime** が不足していると表示されたら、インストールしてImpulseを開き直してください。ダウンロードエラーの場合は、通信状況と **設定 > アプリ > プロキシ** を確認します。解決しない場合は正確なメッセージとログを添えて報告してください。

</details>

<details>
<summary>アップデートをダウンロードしたのにバージョンが変わらない</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

アップデートはImpulseを終了したときに適用されます。ウィンドウを閉じても隠れるだけの場合は、トレイアイコンを右クリックして **終了** を選び、開き直してください。

</details>

## スマートフォン接続
<!-- en: phone-connection 78501caf -->

- 同じ信頼できるネットワークに接続してください。ゲストWi-Fiは端末同士を遮断することがあります。
- **リモート操作パネル > ネットワーク** で、スマホから到達できるアドレスを選びます。Tailscaleを使うならTailscaleのアドレスを選んでください。
- Windowsファイアウォールがブロックする場合は、信頼できるプライベートネットワーク上でのみ **ファイアウォールで許可** を使ってください。
- [新しいQRコードを読み取ってください](Remote-panel.md)。各コードは1回限り有効で、5分ごとに更新されます。

## ダウンロードを検証する
<!-- en: verify-your-download d663faa2 -->

[公式リリース](https://github.com/tweak-for-me/impulse/releases/latest)から `Impulse.zip` を入手してください。アーカイブはGitHub Actionsでビルドされます。[イミュータブルリリース](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases)では、公開後のタグとアセットは差し替えられません。

[GitHub CLI](https://cli.github.com/) がインストールされていれば、アーカイブを置いたフォルダで次を実行します。

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

一致すれば公開済みのアーカイブであることが確認できます。ただしファイルの安全性そのものや、別途ダウンロードしたトレーナーの検証にはなりません。セキュリティソフトの警告が気になるときは隔離したままにし、ベンダーへ調査を依頼してください。

## バグを報告する
<!-- en: report-a-bug 13fee4da -->

[最新リリース](https://github.com/tweak-for-me/impulse/releases/latest)を確認してください。ステータスバーの **ログ > フォルダ** を開き、`impulse.log` の全文を[バグ報告](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)に添付します。ゲームのバージョン、ストア、起動方法、併用ツール、再現手順も書いてください。

添付前に個人情報が含まれていないか確認してください。パスワード、トークン、ペアリングコードは絶対に投稿しないでください。[セキュリティ上の問題は非公開で報告してください](https://github.com/tweak-for-me/impulse/security/policy)。
