## Traduci qualche etichetta
<!-- en: translate-a-few-labels b945b1cb -->

Se la tua lingua non è nell'elenco, puoi tradurne una esistente sul tuo PC. Ecco come provare il finlandese partendo dall'inglese.

In **Impostazioni > App > Lingua**, seleziona **English**. Clicca su **Esporta**, poi su **Apri cartella**.

![Lingua impostata su English con i pulsanti dei file e di ricarica evidenziati](images/language.webp)

Apri `en.ftl` in un editor di testo. Trova queste due voci e cambia solo il testo dopo `=`:

```ftl
settings-app = Sovellus
language = Kieli
```

Salva in formato UTF-8 e clicca su **Ricarica**. La scheda **App** ora mostra **Sovellus** e **Lingua** mostra **Kieli**. L'etichetta **Personalizzato** conferma che Impulse ha caricato il file.

![Etichetta Kieli con il badge Personalizzato dopo il ricaricamento](images/translated.webp)

Lascia selezionato **English**. Questo procedimento non aggiunge il finlandese all'elenco. In `en.ftl` puoi lasciare solo le voci che hai tradotto: per quelle mancanti Impulse usa il testo integrato.

Per annullare le modifiche, sposta `en.ftl` fuori dalla cartella e clicca su **Ricarica**.
