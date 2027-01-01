<!-- en: top f85f7041 -->

Funzione sperimentale. Usa Steam della tua distribuzione, non Flatpak. Avvia Steam almeno una volta. Installa `curl` e uno tra `unzip`, `python3` o `bsdtar`.

## Installa
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Mantieni le tue impostazioni Proton abituali
<!-- en: keep-your-usual-proton-settings e175346c -->

**Richiede Impulse 0.16.0.** Se avevi già installato Impulse, esegui di nuovo il comando di installazione.

Non servono lo strumento di compatibilità di Impulse né opzioni di avvio. Apri **Impulse** dal menu delle applicazioni oppure esegui:

```sh
~/.local/bin/impulse-proton attach
```

- **Stai già giocando?** Seleziona il gioco in Impulse e clicca su **Collega**. Impulse usa la stessa versione e lo stesso prefisso di Proton dell'ultimo gioco avviato.
- **Nessun gioco avviato?** Scegli un gioco Steam nella libreria di Impulse e clicca su **Gioca con trainer**. Steam avvia il gioco e Impulse si riapre nel suo prefisso.

Se il gioco ha un proprio launcher, avvialo prima da Steam. Aspetta il menu principale del gioco prima di aprire Impulse.

## Avvia Impulse automaticamente insieme al gioco
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Riavvia Steam. Fai clic destro sul gioco e apri **Proprietà**. Scegli **una** opzione:

- **Generali > Opzioni di avvio:** inserisci `~/.local/bin/impulse-proton %command%` per mantenere la versione di Proton scelta.
- **Compatibilità:** attiva **Forza l'utilizzo di uno specifico strumento di compatibilità di Steam Play** e seleziona **Impulse**.

Avvia il gioco da Steam. Segui le indicazioni del [primo avvio](First-launch.md). Impulse si chiude insieme al gioco.

<details>
<summary>Usa Impulse per tutti i giochi Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

In **Steam > Impostazioni > Compatibilità**, imposta **Strumento di compatibilità predefinito** su **Impulse**. Per i giochi con versione nativa Linux, seleziona uno strumento basato su Proton nelle impostazioni **Compatibilità** del singolo gioco per avviare la versione Windows.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Impostazioni di compatibilità di Steam con Impulse selezionato" width="560">

</details>

<details>
<summary>Percorsi di installazione e aggiornamenti</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

L'installer mette lo script in `~/.local/bin` e Impulse in `~/.local/share/impulse`. Al primo avvio WebView2 può richiedere un paio di minuti per installarsi. Impulse si aggiorna da solo. Esegui di nuovo il comando di installazione per aggiornare lo script.

</details>

<details>
<summary>Risoluzione problemi</summary>
<!-- en: troubleshooting 6126846b -->

- **Nessun gioco rilevato:** verifica che Steam stia avviando la versione Windows tramite Proton. I trainer che devono lanciare il gioco direttamente non funzionano con Proton.
- **Versione di Proton specifica:** con **Impulse** selezionato come strumento di compatibilità, imposta nelle opzioni di avvio del gioco `IMPULSE_PROTON="Proton 10.0" %command%`. Sostituisci il nome secondo necessità.
- **Overlay non disponibile:** Proton supporta solo [In gioco](Overlay.md). Prova il [pannello remoto](Remote-panel.md) sul telefono o nel browser di Steam (**Shift+Tab**).
- **Barre colorate al posto dei video:** esegui `steam steam://unlockh264/`, riavvia Steam e lancia di nuovo il gioco.
- **NTFS:** lo strumento di Steam può spostare un nuovo prefisso in `~/.local/share/impulse/compatdata`. Con exFAT, sposta il gioco su un disco Linux.

</details>
