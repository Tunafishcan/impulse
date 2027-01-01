## Juegos y trainers
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Mi juego no aparece en la biblioteca</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Revisa los filtros de la biblioteca](Games-and-trainers.md#find-a-missing-game) y usa **+ Añadir** para elegir el `.exe` del juego si hace falta.

</details>

<details>
<summary>Impulse dice A la espera del juego, pero ya está abierto</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Comprueba que el juego, la tienda y la edición elegidos coincidan con lo que abriste. Si iniciaste un lanzador o gestor de mods, espera al menú principal del juego. Si aparece **Elegir proceso**, selecciona el propio juego.

</details>

<details>
<summary>Un mod no hace efecto tras actualizar el juego</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Revisa la [versión del trainer](Games-and-trainers.md#pick-a-wand-trainer). Reinicia el juego y prueba solo ese mod. Luego prueba el mismo trainer en Wand o la misma tabla en Cheat Engine con Impulse cerrado. Si también falla allí, contacta con su autor.

</details>

<details>
<summary>El juego se cierra, pierde el sonido o no responde</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Prueba a [iniciarlo sin mods](Games-and-trainers.md#start-the-game-first), con el [overlay desactivado](Overlay.md#turn-off-the-overlay) y sin otros mods. Si el trainer permite conectarse después, espera al menú principal antes de pulsar **Conectar trainer**.

</details>

<details>
<summary>Los atajos no funcionan</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Para un mod, comprueba que el trainer esté en ejecución. Abre **Ajustes > Atajos** y asegúrate de que estén activados. Si **Alcance** está en **En juego**, el juego debe estar en primer plano. [Cambia el atajo](Hotkeys-and-collections.md) si dos mods comparten tecla.

</details>

<details>
<summary>El overlay no aparece</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Revisa **Ajustes > Overlay > Modo** y **⋯ > Modo del overlay** en el juego. Si ninguno está en **Off**, prueba el modo ventana sin bordes o [cambia el modo del overlay](Overlay.md#which-mode-should-i-use).

[El overlay se abre, pero los marcadores del mapa no aparecen](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>El juego deja de guardar al conectar</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Revisa el historial de protección contra ransomware de tu antivirus por si bloqueó un guardado. Anota el archivo y la app que indica. No desactives la protección ni excluyas toda tu carpeta de juegos.

</details>

<details>
<summary>Guardar está activo, pero un valor se restablece</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Revisa [Guardados](Hotkeys-and-collections.md#restore-mods-next-time) antes de iniciar. Algunos trainers no dejan que Impulse restaure ciertos mods. Para un deslizador, prueba en su lugar un [atajo de valor](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Inicio de sesión y actualizaciones
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse tomó la cuenta de Wand equivocada</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Si tu compilación tiene una pestaña **Wand** en **Ajustes > Fuentes**, pulsa **Cerrar sesión** allí y luego **Iniciar sesión** con la cuenta que quieras. La app de Wand seguirá con la sesión iniciada.

</details>

<details>
<summary>Entré en Wand con Google y no tengo contraseña</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

Pulsa **¿Olvidaste la contraseña?** en el formulario de inicio de sesión de Wand para crear una contraseña de Wand. No escribas tu contraseña de Google.

</details>

<details>
<summary>Falla la comprobación de seguridad o la descarga de un componente</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Si Impulse avisa de que falta **WebView2 Runtime**, instálalo y vuelve a abrir Impulse. Si hay un error de descarga, revisa tu conexión y **Ajustes > App > Proxy**. Si sigue fallando, incluye el mensaje exacto y el log en tu reporte.

</details>

<details>
<summary>Se descargó una actualización, pero la versión no cambia</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Las actualizaciones se instalan al cerrar Impulse. Si cerrar la ventana lo oculta, haz clic derecho en el icono de la bandeja, elige **Salir** y vuelve a abrir Impulse.

</details>

## Conexión con el móvil
<!-- en: phone-connection 78501caf -->

- Usa la misma red de confianza. El Wi-Fi de invitados puede aislar los dispositivos.
- En **Panel remoto > Red**, elige la dirección a la que pueda acceder tu móvil. Para Tailscale, selecciona su dirección.
- Si el Firewall de Windows bloquea la conexión, usa **Permitir en el firewall** solo en una red privada de confianza.
- [Escanea un código QR nuevo](Remote-panel.md). Cada código sirve una sola vez y cambia cada cinco minutos.

## Verifica tu descarga
<!-- en: verify-your-download d663faa2 -->

Descarga `Impulse.zip` desde la [versión oficial](https://github.com/tweak-for-me/impulse/releases/latest). GitHub Actions compila el archivo. En una [versión inmutable](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases), la etiqueta y los archivos no pueden reemplazarse tras publicarse.

Con [GitHub CLI](https://cli.github.com/) instalado, ejecuta esto en la carpeta que contiene el último archivo:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Si coincide, confirma que tienes el archivo publicado. No demuestra que el archivo sea seguro ni verifica los trainers descargados por separado. Si tienes dudas ante una alerta del antivirus, déjalo en cuarentena y pide al fabricante del antivirus que lo revise.

## Reporta un error
<!-- en: report-a-bug 13fee4da -->

Revisa la [última versión](https://github.com/tweak-for-me/impulse/releases/latest). Abre **Log > Carpeta** en la barra de estado y adjunta el `impulse.log` completo a tu [reporte de error](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Indica la versión del juego, la tienda, cómo lo iniciaste, otras herramientas que uses y los pasos para reproducir el problema.

Comprueba que los adjuntos no tengan datos privados. Nunca publiques contraseñas, tokens ni códigos de vinculación. [Informa problemas de seguridad en privado](https://github.com/tweak-for-me/impulse/security/policy).
