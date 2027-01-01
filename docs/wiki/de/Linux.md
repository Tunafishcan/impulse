<!-- en: top f85f7041 -->

Experimentell. Nutze Steam aus deiner Distribution, nicht Flatpak. Starte Steam einmal. Installiere `curl` sowie eines der Pakete `unzip`, `python3` oder `bsdtar`.

## Installieren
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Deine gewohnten Proton-Einstellungen behalten
<!-- en: keep-your-usual-proton-settings e175346c -->

**Erfordert Impulse 0.16.0.** Wenn du Impulse schon früher installiert hast, führe den Installationsbefehl noch einmal aus.

Du brauchst weder das Impulse-Kompatibilitätstool noch Startoptionen. Öffne **Impulse** über dein Anwendungsmenü oder starte:

```sh
~/.local/bin/impulse-proton attach
```

- **Spiel läuft schon?** Wähle das Spiel in Impulse aus und klicke auf **Verbinden**. Impulse nutzt dieselbe Proton-Version und dasselbe Prefix wie das zuletzt gestartete Spiel.
- **Kein Spiel läuft?** Wähle ein Steam-Spiel in der Impulse-Bibliothek aus und klicke auf **Start mit Trainer**. Steam startet das Spiel und Impulse öffnet sich in dessen Prefix neu.

Hat das Spiel einen eigenen Launcher, starte es zuerst in Steam. Warte bis zum Hauptmenü des Spiels, bevor du Impulse öffnest.

## Impulse automatisch mit einem Spiel starten
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Starte Steam neu. Klicke mit der rechten Maustaste auf das Spiel und öffne die **Eigenschaften**. Wähle **eine** der beiden Optionen:

- **Allgemein > Startoptionen:** Gib `~/.local/bin/impulse-proton %command%` ein, um die gewählte Proton-Version beizubehalten.
- **Kompatibilität:** Aktiviere **Die Verwendung eines bestimmten Kompatibilitätstools für Steam Play erzwingen** und wähle **Impulse**.

Starte das Spiel in Steam. Folge den Hinweisen beim [ersten Start](First-launch.md). Impulse schließt sich zusammen mit dem Spiel.

<details>
<summary>Impulse für alle Steam-Spiele nutzen</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

Stelle unter **Steam > Einstellungen > Kompatibilität** das **Standard-Kompatibilitätstool** auf **Impulse**. Für Spiele mit nativer Linux-Version wählst du in den eigenen **Kompatibilität**-Einstellungen des Spiels ein Proton-Tool, um die Windows-Version zu starten.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Steam-Kompatibilitätseinstellungen mit ausgewähltem Impulse" width="560">

</details>

<details>
<summary>Installationspfade und Updates</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

Der Installer legt das Skript unter `~/.local/bin` und Impulse unter `~/.local/share/impulse` ab. WebView2 kann beim ersten Start ein paar Minuten zur Installation brauchen. Impulse aktualisiert sich selbst. Um das Skript zu aktualisieren, führe den Installationsbefehl erneut aus.

</details>

<details>
<summary>Fehlerbehebung</summary>
<!-- en: troubleshooting 6126846b -->

- **Kein Spiel erkannt:** Prüfe, ob Steam die Windows-Version über Proton ausführt. Trainer, die das Spiel zwingend selbst starten müssen, funktionieren unter Proton nicht.
- **Bestimmte Proton-Version:** Wenn **Impulse** als Kompatibilitätstool gewählt ist, setze die Startoptionen des Spiels auf `IMPULSE_PROTON="Proton 10.0" %command%`. Passe den Namen bei Bedarf an.
- **Overlay nicht verfügbar:** Proton unterstützt nur [Im Spiel](Overlay.md). Nutze das [Remote-Panel](Remote-panel.md) auf dem Handy oder im Steam-Browser (**Shift+Tab**).
- **Farbbalken statt Video:** Führe `steam steam://unlockh264/` aus, starte Steam neu und öffne das Spiel erneut.
- **NTFS:** Das Steam-Tool kann ein neues Prefix nach `~/.local/share/impulse/compatdata` verschieben. Bei exFAT verschiebst du das Spiel auf ein Linux-Laufwerk.

</details>
