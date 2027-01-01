## Spiele und Trainer
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Mein Spiel fehlt in der Bibliothek</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Prüfe die Bibliotheksfilter](Games-and-trainers.md#find-a-missing-game) und füge die `.exe` des Spiels bei Bedarf über **+ Spiel** hinzu.

</details>

<details>
<summary>Impulse zeigt „Warte auf das Spiel“, obwohl es schon läuft</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Prüfe, ob Spiel, Store und Edition mit dem übereinstimmen, was du gestartet hast. Wurde zuerst ein Launcher oder Mod-Manager geöffnet, warte bis zum Hauptmenü des Spiels. Erscheint **Prozess wählen**, nimm das Spiel selbst.

</details>

<details>
<summary>Ein Mod wirkt nach einem Spielupdate nicht mehr</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Prüfe die [Trainer-Version](Games-and-trainers.md#pick-a-wand-trainer). Starte das Spiel neu und teste nur diesen einen Mod. Probiere danach denselben Trainer in Wand oder dieselbe Tabelle in Cheat Engine bei geschlossenem Impulse. Klappt es dort auch nicht, wende dich an den Autor.

</details>

<details>
<summary>Das Spiel stürzt ab, hat keinen Ton oder reagiert nicht mehr</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Versuche, [ohne Mods zu starten](Games-and-trainers.md#start-the-game-first), mit [ausgeschaltetem Overlay](Overlay.md#turn-off-the-overlay) und ohne weitere Mods. Lässt sich der Trainer später verbinden, warte bis zum Hauptmenü, bevor du auf **Verbinden** klickst.

</details>

<details>
<summary>Hotkeys tun nichts</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Prüfe bei einem Mod zuerst, ob der Trainer läuft. Öffne **Einstellungen > Hotkeys** und stell sicher, dass die Hotkeys eingeschaltet sind. Steht **Aktiv in** auf **Im Spiel**, muss das Spielfenster im Vordergrund sein. [Ändere einen Hotkey](Hotkeys-and-collections.md), falls zwei Mods dieselbe Taste teilen.

</details>

<details>
<summary>Das Overlay wird nicht angezeigt</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Prüfe **Einstellungen > Overlay > Modus** und beim Spiel **⋯ > Overlay-Modus**. Ist beides nicht auf **Aus**, probiere randloses Fenster oder [wechsle den Overlay-Modus](Overlay.md#which-mode-should-i-use).

[Das Overlay öffnet sich, aber die Kartenmarker fehlen](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Das Spiel speichert nach dem Verbinden nicht mehr</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Schau im Ransomware-Schutzverlauf deines Antivirenprogramms nach, ob ein Speichervorgang blockiert wurde. Notiere dir Datei und App aus der Meldung. Schalte den Schutz nicht ab und nimm nicht deinen gesamten Spieleordner aus.

</details>

<details>
<summary>„Speichern“ ist an, aber ein Wert setzt sich immer wieder zurück</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Prüfe vor dem Start [Gespeichert](Hotkeys-and-collections.md#restore-mods-next-time). Manche Trainer erlauben Impulse nicht, einzelne Mods wiederherzustellen. Nutze bei einem Regler stattdessen einen [Wert-Hotkey](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Anmeldung und Updates
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse hat das falsche Wand-Konto übernommen</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Hat dein Build unter **Einstellungen > Quellen** einen Tab **Wand**, klicke dort auf **Abmelden** und melde dich danach mit dem gewünschten Konto über **Anmelden** neu an. In Wand selbst bleibst du angemeldet.

</details>

<details>
<summary>Ich nutze Google für Wand und habe kein Passwort</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Wähle im Wand-Anmeldeformular **Passwort vergessen?**, um ein Wand-Passwort festzulegen. Gib nicht dein Google-Passwort ein.

</details>

<details>
<summary>Die Sicherheitsprüfung oder ein Komponenten-Download schlägt fehl</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Meldet Impulse eine fehlende **WebView2 Runtime**, installiere sie und öffne Impulse neu. Bei einem Download-Fehler prüfe deine Verbindung und **Einstellungen > App > Proxy**. Bleibt der Fehler bestehen, füge deinem Bericht die genaue Meldung und das Log hinzu.

</details>

<details>
<summary>Ein Update wurde geladen, aber die Version bleibt gleich</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Updates werden installiert, sobald Impulse beendet wird. Blendet sich das Fenster beim Schließen nur aus, klicke mit der rechten Maustaste auf das Tray-Symbol, wähle **Beenden** und starte Impulse erneut.

</details>

## Handy-Verbindung
<!-- en: phone-connection 78501caf -->

- Nutzt dasselbe vertrauenswürdige Netzwerk. Gäste-WLAN trennt Geräte oft voneinander.
- Wähle unter **Remote-Panel > Netzwerk** die Adresse, die dein Handy erreichen kann. Bei Tailscale nimmst du die Tailscale-Adresse.
- Blockiert die Windows-Firewall die Verbindung, nutze **In Firewall zulassen** nur in einem vertrauenswürdigen privaten Netzwerk.
- [Scanne einen neuen QR-Code](Remote-panel.md). Jeder Code gilt einmal und wechselt alle fünf Minuten.

## Deinen Download prüfen
<!-- en: verify-your-download d663faa2 -->

Lade `Impulse.zip` aus dem [offiziellen Release](https://github.com/tweak-for-me/impulse/releases/latest) herunter. GitHub Actions baut das Archiv. Bei einem [unveränderlichen Release](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases) können Tag und Dateien nach der Veröffentlichung nicht mehr ersetzt werden.

Ist die [GitHub CLI](https://cli.github.com/) installiert, führe diesen Befehl im Ordner des neuesten Archivs aus:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Ein positives Ergebnis bestätigt, dass du das veröffentlichte Archiv hast. Das beweist aber nicht, dass die Datei sicher ist, und prüft keine getrennt geladenen Trainer. Bist du bei einer Warnung unsicher, lass die Datei in Quarantäne und bitte den Hersteller des Virenschutzes um Prüfung.

## Einen Fehler melden
<!-- en: report-a-bug 13fee4da -->

Prüfe zuerst das [neueste Release](https://github.com/tweak-for-me/impulse/releases/latest). Öffne in der Statusleiste **Log > Ordner** und hänge die komplette `impulse.log` an deinen [Fehlerbericht](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Nenne Spielversion, Store, Startart, weitere genutzte Tools und die Schritte zum Nachstellen.

Prüfe die Anhänge auf persönliche Daten. Poste niemals Passwörter, Tokens oder Kopplungscodes. [Sicherheitslücken meldest du privat](https://github.com/tweak-for-me/impulse/security/policy).
