Experimental. Use Steam from your distribution, not Flatpak. Start Steam once. Install `curl` and one of `unzip`, `python3` or `bsdtar`.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Keep your usual Proton settings

**Needs Impulse 0.16.0.** If you installed Impulse before, run the install command again.

You don't need the Impulse compatibility tool or any launch options. Open **Impulse** from your app menu or run:

```sh
~/.local/bin/impulse-proton attach
```

- **Already playing?** Select the game in Impulse and click **Attach**. Impulse uses the same Proton version and prefix as the most recently started game.
- **No game running?** Pick a Steam game in the Impulse library and click **Launch + Attach**. Steam starts the game and Impulse reopens in its prefix.

If the game has its own launcher, start it in Steam first. Wait for the game's main menu before opening Impulse.

## Start Impulse automatically with a game

Restart Steam. Right-click the game and open **Properties**. Choose **one** option:

- **General > Launch Options:** enter `~/.local/bin/impulse-proton %command%` to keep the selected Proton version.
- **Compatibility:** enable **Force the use of a specific Steam Play compatibility tool** and select **Impulse**.

Start the game in Steam. Follow the [first launch](First-launch.md) prompts. Impulse closes with the game.

<details>
<summary>Use Impulse for all Steam games</summary>

In **Steam > Settings > Compatibility**, set **Default compatibility tool** to **Impulse**. For games with a native Linux build, select a Proton-based tool in the game's own **Compatibility** settings to run the Windows version.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Steam Compatibility settings with Impulse selected" width="560">

</details>

<details>
<summary>Installation paths and updates</summary>

The installer puts the script in `~/.local/bin` and Impulse in `~/.local/share/impulse`. WebView2 may take a couple of minutes to install on first launch. Impulse updates itself. Rerun the install command to update the script.

</details>

<details>
<summary>Troubleshooting</summary>

- **No game detected:** check that Steam is running the Windows version through Proton. Trainers that must launch the game themselves don't work under Proton.
- **Specific Proton version:** with **Impulse** selected as the compatibility tool, set the game's launch options to `IMPULSE_PROTON="Proton 10.0" %command%`. Replace the name as needed.
- **Overlay unavailable:** Proton only supports [In-game](Overlay.md). Try the [remote panel](Remote-panel.md) on a phone or in Steam's browser (**Shift+Tab**).
- **Color bars instead of video:** run `steam steam://unlockh264/`, restart Steam and launch the game again.
- **NTFS:** the Steam tool can move a new prefix to `~/.local/share/impulse/compatdata`. For exFAT, move the game to a Linux drive.

</details>
