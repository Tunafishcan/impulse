<!-- en: top f85f7041 -->

试验性功能。请使用发行版自带的 Steam，不要用 Flatpak 版。先启动一次 Steam，并安装 `curl` 以及 `unzip`、`python3` 或 `bsdtar` 中的任意一个。

## 安装
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## 保留你常用的 Proton 设置
<!-- en: keep-your-usual-proton-settings e175346c -->

**需要 Impulse 0.16.0。** 如果之前装过 Impulse，请重新运行安装命令。

不需要启用 Impulse 兼容工具，也不用改启动选项。从应用菜单打开 **Impulse**，或者运行：

```sh
~/.local/bin/impulse-proton attach
```

- **游戏已经在运行？** 在 Impulse 中选中该游戏，点击 **附加**。Impulse 会沿用最近启动的那款游戏的 Proton 版本和前缀。
- **还没启动游戏？** 在 Impulse 游戏库中选一款 Steam 游戏，点击 **启动 + 附加**。Steam 会启动游戏，Impulse 会在同一前缀中重新打开。

如果游戏自带启动器，请先在 Steam 中启动它，等进入游戏主菜单后再打开 Impulse。

## 随游戏自动启动 Impulse
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

重启 Steam，右键游戏打开 **属性**，然后任选**一种**方式：

- **通用 > 启动选项：** 填入 `~/.local/bin/impulse-proton %command%`，保留当前所选的 Proton 版本。
- **兼容性：** 勾选 **强制使用特定 Steam Play 兼容性工具**，选择 **Impulse**。

在 Steam 中启动游戏，按[首次启动](First-launch.md)提示操作。关闭游戏时 Impulse 也会随之关闭。

<details>
<summary>对所有 Steam 游戏使用 Impulse</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

在 **Steam > 设置 > 兼容性** 中，将 **默认兼容性工具** 设为 **Impulse**。对于有 Linux 原生版本的游戏，可以在该游戏自己的 **兼容性** 设置里选一个 Proton 工具来运行 Windows 版。

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="已选中 Impulse 的 Steam 兼容性设置" width="560">

</details>

<details>
<summary>安装路径与更新</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

安装脚本会把脚本放到 `~/.local/bin`，把 Impulse 放到 `~/.local/share/impulse`。首次启动时安装 WebView2 可能需要几分钟。Impulse 会自动更新，重新运行安装命令可更新脚本。

</details>

<details>
<summary>故障排查</summary>
<!-- en: troubleshooting 6126846b -->

- **检测不到游戏：** 确认 Steam 正通过 Proton 运行 Windows 版游戏。需要自行启动游戏的修改器无法在 Proton 下工作。
- **指定 Proton 版本：** 将兼容工具设为 **Impulse** 后，在游戏启动选项里填入 `IMPULSE_PROTON="Proton 10.0" %command%`，按需替换版本号。
- **悬浮窗不可用：** Proton 仅支持[游戏内](Overlay.md)模式。可以改用手机打开[手机面板](Remote-panel.md)，或在 Steam 浏览器（**Shift+Tab**）中使用。
- **视频显示彩条：** 运行 `steam steam://unlockh264/`，重启 Steam 后再启动游戏。
- **NTFS 分区：** Steam 工具可以把新前缀移动到 `~/.local/share/impulse/compatdata`。如果是 exFAT，请把游戏移到 Linux 分区。

</details>
