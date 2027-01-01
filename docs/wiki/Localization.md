## Translate a few labels
<!-- open: settings-app -->

If your language isn't listed, you can translate an existing one on your PC. Here's how to try Finnish over English.

In **Settings > App > Language**, select **English**. Click **Export**, then **Open folder**.

![Language set to English with the file and reload buttons highlighted](images/language.webp)

Open `en.ftl` in a text editor. Find these two entries and change only the text after `=`:

```ftl
settings-app = Sovellus
language = Kieli
```

Save as UTF-8 and click **Reload**. The **App** tab now reads **Sovellus** and **Language** reads **Kieli**. The **Override** badge confirms Impulse loaded the file.

![Kieli label with the Override badge after reloading](images/translated.webp)

Keep **English** selected. This doesn't add Finnish to the list. You can keep just your translated entries in `en.ftl`. Missing entries use the built-in text.

To undo your changes, move `en.ftl` out of the folder and click **Reload**.
