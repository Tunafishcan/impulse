## 게임 및 트레이너
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>라이브러리에 게임이 보이지 않아요</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[라이브러리 필터를 확인](Games-and-trainers.md#find-a-missing-game)한 뒤 필요하면 **+ 추가**로 게임의 `.exe` 파일을 직접 선택하세요.

</details>

<details>
<summary>게임이 이미 실행 중인데 “게임 대기 중”으로 표시돼요</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

선택한 게임, 스토어, 에디션이 실제 실행한 버전과 일치하는지 확인하세요. 런처나 모드 매니저가 열렸다면 게임 메인 메뉴가 뜰 때까지 기다리세요. **프로세스 선택**이 나타나면 게임 실행 파일을 직접 고르세요.

</details>

<details>
<summary>게임 업데이트 후 모드가 작동하지 않아요</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

[트레이너 버전](Games-and-trainers.md#pick-a-wand-trainer)을 확인하세요. 게임을 재시작하고 해당 모드만 켜 보세요. 그다음 Impulse를 닫고 Wand에서 같은 트레이너를, 또는 Cheat Engine에서 같은 테이블을 테스트하세요. 거기서도 작동하지 않으면 트레이너나 테이블 제작자에게 문의하세요.

</details>

<details>
<summary>게임이 튕기거나 소리가 사라지거나 응답하지 않아요</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

[오버레이를 끈](Overlay.md#turn-off-the-overlay) 상태에서 다른 모드를 켜지 말고 [모드 없이 시작해 보세요](Games-and-trainers.md#start-the-game-first). 나중에 연결할 수 있는 트레이너라면 메인 메뉴가 뜬 뒤 **연결**을 클릭하세요.

</details>

<details>
<summary>단축키가 작동하지 않아요</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

모드 단축키라면 트레이너가 실행 중인지 확인하세요. **설정 > 단축키**를 열어 단축키가 켜져 있는지도 확인하세요. **작동 범위**가 **게임 내**로 되어 있으면 게임 창이 활성 상태여야 합니다. 두 모드가 같은 키를 쓰고 있다면 [단축키를 변경하세요](Hotkeys-and-collections.md).

</details>

<details>
<summary>오버레이가 나타나지 않아요</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

**설정 > 오버레이 > 모드**와 해당 게임의 **⋯ > 오버레이 모드**를 확인하세요. 둘 다 **꺼짐**이 아니라면 테두리 없는 창 모드로 바꾸거나 [오버레이 모드를 변경해 보세요](Overlay.md#which-mode-should-i-use).

[오버레이는 열리지만 맵 핀이 보이지 않나요?](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>연결한 뒤 게임이 저장되지 않아요</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

백신 프로그램의 랜섬웨어 방지 기록에서 저장이 차단되지 않았는지 확인하세요. 표시된 파일과 앱 이름을 메모해 두세요. 보호 기능을 끄거나 게임 폴더 전체를 예외 처리하지 마세요.

</details>

<details>
<summary>저장을 켰는데도 값이 계속 초기화돼요</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

실행 전에 [저장됨](Hotkeys-and-collections.md#restore-mods-next-time) 목록을 확인하세요. 일부 트레이너는 특정 모드를 Impulse가 복원하지 못하도록 막습니다. 슬라이더라면 대신 [값 단축키](Hotkeys-and-collections.md#switch-between-two-values)를 사용해 보세요.

</details>

## 로그인 및 업데이트
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse가 다른 Wand 계정으로 로그인했어요</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

사용 중인 빌드의 **설정 > 소스**에 **Wand** 탭이 있다면 거기서 **로그아웃**을 누른 뒤 원하는 계정으로 **로그인**하세요. Wand 앱 자체의 로그인은 유지됩니다.

</details>

<details>
<summary>Google로 Wand에 가입해서 비밀번호가 없어요</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Wand 로그인 화면에서 **비밀번호를 잊으셨나요?**를 선택해 Wand 비밀번호를 새로 만드세요. Google 비밀번호는 입력하지 마세요.

</details>

<details>
<summary>보안 확인이나 구성 요소 다운로드에 실패해요</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Impulse에 **WebView2 Runtime**이 없다고 표시되면 설치한 뒤 Impulse를 다시 여세요. 다운로드 오류라면 인터넷 연결과 **설정 > 앱 > 프록시**를 확인하세요. 문제가 계속되면 정확한 오류 메시지와 로그를 함께 첨부해 제보해 주세요.

</details>

<details>
<summary>업데이트를 다운로드했는데 버전이 그대로예요</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

업데이트는 Impulse가 완전히 종료될 때 설치됩니다. 창을 닫아도 트레이로 숨겨진다면 트레이 아이콘을 마우스 오른쪽 버튼으로 클릭해 **종료**를 선택한 뒤 다시 여세요.

</details>

## 휴대폰 연결
<!-- en: phone-connection 78501caf -->

- 같은 신뢰할 수 있는 네트워크에 연결하세요. 게스트 Wi-Fi는 기기 간 통신을 차단할 수 있습니다.
- **원격 패널 > 네트워크**에서 휴대폰이 접근할 수 있는 주소를 선택하세요. Tailscale을 쓴다면 해당 주소를 고르세요.
- Windows 방화벽이 연결을 차단한다면 신뢰할 수 있는 개인 네트워크에서만 **방화벽에서 허용**을 누르세요.
- [새 QR 코드를 스캔하세요](Remote-panel.md). 각 코드는 한 번만 작동하며 5분마다 갱신됩니다.

## 다운로드 검증하기
<!-- en: verify-your-download d663faa2 -->

[공식 릴리스](https://github.com/tweak-for-me/impulse/releases/latest)에서 `Impulse.zip`을 받으세요. 아카이브는 GitHub Actions가 빌드합니다. [변경 불가능한 릴리스(immutable release)](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases)에서는 게시 후 태그와 파일을 교체할 수 없습니다.

[GitHub CLI](https://cli.github.com/)가 설치된 상태에서 최신 아카이브가 있는 폴더에서 아래 명령을 실행하세요.

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

일치하면 공식 게시된 아카이브임을 확인할 수 있습니다. 다만 파일의 안전성 자체를 보장하거나 별도로 다운로드한 트레이너까지 검증하지는 않습니다. 백신 경고가 의심스럽다면 파일을 격리 상태로 두고 보안 업체에 검토를 요청하세요.

## 버그 제보하기
<!-- en: report-a-bug 13fee4da -->

[최신 릴리스](https://github.com/tweak-for-me/impulse/releases/latest)를 사용 중인지 확인하세요. 상태 표시줄에서 **로그 > 폴더**를 열고 `impulse.log` 전체 파일을 [버그 제보](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml)에 첨부하세요. 게임 버전, 스토어, 실행 방식, 함께 쓰는 다른 도구, 재현 단계를 함께 적어 주세요.

첨부 파일에 개인 정보가 없는지 확인하세요. 비밀번호, 토큰, 페어링 코드는 절대 올리지 마세요. [보안 취약점은 비공개로 제보해 주세요](https://github.com/tweak-for-me/impulse/security/policy).
