## 遊戲與修改器
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>收藏庫中找不到我的遊戲</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

先[檢查收藏庫的篩選條件](Games-and-trainers.md#find-a-missing-game)，如果還是沒有，請按 **+ 新增** 手動選取遊戲的 `.exe` 執行檔。

</details>

<details>
<summary>遊戲已經開了，但 Impulse 一直顯示「正在等待遊戲啟動」</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

請確認您選擇的遊戲、商店平台與版本是否與實際啟動的一致。如果開啟的是啟動器或模組管理器，請等待遊戲進入主選單。若出現 **選擇處理程序**，請手動選取遊戲本體。

</details>

<details>
<summary>遊戲更新後，修改項目沒有效果</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

請先檢查[修改器版本](Games-and-trainers.md#pick-a-wand-trainer)。重新啟動遊戲並只開啟該修改項目測試看看；接著關閉 Impulse，改在 Wand 中測試同一個修改器，或在 Cheat Engine 中測試同一張修改表。如果那邊也一樣失效，請聯繫修改器或修改表的作者。

</details>

<details>
<summary>遊戲閃退、沒有聲音或沒有回應</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

請試著[不啟用修改項目直接啟動](Games-and-trainers.md#start-the-game-first)，同時[關閉重疊介面](Overlay.md#turn-off-the-overlay)及其他修改項目。如果修改器支援稍後附加，請等遊戲進入主選單後再按下 **附加**。

</details>

<details>
<summary>快捷鍵沒有反應</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

先確認修改器已在執行中，再開啟 **設定 > 快捷鍵** 確認快捷鍵功能已開啟。如果 **生效範圍** 設為 **僅遊戲中**，遊戲視窗必須位於前景。若兩個修改項目共用了同一個按鍵，請[變更快捷鍵](Hotkeys-and-collections.md)。

</details>

<details>
<summary>重疊介面沒有顯示</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

請檢查 **設定 > 重疊介面 > 模式** 以及該遊戲的 **⋯ > 重疊介面模式**。如果兩者都不是 **關**，請將遊戲改為無邊框視窗化模式，或[切換其他重疊介面模式](Overlay.md#which-mode-should-i-use)。

[重疊介面打得開，但看不到地圖標記](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>附加後遊戲無法存檔</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

請查看防毒軟體的勒索軟體防護紀錄，確認是否有存檔被阻擋，並記下被擋下的檔案與程式名稱。請勿直接關閉防護，也不要將整個遊戲資料夾加入排除清單。

</details>

<details>
<summary>已開啟「儲存」，但數值還是一直被重設</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

啟動前請先檢查[已儲存](Hotkeys-and-collections.md#restore-mods-next-time)清單。部分修改器不允許 Impulse 自動恢復特定修改項目。若是滑桿類項目，請改用[數值快捷鍵](Hotkeys-and-collections.md#switch-between-two-values)。

</details>

## 登入與更新
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse 登入到了錯誤的 Wand 帳號</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

如果您的版本在 **設定 > 來源** 中有 **Wand** 分頁，請在那裡按一下 **登出**，再用正確的帳號 **登入**。Wand 應用程式本身的登入狀態不會受影響。

</details>

<details>
<summary>我是用 Google 登入 Wand 的，沒有密碼</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

請在 Wand 登入表單中選擇 **忘記密碼？** 來設定一組 Wand 密碼。請勿輸入您的 Google 密碼。

</details>

<details>
<summary>安全性驗證失敗，或元件下載失敗</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

如果 Impulse 提示缺少 **WebView2 Runtime**，請安裝該元件後重新開啟 Impulse。若為下載錯誤，請檢查網路連線與 **設定 > 應用程式 > Proxy**。如果問題持續發生，回報時請附上完整的錯誤訊息與日誌。

</details>

<details>
<summary>更新下載完了，但版本號沒有變</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

更新會在 Impulse 完全結束後安裝。如果關閉視窗只是縮小到系統匣，請在系統匣圖示上按右鍵並選擇 **結束**，再重新開啟 Impulse。

</details>

## 手機連線
<!-- en: phone-connection 78501caf -->

- 請確保兩台裝置連上同一個信任的網路。訪客 Wi-Fi 可能會隔離裝置，導致無法互相連線。
- 在 **遠端面板 > 網路** 中，選擇手機能夠連線的位址。若有使用 Tailscale，請選取其位址。
- 如果 Windows 防火牆阻擋了連線，請只在信任的私人網路中點選 **在防火牆中允許**。
- 請[重新掃描新的 QR Code](Remote-panel.md)。每組配對碼僅限使用一次，且每五分鐘會更新一次。

## 驗證下載檔案
<!-- en: verify-your-download d663faa2 -->

請從[官方發行頁面](https://github.com/tweak-for-me/impulse/releases/latest)下載 `Impulse.zip`。此壓縮檔由 GitHub Actions 建置；在[不可變發行版本](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases)中，標籤與附加檔案一旦發布便無法被替換。

若已安裝 [GitHub CLI](https://cli.github.com/)，請在存放最新壓縮檔的資料夾中執行：

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

驗證通過代表您取得的是官方發布的壓縮檔，但這並不保證檔案一定安全，也不會驗證另外下載的修改器檔案。如果您不確定防毒軟體發出的警告是否安全，請讓檔案維持在隔離區，並提交給防毒軟體廠商審查。

## 回報 Bug
<!-- en: report-a-bug 13fee4da -->

請先確認您使用的是[最新版本](https://github.com/tweak-for-me/impulse/releases/latest)。在狀態列開啟 **日誌 > 資料夾**，將完整的 `impulse.log` 附加至您的 [Bug 回報](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)。請一併提供遊戲版本、商店平台、啟動方式、同時使用的其他工具，以及重現問題的步驟。

送出前請檢查附件是否包含個人隱私資訊，切勿公開密碼、權杖或配對碼。[安全性問題請透過私密管道回報](https://github.com/tweak-for-me/impulse/security/policy)。
