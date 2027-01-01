## Gry i trainery
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Mojej gry nie ma w bibliotece</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Sprawdź filtry biblioteki](Games-and-trainers.md#find-a-missing-game), a w razie potrzeby użyj **+ Dodaj**, żeby wskazać plik `.exe` gry.

</details>

<details>
<summary>Impulse pokazuje „Czekanie na grę”, chociaż już działa</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Sprawdź, czy wybrana gra, sklep i edycja pasują do tego, co masz uruchomione. Jeśli startuje launcher albo menedżer modów, poczekaj na menu główne gry. Gdy pojawi się **Wybierz proces**, wskaż samą grę.

</details>

<details>
<summary>Mod przestał działać po aktualizacji gry</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Sprawdź [wersję trainera](Games-and-trainers.md#pick-a-wand-trainer). Uruchom grę ponownie i włącz tylko ten mod. Potem sprawdź ten sam trainer w Wand albo tę samą tabelę w Cheat Engine przy zamkniętym Impulse. Jeśli tam też nie działa, napisz do autora trainera albo tabeli.

</details>

<details>
<summary>Gra się zawiesza, traci dźwięk albo przestaje odpowiadać</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Spróbuj [uruchomić ją bez modów](Games-and-trainers.md#start-the-game-first), z [wyłączoną nakładką](Overlay.md#turn-off-the-overlay) i bez innych modów. Jeśli trainer pozwala podłączyć się później, poczekaj na menu główne i dopiero wtedy kliknij **Podłącz**.

</details>

<details>
<summary>Skróty nie działają</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

W przypadku moda sprawdź, czy trainer działa. Otwórz **Ustawienia > Skróty** i upewnij się, że skróty są włączone. Jeśli **Gdzie działają** jest ustawione na **W grze**, okno gry musi być na wierzchu. [Zmień skrót](Hotkeys-and-collections.md), jeśli dwa mody dzielą ten sam klawisz.

</details>

<details>
<summary>Nakładka się nie pojawia</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Sprawdź **Ustawienia > Nakładka > Tryb** oraz **⋯ > Tryb nakładki** dla gry. Jeśli żadna z tych opcji nie jest ustawiona na **Wył.**, wypróbuj tryb okna bez ramek albo [zmień tryb nakładki](Overlay.md#which-mode-should-i-use).

[Nakładka się otwiera, ale nie widać pinezek z mapy](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Gra przestaje zapisywać po podłączeniu</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Sprawdź w antywirusie historię ochrony przed ransomware, czy nie zablokowała zapisu. Zapisz nazwę pliku i aplikacji, które wymienia. Nie wyłączaj ochrony i nie wykluczaj całego folderu z grami.

</details>

<details>
<summary>Opcja „Zapisz” jest włączona, ale wartość wciąż się resetuje</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Przed uruchomieniem sprawdź [Zapisane](Hotkeys-and-collections.md#restore-mods-next-time). Niektóre trainery nie pozwalają Impulse przywracać wybranych modów. Dla suwaka spróbuj zamiast tego [skrótu na wartość](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Logowanie i aktualizacje
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse wybrał złe konto Wand</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Jeśli twoja wersja ma kartę **Wand** w **Ustawienia > Źródła**, kliknij tam **Wyloguj się**, a potem **Zaloguj się** na właściwe konto. Sam Wand pozostanie zalogowany.

</details>

<details>
<summary>Loguję się do Wand przez Google i nie mam hasła</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Wybierz **Nie pamiętasz hasła?** w formularzu logowania Wand, żeby ustawić hasło Wand. Nie wpisuj hasła do konta Google.

</details>

<details>
<summary>Sprawdzanie bezpieczeństwa albo pobieranie składnika nie działa</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Jeśli Impulse zgłasza brak **WebView2 Runtime**, zainstaluj go i otwórz Impulse ponownie. Przy błędzie pobierania sprawdź połączenie i **Ustawienia > Ogólne > Proxy**. Jeśli problem wraca, dołącz dokładny komunikat i log do zgłoszenia.

</details>

<details>
<summary>Aktualizacja się pobrała, ale wersja się nie zmieniła</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Aktualizacje instalują się przy zamykaniu Impulse. Jeśli zamknięcie okna chowa je do zasobnika, kliknij ikonę w zasobniku prawym przyciskiem myszy, wybierz **Zakończ** i otwórz Impulse ponownie.

</details>

## Połączenie z telefonem
<!-- en: phone-connection 78501caf -->

- Użyj tej samej zaufanej sieci. Wi-Fi dla gości może izolować urządzenia.
- W **Panel zdalny > Sieć** wybierz adres dostępny dla telefonu. W przypadku Tailscale wybierz jego adres.
- Jeśli Zapora Windows blokuje połączenie, użyj **Zezwól w zaporze** tylko w zaufanej sieci prywatnej.
- [Zeskanuj nowy kod QR](Remote-panel.md). Każdy kod działa raz i zmienia się co pięć minut.

## Zweryfikuj pobieranie
<!-- en: verify-your-download d663faa2 -->

Pobierz `Impulse.zip` z [oficjalnego wydania](https://github.com/tweak-for-me/impulse/releases/latest). Archiwum buduje GitHub Actions. W [niezmiennym wydaniu](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases) tagu ani plików nie da się podmienić po publikacji.

Jeśli masz zainstalowane [GitHub CLI](https://cli.github.com/), uruchom to polecenie w folderze z najnowszym archiwum:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Zgodność potwierdza, że masz opublikowane archiwum. Nie dowodzi to, że plik jest bezpieczny, ani nie weryfikuje osobno pobieranych trainerów. Jeśli masz wątpliwości co do alertu antywirusa, zostaw plik w kwarantannie i poproś producenta programu o sprawdzenie.

## Zgłoś błąd
<!-- en: report-a-bug 13fee4da -->

Sprawdź [najnowsze wydanie](https://github.com/tweak-for-me/impulse/releases/latest). Otwórz **Log > Folder** na pasku stanu i dołącz cały plik `impulse.log` do [zgłoszenia błędu](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Podaj wersję gry, sklep, sposób uruchomienia, inne używane narzędzia i kroki potrzebne do odtworzenia problemu.

Sprawdź załączniki pod kątem prywatnych danych. Nigdy nie publikuj haseł, tokenów ani kodów parowania. [Problemy z bezpieczeństwem zgłaszaj prywatnie](https://github.com/tweak-for-me/impulse/security/policy).
