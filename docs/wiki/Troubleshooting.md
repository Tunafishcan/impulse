## Games and trainers

<details>
<summary>My game is missing from the library</summary>

[Check the library filters](Games-and-trainers.md#find-a-missing-game), then use **+ Add** to pick the game's `.exe` if needed.

</details>

<details>
<summary>Impulse says “Waiting for the game” but it's already running</summary>

Check that the selected game, store and edition match what you launched. If you started a launcher or mod manager, wait for the game's main menu. If **Choose process** appears, select the game itself.

</details>

<details>
<summary>A mod has no effect after a game update</summary>

Check the [trainer version](Games-and-trainers.md#pick-a-wand-trainer). Restart the game and try just that mod. Then test the same trainer in Wand or the same table in Cheat Engine with Impulse closed. If it fails there too, contact the trainer or table author.

</details>

<details>
<summary>The game crashes, loses sound or stops responding</summary>

Try [starting without mods](Games-and-trainers.md#start-the-game-first) with the [overlay off](Overlay.md#turn-off-the-overlay) and no other mods. If the trainer supports attaching later, wait for the main menu before you click **Attach**.

</details>

<details>
<summary>Hotkeys do nothing</summary>
<!-- open: settings-hotkeys -->

For a mod, check that the trainer is running. Open **Settings > Hotkeys** and make sure hotkeys are on. If **Works in** is set to **In game**, the game must be in front. [Change a hotkey](Hotkeys-and-collections.md) if two mods share a key.

</details>

<details>
<summary>The overlay doesn't show</summary>
<!-- open: settings-overlay -->

Check **Settings > Overlay > Mode** and the game's **⋯ > Overlay mode**. If neither is **Off**, try borderless windowed mode or [change the overlay mode](Overlay.md#which-mode-should-i-use).

[The overlay opens but the map pins don't show](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>The game stops saving after I attach</summary>

Check your antivirus's ransomware protection history for a blocked save. Note the file and app it names. Don't disable protection or exclude your entire games folder.

</details>

<details>
<summary>Save is on, but a value keeps resetting</summary>

Check [Saved](Hotkeys-and-collections.md#restore-mods-next-time) before launch. Some trainers don't let Impulse restore particular mods. For a slider, try a [value hotkey](Hotkeys-and-collections.md#switch-between-two-values) instead.

</details>

## Sign-in and updates

<details>
<summary>Impulse picked up the wrong Wand account</summary>
<!-- open: settings-sources -->

If your build has a **Wand** tab in **Settings > Sources**, click **Sign out** there, then **Sign in** with the account you want. Wand itself stays signed in.

</details>

<details>
<summary>I used Google for Wand and have no password</summary>

Choose **Forgot password?** on the Wand sign-in form to set a Wand password. Don't enter your Google password.

</details>

<details>
<summary>The security check or a component download fails</summary>
<!-- open: settings-app -->

If Impulse reports a missing **WebView2 Runtime**, install it and reopen Impulse. For a download error, check your connection and **Settings > App > Proxy**. If the error persists, include the exact message and log in your report.

</details>

<details>
<summary>An update downloaded but the version hasn't changed</summary>

Updates install when Impulse quits. If closing the window hides it, right-click the tray icon and choose **Quit**, then reopen Impulse.

</details>

## Phone connection

- Use the same trusted network. Guest Wi-Fi may isolate devices.
- In **Remote panel > Network**, select the address your phone can reach. For Tailscale, choose its address.
- If Windows Firewall blocks the connection, use **Allow in firewall** only on a trusted private network.
- [Scan a fresh QR code](Remote-panel.md). Each code works once and changes every five minutes.

## Verify your download

Get `Impulse.zip` from the [official release](https://github.com/tweak-for-me/impulse/releases/latest). GitHub Actions builds the archive. On an [immutable release](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases), the tag and assets can't be replaced after publication.

With [GitHub CLI](https://cli.github.com/) installed, run this in the folder containing the latest archive:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

A match confirms you have the published archive. It doesn't prove the file is safe or verify separate trainer downloads. If you're unsure about an antivirus alert, leave the file quarantined and ask the security vendor to review it.

## Report a bug

Check the [latest release](https://github.com/tweak-for-me/impulse/releases/latest). Open **Log > Folder** in the status bar and attach the full `impulse.log` to your [bug report](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Include the game version, store, how you launched it, other tools in use and the steps to reproduce the problem.

Check attachments for private details. Never post passwords, tokens or pairing codes. [Report security issues privately](https://github.com/tweak-for-me/impulse/security/policy).
