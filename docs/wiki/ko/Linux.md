<!-- en: top f85f7041 -->

실험적 기능입니다. Flatpak이 아닌 배포판 패키지의 Steam을 사용하고, Steam을 한 번 먼저 실행하세요. `curl`과 `unzip`, `python3`, `bsdtar` 중 하나를 설치하세요.

## 설치
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## 기존 Proton 설정 유지
<!-- en: keep-your-usual-proton-settings e175346c -->

**Impulse 0.16.0 이상이 필요합니다.** 이전에 설치했다면 설치 명령을 다시 실행하세요.

Impulse 호환성 도구나 별도 시작 옵션이 필요 없습니다. 앱 메뉴에서 **Impulse**를 열거나 다음 명령을 실행하세요:

```sh
~/.local/bin/impulse-proton attach
```

- **이미 플레이 중인가요?** Impulse에서 게임을 선택하고 **연결**을 클릭하세요. 가장 최근에 실행된 게임과 같은 Proton 버전 및 프리픽스를 사용합니다.
- **실행 중인 게임이 없나요?** Impulse 라이브러리에서 Steam 게임을 골라 **실행 + 연결**을 클릭하세요. Steam이 게임을 시작하면 Impulse가 해당 프리픽스에서 다시 열립니다.

자체 런처가 있는 게임은 Steam에서 먼저 실행하세요. 게임 메인 메뉴가 뜰 때까지 기다린 뒤 Impulse를 여세요.

## 게임과 함께 Impulse 자동 실행
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Steam을 재시작하세요. 게임을 마우스 오른쪽 버튼으로 클릭하고 **속성**을 열어 **하나**만 선택하세요:

- **일반 > 시작 옵션:** 선택한 Proton 버전을 유지하려면 `~/.local/bin/impulse-proton %command%`를 입력하세요.
- **호환성:** **특정 Steam Play 호환성 도구 강제 사용**을 켜고 **Impulse**를 선택하세요.

Steam에서 게임을 시작하고 [첫 실행](First-launch.md) 안내를 따르세요. Impulse는 게임과 함께 닫힙니다.

<details>
<summary>모든 Steam 게임에 Impulse 사용</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

**Steam > 설정 > 호환성**에서 **기본 호환성 도구**를 **Impulse**로 설정하세요. 네이티브 Linux 빌드가 있는 게임의 Windows 버전을 실행하려면 해당 게임의 **호환성** 설정에서 Proton 기반 도구를 선택하세요.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Impulse가 선택된 Steam 호환성 설정" width="560">

</details>

<details>
<summary>설치 경로 및 업데이트</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

설치 스크립트는 스크립트를 `~/.local/bin`에, Impulse를 `~/.local/share/impulse`에 둡니다. 첫 실행 시 WebView2 설치에 몇 분 걸릴 수 있습니다. Impulse는 자체 업데이트됩니다. 스크립트를 업데이트하려면 설치 명령을 다시 실행하세요.

</details>

<details>
<summary>문제 해결</summary>
<!-- en: troubleshooting 6126846b -->

- **게임이 감지되지 않음:** Steam이 Proton으로 Windows 버전을 실행 중인지 확인하세요. 게임을 직접 실행해야 하는 트레이너는 Proton에서 작동하지 않습니다.
- **특정 Proton 버전 지정:** 호환성 도구로 **Impulse**를 선택한 상태에서 게임 시작 옵션에 `IMPULSE_PROTON="Proton 10.0" %command%`를 넣으세요. 필요에 따라 버전을 바꾸세요.
- **오버레이를 사용할 수 없음:** Proton에서는 [인게임](Overlay.md) 모드만 지원됩니다. 휴대폰이나 Steam 브라우저(**Shift+Tab**)에서 [원격 패널](Remote-panel.md)을 써 보세요.
- **동영상 대신 컬러 바가 나옴:** `steam steam://unlockh264/`를 실행한 뒤 Steam을 재시작하고 게임을 다시 실행하세요.
- **NTFS:** Steam 도구는 새 프리픽스를 `~/.local/share/impulse/compatdata`로 옮길 수 있습니다. exFAT라면 게임을 Linux 드라이브로 옮기세요.

</details>
