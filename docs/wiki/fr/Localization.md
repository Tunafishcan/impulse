## Traduire quelques libellés
<!-- en: translate-a-few-labels b945b1cb -->

Si votre langue n'est pas dans la liste, vous pouvez traduire une langue existante sur votre PC. Voici comment tester du finnois par-dessus l'anglais.

Dans **Paramètres > App > Langue**, choisissez **English**. Cliquez sur **Exporter**, puis sur **Ouvrir le dossier**.

![Langue réglée sur English avec les boutons fichier et rechargement mis en évidence](images/language.webp)

Ouvrez `en.ftl` dans un éditeur de texte. Trouvez ces deux entrées et modifiez uniquement le texte après `=` :

```ftl
settings-app = Sovellus
language = Kieli
```

Enregistrez en UTF-8 et cliquez sur **Recharger**. L'onglet **App** affiche maintenant **Sovellus** et **Langue** affiche **Kieli**. Le badge **Personnalisée** confirme qu'Impulse a chargé votre fichier.

![Libellé Kieli avec le badge Personnalisée après rechargement](images/translated.webp)

Gardez **English** sélectionné : cela n'ajoute pas le finnois à la liste. Vous pouvez ne garder que les lignes traduites dans `en.ftl`, les autres reprennent le texte intégré.

Pour annuler vos modifications, déplacez `en.ftl` hors du dossier et cliquez sur **Recharger**.
