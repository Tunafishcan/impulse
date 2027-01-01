<!-- en: top 1c37c124 -->

Plik `.CT` to tabela Cheat Engine. Zawiera przełączniki, wartości i czasem skrypty dla konkretnej gry. Impulse uruchamia ją w tle przez **Cheat Engine 7.7 lub nowszy**.

## Zaimportuj pierwszą tabelę
<!-- en: import-your-first-table 18ff92ab -->

Włącz **Tabele CE** w **Ustawienia > Źródła**. Wskaż folder Cheat Engine, jeśli aplikacja o to poprosi. Otwórz grę i wybierz **Tabele CE**.

![Tabele CE obok trainerów Wand](images/tables.webp)

Kliknij **Importuj tabelę** albo upuść plik `.CT` na okno.

![Przycisk Importuj tabelę dla gry bez tabeli](images/import.webp)

Sprawdź podsumowanie importu. Wpisy oznaczone jako **Nieobsługiwany** nie zadziałają. Niektóre wpisy wymagają wcześniejszego włączenia wpisu nadrzędnego.

**Używaj tylko zaufanych tabel.** Lua może uruchamiać dowolny kod na twoim komputerze. Jeśli nie masz pewności co do skryptów w tabeli, wybierz **Zostaw wyłączone**.

Kliknij **Uruchom grę** albo użyj zwykłego launchera. Gdy gra już działa, kliknij **Podłącz**, żeby odblokować kontrolki tabeli.

## Zaktualizuj tabelę bez utraty skrótów
<!-- en: update-a-table-without-losing-your-hotkeys 44c2b40d -->

Zatrzymaj trainer. W **Ustawienia > Źródła** znajdź tabelę w sekcji **Cheat Engine** i wybierz **Zastąp nowszym plikiem**. Wskaż nowy plik `.CT`, sprawdź, które mody się pokrywają, i kliknij **Zastąp**. Skróty, przypięcia i kolekcje zachowają tylko pasujące mody.

## Używaj tabeli razem z Wand
<!-- en: use-a-table-alongside-wand 0ece7fb1 -->

Najpierw uruchom trainer Wand. Przełącz się na **Tabele CE**, kliknij **Podłącz** i potwierdź. Oba silniki pozostają aktywne po przełączeniu kart, razem ze swoimi [skrótami](Hotkeys-and-collections.md). Nie zmieniaj tej samej wartości w obu naraz.
