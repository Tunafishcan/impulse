<!-- en: top f85f7041 -->

此功能仍在實驗階段。請使用系統發行版套件庫提供的 Steam，不要使用 Flatpak 版本。請先啟動過一次 Steam，並安裝 `curl` 以及 `unzip`、`python3` 或 `bsdtar` 其中之一。

## 安裝
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## 保留您原本的 Proton 設定
<!-- en: keep-your-usual-proton-settings e175346c -->

**需要 Impulse 0.16.0。** 如果先前已安裝過 Impulse，請重新執行一次安裝指令。

您不需要使用 Impulse 相容性工具，也不必設定任何啟動選項。直接從應用程式選單開啟 **Impulse**，或執行：

```sh
~/.local/bin/impulse-proton attach
```

- **遊戲已經在執行？** 在 Impulse 中選取該遊戲，然後按一下 **附加**。Impulse 會沿用最近啟動的遊戲所使用的 Proton 版本與 prefix。
- **還沒啟動遊戲？** 在 Impulse 遊戲庫中挑選一款 Steam 遊戲，然後按一下 **啟動 + 附加**。Steam 會啟動遊戲，Impulse 則會在該遊戲的 prefix 中重新開啟。

如果遊戲有獨立啟動器，請先從 Steam 啟動它，等進入遊戲主選單後再開啟 Impulse。

## 隨遊戲自動啟動 Impulse
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

重新啟動 Steam，在遊戲上按右鍵並開啟 **內容**。從以下兩個選項中**擇一**設定：

- **一般 > 啟動選項：** 輸入 `~/.local/bin/impulse-proton %command%`，以保留您原本選用的 Proton 版本。
- **相容性：** 勾選 **強制使用特定 Steam Play 相容性工具**，然後選擇 **Impulse**。

接著從 Steam 啟動遊戲，並依照[首次啟動](First-launch.md)的提示操作。關閉遊戲時，Impulse 也會一併關閉。

<details>
<summary>對所有 Steam 遊戲啟用 Impulse</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

到 **Steam > 設定 > 相容性**，將 **預設相容性工具** 設為 **Impulse**。對於有原生 Linux 版本的遊戲，請在該遊戲自己的 **相容性** 設定中選擇 Proton 工具，即可改為執行 Windows 版本。

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="已選取 Impulse 的 Steam 相容性設定" width="560">

</details>

<details>
<summary>安裝路徑與更新</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

安裝程式會將腳本放在 `~/.local/bin`，並將 Impulse 安裝至 `~/.local/share/impulse`。首次啟動時安裝 WebView2 可能需要幾分鐘。Impulse 會自行更新；若要更新腳本，請重新執行一次安裝指令。

</details>

<details>
<summary>疑難排解</summary>
<!-- en: troubleshooting 6126846b -->

- **偵測不到遊戲：** 請確認 Steam 是透過 Proton 執行 Windows 版本。需要自行啟動遊戲的修改器無法在 Proton 下運作。
- **指定 Proton 版本：** 當相容性工具選為 **Impulse** 時，請在該遊戲的啟動選項填入 `IMPULSE_PROTON="Proton 10.0" %command%`，並視需要替換版本名稱。
- **無法使用重疊介面：** Proton 僅支援[遊戲內嵌](Overlay.md)模式。您也可以改用手機或 Steam 瀏覽器（**Shift+Tab**）開啟[遠端面板](Remote-panel.md)。
- **影片變成彩色條紋：** 執行 `steam steam://unlockh264/`，重新啟動 Steam 後再啟動遊戲。
- **NTFS：** Steam 工具可以將新的 prefix 搬移至 `~/.local/share/impulse/compatdata`。若使用 exFAT 磁碟，請將遊戲移至 Linux 檔案系統的磁碟機。

</details>
