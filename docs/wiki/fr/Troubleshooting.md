## Jeux et trainers
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Mon jeu est absent de la bibliothèque</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Vérifiez les filtres de la bibliothèque](Games-and-trainers.md#find-a-missing-game), puis utilisez **+ Jeu** pour choisir le fichier `.exe` du jeu si nécessaire.

</details>

<details>
<summary>Impulse affiche « Attente du jeu » alors qu'il tourne déjà</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Vérifiez que le jeu, la boutique et l'édition sélectionnés correspondent à ce que vous avez lancé. Si vous êtes passé par un lanceur ou un gestionnaire de mods, attendez le menu principal du jeu. Si **Choisir un processus** apparaît, sélectionnez le jeu lui-même.

</details>

<details>
<summary>Un mod n'a plus d'effet après une mise à jour du jeu</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Vérifiez la [version du trainer](Games-and-trainers.md#pick-a-wand-trainer). Relancez le jeu et testez uniquement ce mod. Essayez ensuite le même trainer dans Wand ou la même table dans Cheat Engine avec Impulse fermé. Si ça échoue aussi, contactez son auteur.

</details>

<details>
<summary>Le jeu plante, perd le son ou ne répond plus</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Essayez de [lancer sans mods](Games-and-trainers.md#start-the-game-first) avec l'[overlay désactivé](Overlay.md#turn-off-the-overlay) et aucun autre mod. Si le trainer permet de s'attacher plus tard, attendez le menu principal avant de cliquer sur **Attacher**.

</details>

<details>
<summary>Les raccourcis ne font rien</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Pour un mod, vérifiez que le trainer tourne. Ouvrez **Paramètres > Raccourcis** et vérifiez qu'ils sont activés. Si **Contexte** est réglé sur **En jeu**, le jeu doit être au premier plan. [Changez un raccourci](Hotkeys-and-collections.md) si deux mods partagent la même touche.

</details>

<details>
<summary>L'overlay ne s'affiche pas</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Vérifiez **Paramètres > Overlay > Mode** et **⋯ > Mode d'overlay** sur la page du jeu. Si aucun n'est sur **Off**, essayez le mode fenêtré sans bordure ou [changez le mode d'overlay](Overlay.md#which-mode-should-i-use).

[L'overlay s'ouvre mais les repères de carte n'apparaissent pas](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Le jeu ne sauvegarde plus après l'attachement</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Consultez l'historique de protection contre les rançongiciels de votre antivirus pour voir si une sauvegarde a été bloquée. Notez le fichier et l'application indiqués. Ne désactivez pas la protection et n'excluez pas tout votre dossier de jeux.

</details>

<details>
<summary>« Garder » est activé, mais une valeur se réinitialise</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Vérifiez [Gardés](Hotkeys-and-collections.md#restore-mods-next-time) avant de lancer le jeu. Certains trainers ne permettent pas à Impulse de restaurer certains mods. Pour un curseur, essayez plutôt un [raccourci de valeur](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Connexion et mises à jour
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse a pris le mauvais compte Wand</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Si votre version affiche un onglet **Wand** dans **Paramètres > Sources**, cliquez sur **Se déconnecter**, puis **Se connecter** avec le bon compte. Wand reste connecté de son côté.

</details>

<details>
<summary>J'utilise Google pour Wand et je n'ai pas de mot de passe</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Cliquez sur **Mot de passe oublié ?** sur le formulaire de connexion Wand pour définir un mot de passe Wand. N'entrez pas votre mot de passe Google.

</details>

<details>
<summary>La vérification de sécurité ou un téléchargement échoue</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Si Impulse indique qu'il manque **WebView2 Runtime**, installez-le et rouvrez Impulse. En cas d'erreur de téléchargement, vérifiez votre connexion et **Paramètres > App > Proxy**. Si l'erreur persiste, incluez le message exact et le log dans votre rapport.

</details>

<details>
<summary>Une mise à jour est téléchargée mais la version ne change pas</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Les mises à jour s'installent à la fermeture d'Impulse. Si fermer la fenêtre le masque dans la zone de notification, faites un clic droit sur son icône, choisissez **Quitter**, puis rouvrez Impulse.

</details>

## Connexion du téléphone
<!-- en: phone-connection 78501caf -->

- Utilisez le même réseau de confiance. Un Wi-Fi invité peut isoler les appareils.
- Dans **Télécommande > Réseau**, choisissez l'adresse joignable par votre téléphone. Pour Tailscale, prenez son adresse.
- Si le pare-feu Windows bloque la connexion, utilisez **Autoriser dans le pare-feu** uniquement sur un réseau privé de confiance.
- [Scannez un nouveau code QR](Remote-panel.md). Chaque code ne sert qu'une fois et change toutes les cinq minutes.

## Vérifier votre téléchargement
<!-- en: verify-your-download d663faa2 -->

Téléchargez `Impulse.zip` depuis la [version officielle](https://github.com/tweak-for-me/impulse/releases/latest). GitHub Actions compile l'archive. Sur une [release immuable](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases), le tag et les fichiers ne peuvent plus être remplacés après publication.

Avec [GitHub CLI](https://cli.github.com/) installé, exécutez ceci dans le dossier contenant la dernière archive :

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Une correspondance confirme que vous avez bien l'archive publiée. Elle ne prouve pas que le fichier est sûr et ne vérifie pas les trainers téléchargés à part. En cas de doute sur une alerte antivirus, laissez le fichier en quarantaine et demandez une analyse à l'éditeur de sécurité.

## Signaler un bug
<!-- en: report-a-bug 13fee4da -->

Vérifiez la [dernière version](https://github.com/tweak-for-me/impulse/releases/latest). Ouvrez **Log > Dossier** dans la barre d'état et joignez le fichier `impulse.log` complet à votre [rapport de bug](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Précisez la version du jeu, la boutique, la façon dont vous l'avez lancé, les autres outils utilisés et les étapes pour reproduire le problème.

Vérifiez l'absence d'informations privées dans les pièces jointes. Ne publiez jamais de mots de passe, jetons ni codes d'appairage. [Signalez les failles de sécurité en privé](https://github.com/tweak-for-me/impulse/security/policy).
