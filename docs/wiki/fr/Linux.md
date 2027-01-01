<!-- en: top f85f7041 -->

Expérimental. Utilisez le Steam de votre distribution, pas Flatpak. Lancez Steam une première fois. Installez `curl` et l'un des outils suivants : `unzip`, `python3` ou `bsdtar`.

## Installer
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Garder vos réglages Proton habituels
<!-- en: keep-your-usual-proton-settings e175346c -->

**Nécessite Impulse 0.16.0.** Si vous avez déjà installé Impulse auparavant, relancez la commande d'installation.

Vous n'avez besoin ni de l'outil de compatibilité Impulse ni d'options de lancement. Ouvrez **Impulse** depuis votre menu d'applications ou lancez :

```sh
~/.local/bin/impulse-proton attach
```

- **Déjà en jeu ?** Sélectionnez le jeu dans Impulse et cliquez sur **Attacher**. Impulse utilise la même version de Proton et le même préfixe que le dernier jeu lancé.
- **Aucun jeu lancé ?** Choisissez un jeu Steam dans la bibliothèque Impulse et cliquez sur **Jouer + trainer**. Steam démarre le jeu et Impulse se rouvre dans son préfixe.

Si le jeu a son propre lanceur, démarrez-le d'abord depuis Steam. Attendez d'être sur le menu principal avant d'ouvrir Impulse.

## Lancer Impulse automatiquement avec un jeu
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Redémarrez Steam. Faites un clic droit sur le jeu et ouvrez **Propriétés**. Choisissez **une** des deux options :

- **Général > Options de lancement :** saisissez `~/.local/bin/impulse-proton %command%` pour garder la version de Proton choisie.
- **Compatibilité :** cochez **Forcer l'utilisation d'un outil spécifique de compatibilité Steam Play** et sélectionnez **Impulse**.

Lancez le jeu dans Steam. Suivez les étapes du [premier lancement](First-launch.md). Impulse se ferme avec le jeu.

<details>
<summary>Utiliser Impulse pour tous les jeux Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

Dans **Steam > Paramètres > Compatibilité**, réglez **Outil de compatibilité par défaut** sur **Impulse**. Pour les jeux ayant une version Linux native, sélectionnez un outil basé sur Proton dans les réglages **Compatibilité** du jeu pour lancer la version Windows.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Paramètres de compatibilité Steam avec Impulse sélectionné" width="560">

</details>

<details>
<summary>Chemins d'installation et mises à jour</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

L'installateur place le script dans `~/.local/bin` et Impulse dans `~/.local/share/impulse`. WebView2 peut prendre quelques minutes à s'installer au premier lancement. Impulse se met à jour tout seul. Relancez la commande d'installation pour mettre à jour le script.

</details>

<details>
<summary>Dépannage</summary>
<!-- en: troubleshooting 6126846b -->

- **Aucun jeu détecté :** vérifiez que Steam lance bien la version Windows via Proton. Les trainers qui doivent lancer le jeu eux-mêmes ne fonctionnent pas sous Proton.
- **Version de Proton souhaitée :** avec **Impulse** choisi comme outil de compatibilité, définissez les options de lancement du jeu sur `IMPULSE_PROTON="Proton 10.0" %command%`. Remplacez le nom selon vos besoins.
- **Overlay indisponible :** Proton ne gère que le mode [Intégré](Overlay.md). Essayez la [télécommande](Remote-panel.md) sur un téléphone ou dans le navigateur de Steam (**Shift+Tab**).
- **Barres de couleur à la place d'une vidéo :** lancez `steam steam://unlockh264/`, redémarrez Steam et relancez le jeu.
- **NTFS :** l'outil Steam peut déplacer un nouveau préfixe vers `~/.local/share/impulse/compatdata`. Pour exFAT, déplacez le jeu sur un disque Linux.

</details>
