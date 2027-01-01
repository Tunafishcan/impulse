## Przetłumacz kilka etykiet
<!-- en: translate-a-few-labels b945b1cb -->

Jeśli na liście nie ma twojego języka, możesz przetłumaczyć istniejący lokalnie na swoim komputerze. Tak wypróbujesz fiński na bazie angielskiego.

W **Ustawienia > Ogólne > Język** wybierz **English**. Kliknij **Eksportuj**, a potem **Otwórz folder**.

![Język ustawiony na English z zaznaczonymi przyciskami plików i przeładowania](images/language.webp)

Otwórz `en.ftl` w edytorze tekstu. Znajdź te dwa wpisy i zmień tylko tekst po `=`:

```ftl
settings-app = Sovellus
language = Kieli
```

Zapisz plik jako UTF-8 i kliknij **Przeładuj**. Zakładka **Ogólne** wyświetli teraz **Sovellus**, a **Język** zmieni się na **Kieli**. Znacznik **Nadpisano** potwierdza, że Impulse wczytał plik.

![Etykieta Kieli ze znacznikiem Nadpisano po przeładowaniu](images/translated.webp)

Zostaw wybrany **English**. To nie dodaje fińskiego do listy. W pliku `en.ftl` możesz zostawić tylko przetłumaczone wpisy. Brakujące teksty pobierane są z wbudowanego tłumaczenia.

Aby cofnąć zmiany, przenieś `en.ftl` poza ten folder i kliknij **Przeładuj**.
