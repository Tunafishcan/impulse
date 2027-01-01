<!-- en: top f85f7041 -->

実験的な機能です。Flatpak版ではなく、ディストリビューションのSteamを使ってください。Steamを一度起動しておきます。`curl` と、`unzip`・`python3`・`bsdtar` のいずれかをインストールしてください。

## インストール
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## いつものProton設定を維持する
<!-- en: keep-your-usual-proton-settings e175346c -->

**Impulse 0.16.0以降が必要です。** 以前にインストールしている場合は、上のインストールコマンドをもう一度実行してください。

Impulseの互換ツールや起動オプションは不要です。アプリメニューから **Impulse** を開くか、次を実行してください。

```sh
~/.local/bin/impulse-proton attach
```

- **すでにプレイ中の場合：** Impulseでゲームを選び、**アタッチ** をクリックします。直前に起動したゲームと同じProtonバージョンとプレフィックスが使われます。
- **ゲーム未起動の場合：** ImpulseのライブラリでSteamゲームを選び、**起動 + アタッチ** をクリックします。Steamがゲームを起動し、そのプレフィックス内でImpulseが開き直されます。

独自のランチャーがあるゲームは、先にSteamで起動してください。ゲームのメインメニューが表示されてからImpulseを開きます。

## ゲームと一緒にImpulseを自動起動する
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Steamを再起動します。ゲームを右クリックして **プロパティ** を開き、次の **どちらか一方** を選んでください。

- **一般 > 起動オプション：** 選択中のProtonバージョンを維持するには `~/.local/bin/impulse-proton %command%` と入力します。
- **互換性：** **特定のSteam Play互換ツールの使用を強制する** をONにし、**Impulse** を選択します。

Steamでゲームを起動し、[初回起動](First-launch.md)の案内に従ってください。ゲームを終了するとImpulseも閉じます。

<details>
<summary>すべてのSteamゲームでImpulseを使う</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

**Steam > 設定 > 互換性** で、**デフォルトの互換ツール** を **Impulse** に設定します。Linuxネイティブ版があるゲームでWindows版を動かすには、そのゲーム個別の **互換性** 設定でProtonベースのツールを選んでください。

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Impulseを選択したSteamの互換性設定" width="560">

</details>

<details>
<summary>インストール先とアップデート</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

インストーラーはスクリプトを `~/.local/bin` に、Impulse本体を `~/.local/share/impulse` に配置します。初回起動時のWebView2インストールには数分かかることがあります。Impulseは自動更新されます。スクリプトを更新するには、インストールコマンドを再実行してください。

</details>

<details>
<summary>トラブルシューティング</summary>
<!-- en: troubleshooting 6126846b -->

- **ゲームが検出されない：** SteamがProton経由でWindows版を実行しているか確認してください。ゲーム自体を直接起動する必要があるトレーナーはProtonでは動作しません。
- **Protonのバージョンを指定する：** 互換ツールに **Impulse** を選んだ状態で、ゲームの起動オプションに `IMPULSE_PROTON="Proton 10.0" %command%` と設定します。名前は必要に応じて書き換えてください。
- **オーバーレイが利用できない：** Protonが対応しているのは[ゲーム内](Overlay.md)モードだけです。スマートフォンまたはSteamのブラウザ（**Shift+Tab**）から[リモート操作パネル](Remote-panel.md)をお試しください。
- **動画がカラーバーになる：** `steam steam://unlockh264/` を実行し、Steamを再起動してゲームを起動し直してください。
- **NTFS：** Steamツールは新しいプレフィックスを `~/.local/share/impulse/compatdata` に移動できます。exFATの場合は、ゲームをLinuxのドライブへ移動してください。

</details>
