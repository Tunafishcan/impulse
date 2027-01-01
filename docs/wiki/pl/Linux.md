<!-- en: top f85f7041 -->

Wersja eksperymentalna. Użyj Steam z pakietów swojej dystrybucji, nie z Flatpaka. Uruchom Steam raz. Zainstaluj `curl` oraz jedno z narzędzi: `unzip`, `python3` lub `bsdtar`.

## Instalacja
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Zachowaj zwykłe ustawienia Proton
<!-- en: keep-your-usual-proton-settings e175346c -->

**Wymaga Impulse 0.16.0.** Jeśli Impulse był już instalowany wcześniej, uruchom polecenie instalacji jeszcze raz.

Nie potrzebujesz narzędzia zgodności Impulse ani żadnych opcji uruchamiania. Otwórz **Impulse** z menu aplikacji albo uruchom:

```sh
~/.local/bin/impulse-proton attach
```

- **Gra już działa?** Wybierz ją w Impulse i kliknij **Podłącz**. Impulse używa tej samej wersji Proton i prefiksu co ostatnio uruchomiona gra.
- **Żadna gra nie działa?** Wybierz grę ze Steam w bibliotece Impulse i kliknij **Gra + trainer**. Steam uruchomi grę, a Impulse otworzy się ponownie w jej prefiksie.

Jeśli gra ma własny launcher, najpierw uruchom ją przez Steam. Zaczekaj na menu główne gry, zanim otworzysz Impulse.

## Uruchamiaj Impulse automatycznie z grą
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Uruchom Steam ponownie. Kliknij grę prawym przyciskiem myszy i otwórz **Właściwości**. Wybierz **jedną** opcję:

- **Ogólne > Opcje uruchamiania:** wpisz `~/.local/bin/impulse-proton %command%`, aby zachować wybraną wersję Proton.
- **Zgodność:** włącz **Wymuś użycie określonego narzędzia zgodności Steam Play** i wybierz **Impulse**.

Uruchom grę w Steam. Wykonaj kroki [pierwszego uruchomienia](First-launch.md). Impulse zamknie się razem z grą.

<details>
<summary>Użyj Impulse dla wszystkich gier Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

W **Steam > Ustawienia > Zgodność** ustaw **Domyślne narzędzie zgodności** na **Impulse**. Dla gier z natywną wersją na Linuksa wybierz narzędzie oparte na Proton w ustawieniach **Zgodność** samej gry, aby uruchomić wersję dla Windows.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Ustawienia Zgodność w Steam z wybranym narzędziem Impulse" width="560">

</details>

<details>
<summary>Ścieżki instalacji i aktualizacje</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

Instalator zapisuje skrypt w `~/.local/bin`, a Impulse w `~/.local/share/impulse`. Instalacja WebView2 przy pierwszym uruchomieniu może potrwać kilka minut. Impulse aktualizuje się sam. Uruchom polecenie instalacji ponownie, aby zaktualizować skrypt.

</details>

<details>
<summary>Rozwiązywanie problemów</summary>
<!-- en: troubleshooting 6126846b -->

- **Nie wykryto gry:** sprawdź, czy Steam uruchamia wersję dla Windows przez Proton. Trainery, które muszą same uruchamiać grę, nie działają pod Proton.
- **Konkretna wersja Proton:** z wybranym narzędziem zgodności **Impulse** ustaw w opcjach uruchamiania gry `IMPULSE_PROTON="Proton 10.0" %command%`. Zmień nazwę w razie potrzeby.
- **Nakładka niedostępna:** Proton obsługuje tylko tryb [W grze](Overlay.md). Wypróbuj [panel zdalny](Remote-panel.md) na telefonie albo w przeglądarce Steam (**Shift+Tab**).
- **Kolorowe pasy zamiast wideo:** uruchom `steam steam://unlockh264/`, uruchom Steam ponownie i włącz grę jeszcze raz.
- **NTFS:** narzędzie Steam może przenieść nowy prefiks do `~/.local/share/impulse/compatdata`. W przypadku exFAT przenieś grę na dysk linuksowy.

</details>
