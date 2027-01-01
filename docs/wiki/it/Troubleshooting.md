## Giochi e trainer
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Il mio gioco non è nella libreria</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Controlla i filtri della libreria](Games-and-trainers.md#find-a-missing-game), poi usa **+ Gioco** per selezionare il file `.exe` del gioco se necessario.

</details>

<details>
<summary>Impulse dice “In attesa del gioco” ma è già avviato</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Controlla che gioco, negozio ed edizione selezionati corrispondano a quello che hai lanciato. Se hai avviato un launcher o un gestore di mod, attendi il menu principale del gioco. Se compare **Scegli processo**, seleziona il gioco stesso.

</details>

<details>
<summary>Una mod non ha effetto dopo un aggiornamento del gioco</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Controlla la [versione del trainer](Games-and-trainers.md#pick-a-wand-trainer). Riavvia il gioco e prova solo quella mod. Poi prova lo stesso trainer in Wand o la stessa tabella in Cheat Engine con Impulse chiuso. Se non funziona nemmeno lì, contatta l'autore del trainer o della tabella.

</details>

<details>
<summary>Il gioco va in crash, perde l'audio o smette di rispondere</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Prova ad [avviarlo senza mod](Games-and-trainers.md#start-the-game-first) con l'[overlay disattivato](Overlay.md#turn-off-the-overlay) e senza altre mod. Se il trainer supporta il collegamento successivo, attendi il menu principale prima di cliccare su **Collega**.

</details>

<details>
<summary>Le hotkey non funzionano</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Per una mod, controlla che il trainer sia avviato. Apri **Impostazioni > Hotkey** e verifica che le hotkey siano attive. Se **Dove** è impostato su **In gioco**, il gioco deve essere in primo piano. [Cambia una hotkey](Hotkeys-and-collections.md) se due mod usano lo stesso tasto.

</details>

<details>
<summary>L'overlay non compare</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Controlla **Impostazioni > Overlay > Modalità** e **⋯ > Modalità overlay** del gioco. Se nessuno dei due è su **Off**, prova la modalità finestra senza bordi o [cambia la modalità overlay](Overlay.md#which-mode-should-i-use).

[L'overlay si apre ma i pin della mappa non compaiono](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Il gioco smette di salvare dopo il collegamento</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Controlla la cronologia della protezione ransomware dell'antivirus per verificare se un salvataggio è stato bloccato. Annota il file e l'app indicati. Non disattivare la protezione e non escludere l'intera cartella dei giochi.

</details>

<details>
<summary>Salva è attivo, ma un valore continua a resettarsi</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Controlla [Salvate](Hotkeys-and-collections.md#restore-mods-next-time) prima del lancio. Alcuni trainer non permettono a Impulse di ripristinare determinate mod. Per un cursore, prova invece una [hotkey valore](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Accesso e aggiornamenti
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse ha usato l'account Wand sbagliato</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Se la tua build ha una scheda **Wand** in **Impostazioni > Fonti**, clicca su **Disconnetti**, poi su **Accedi** con l'account che preferisci. Wand stesso resta connesso.

</details>

<details>
<summary>Ho usato Google per Wand e non ho una password</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Scegli **Password dimenticata?** nel modulo di accesso a Wand per impostare una password Wand. Non inserire la password di Google.

</details>

<details>
<summary>Il controllo di sicurezza o il download di un componente fallisce</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Se Impulse segnala la mancanza di **WebView2 Runtime**, installalo e riapri Impulse. In caso di errore di download, controlla la connessione e **Impostazioni > App > Proxy**. Se l'errore persiste, includi nella segnalazione il messaggio esatto e il log.

</details>

<details>
<summary>Un aggiornamento è stato scaricato ma la versione non è cambiata</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Gli aggiornamenti si installano quando chiudi Impulse. Se chiudendo la finestra si riduce nell'area di notifica, fai clic destro sull'icona e scegli **Esci**, poi riapri Impulse.

</details>

## Connessione del telefono
<!-- en: phone-connection 78501caf -->

- Usa la stessa rete affidabile. Il Wi-Fi ospiti potrebbe isolare i dispositivi.
- In **Pannello remoto > Rete**, seleziona l'indirizzo raggiungibile dal telefono. Per Tailscale, scegli il suo indirizzo.
- Se Windows Firewall blocca la connessione, usa **Consenti nel firewall** solo su una rete privata affidabile.
- [Scansiona un nuovo codice QR](Remote-panel.md). Ogni codice funziona una sola volta e cambia ogni cinque minuti.

## Verifica il download
<!-- en: verify-your-download d663faa2 -->

Scarica `Impulse.zip` dalla [release ufficiale](https://github.com/tweak-for-me/impulse/releases/latest). GitHub Actions crea l'archivio. In una [release immutabile](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases), tag e file non possono essere sostituiti dopo la pubblicazione.

Con [GitHub CLI](https://cli.github.com/) installata, esegui questo comando nella cartella che contiene l'ultimo archivio:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Una corrispondenza conferma che hai l'archivio pubblicato. Non dimostra che il file sia sicuro né verifica i trainer scaricati separatamente. Se hai dubbi su un avviso dell'antivirus, lascia il file in quarantena e chiedi al fornitore dell'antivirus di controllarlo.

## Segnala un bug
<!-- en: report-a-bug 13fee4da -->

Controlla l'[ultima release](https://github.com/tweak-for-me/impulse/releases/latest). Apri **Log > Cartella** nella barra di stato e allega il file `impulse.log` completo alla tua [segnalazione di bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Indica versione del gioco, negozio, modalità di avvio, altri strumenti in uso e i passaggi per riprodurre il problema.

Controlla gli allegati per escludere dati personali. Non pubblicare mai password, token o codici di associazione. [Segnala i problemi di sicurezza in privato](https://github.com/tweak-for-me/impulse/security/policy).
