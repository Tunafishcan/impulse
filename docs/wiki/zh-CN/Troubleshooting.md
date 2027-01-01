## 游戏与修改器
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>库里找不到我的游戏</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

先[检查游戏库的筛选条件](Games-and-trainers.md#find-a-missing-game)，需要的话再点击 **+ 添加** 手动选择游戏的 `.exe` 文件。

</details>

<details>
<summary>Impulse 一直显示“正在等待游戏”，但游戏已经在运行了</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

确认选中的游戏、平台和版本与你实际启动的一致。如果你是通过启动器或 mod 管理器打开的，请等到进入游戏主菜单。如果出现了 **选择进程**，请选中游戏本体进程。

</details>

<details>
<summary>游戏更新后修改项没效果了</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

先检查[修改器版本](Games-and-trainers.md#pick-a-wand-trainer)。重启游戏，只开这一个修改项试试。然后关闭 Impulse，在 Wand 里测同一个修改器，或在 Cheat Engine 里测同一张修改表。如果那里也失效，请联系修改器或修改表的作者。

</details>

<details>
<summary>游戏崩溃、没声音或无响应</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

试着[先不带修改器启动游戏](Games-and-trainers.md#start-the-game-first)，同时[关闭悬浮窗](Overlay.md#turn-off-the-overlay)并且不开其他修改项。如果修改器支持稍后附加，等到进入主菜单后再点 **附加**。

</details>

<details>
<summary>快捷键没反应</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

如果绑的是修改项，先确认修改器正在运行。打开 **设置 > 快捷键**，确保快捷键总开关已开启。如果 **生效范围** 设为 **仅游戏中**，游戏窗口必须处于前台。如果两个修改项撞了同一个键，请[更换快捷键](Hotkeys-and-collections.md)。

</details>

<details>
<summary>悬浮窗不显示</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

检查 **设置 > 悬浮窗 > 模式** 以及该游戏页面上的 **⋯ > 悬浮窗模式**。如果都没设为 **关**，把游戏切到无边框窗口模式，或[换一种悬浮窗模式](Overlay.md#which-mode-should-i-use)。

[悬浮窗能打开，但地图标记不显示](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>附加后游戏无法保存进度</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

打开杀毒软件的勒索软件防护记录，查看有没有被拦截的存档操作，记下它提示的文件和应用名称。不要关闭防护，也不要把整个游戏文件夹加入排除项。

</details>

<details>
<summary>开启了“保存”，但数值一直重置</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

启动前检查一下[已保存](Hotkeys-and-collections.md#restore-mods-next-time)列表。部分修改器不支持 Impulse 自动恢复某些修改项。如果是滑块类修改项，可以改用[数值快捷键](Hotkeys-and-collections.md#switch-between-two-values)。

</details>

## 登录与更新
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse 登录到了错误的 Wand 账号</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

如果你使用的版本在 **设置 > 来源** 下有 **Wand** 标签页，在那里点击 **退出登录**，再用正确的账号 **登录**。Wand 应用本身的登录状态不会受到影响。

</details>

<details>
<summary>我用 Google 登录的 Wand，没有密码</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

在 Wand 登录界面点击 **忘记密码？**，重新设置一个 Wand 密码。不要在这里填你的 Google 密码。

</details>

<details>
<summary>安全验证不通过或组件下载失败</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

如果 Impulse 提示缺少 **WebView2 Runtime**，安装它并重新打开 Impulse。下载出错时，检查网络连接和 **设置 > 应用 > 代理**。若问题依旧，请在报告中附上完整的报错信息和日志。

</details>

<details>
<summary>更新下载完了，但版本号没变</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

更新会在 Impulse 完全退出时安装。如果关掉窗口只是最小化到托盘，右键托盘图标选择 **退出**，然后再重新打开 Impulse。

</details>

## 手机连接
<!-- en: phone-connection 78501caf -->

- 手机和电脑要连同一个可信网络，访客 Wi-Fi 可能会隔离设备。
- 在 **手机面板 > 网络** 中，选择手机能访问到的那个地址。如果用 Tailscale，就选它的地址。
- 如果被 Windows 防火墙拦住，只在可信的专用网络下点击 **在防火墙中放行**。
- [重新扫描最新的二维码](Remote-panel.md)。每个二维码只能用一次，每五分钟更换一次。

## 验证下载
<!-- en: verify-your-download d663faa2 -->

请从[官方发布页](https://github.com/tweak-for-me/impulse/releases/latest)获取 `Impulse.zip`。该压缩包由 GitHub Actions 构建。在[不可变发布](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases)中，标签和文件发布后无法被替换。

如果安装了 [GitHub CLI](https://cli.github.com/)，在压缩包所在文件夹运行以下命令：

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

验证通过说明你拿到的确实是官方发布的压缩包，但这不代表文件绝对安全，也不涵盖单独下载的修改器。如果对杀软报毒存疑，请保留隔离状态，并提交给安全厂商复核。

## 报告问题
<!-- en: report-a-bug 13fee4da -->

先确认你用的是[最新版本](https://github.com/tweak-for-me/impulse/releases/latest)。点击状态栏的 **日志 > 文件夹**，将完整的 `impulse.log` 附在[错误报告](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)中。请写明游戏版本、平台、启动方式、同时使用的其他工具以及复现步骤。

上传前检查附件里有没有个人隐私信息，切勿公开密码、令牌或配对码。[安全漏洞请私下提交](https://github.com/tweak-for-me/impulse/security/policy)。
