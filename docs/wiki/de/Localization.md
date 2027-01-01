## Einige Beschriftungen übersetzen
<!-- en: translate-a-few-labels b945b1cb -->

Falls deine Sprache nicht aufgeführt ist, kannst du eine vorhandene auf deinem PC übersetzen. So probierst du zum Beispiel Finnisch über Englisch aus.

Wähle unter **Einstellungen > App > Sprache** die Option **English**. Klicke auf **Exportieren** und dann auf **Ordner öffnen**.

![Sprache auf English mit hervorgehobenen Datei- und Neu-laden-Schaltflächen](images/language.webp)

Öffne `en.ftl` in einem Texteditor. Suche diese beiden Einträge und ändere nur den Text nach dem `=`:

```ftl
settings-app = Sovellus
language = Kieli
```

Speichere als UTF-8 und klicke auf **Neu laden**. Der Tab **App** heißt jetzt **Sovellus** und **Sprache** heißt **Kieli**. Das Abzeichen **Überschrieben** bestätigt, dass Impulse die Datei geladen hat.

![Beschriftung Kieli mit dem Abzeichen Überschrieben nach dem Neuladen](images/translated.webp)

Lass **English** ausgewählt. Finnisch erscheint dadurch nicht als neuer Eintrag in der Liste. Du kannst in `en.ftl` nur deine übersetzten Zeilen behalten. Fehlende Einträge nutzen weiterhin den eingebauten Text.

Um deine Änderungen rückgängig zu machen, verschiebe `en.ftl` aus dem Ordner und klicke auf **Neu laden**.
