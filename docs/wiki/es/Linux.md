<!-- en: top f85f7041 -->

Experimental. Usa el Steam de tu distribución, no Flatpak. Inicia Steam una vez. Instala `curl` y uno de `unzip`, `python3` o `bsdtar`.

## Instalar
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Conserva tus ajustes habituales de Proton
<!-- en: keep-your-usual-proton-settings e175346c -->

**Necesita Impulse 0.16.0.** Si instalaste Impulse antes, ejecuta de nuevo el comando de instalación.

No necesitas la herramienta de compatibilidad de Impulse ni opciones de lanzamiento. Abre **Impulse** desde tu menú de aplicaciones o ejecuta:

```sh
~/.local/bin/impulse-proton attach
```

- **¿Ya estás jugando?** Selecciona el juego en Impulse y pulsa **Conectar trainer**. Impulse usa la misma versión y el mismo prefijo de Proton que el último juego iniciado.
- **¿No hay ningún juego abierto?** Elige un juego de Steam en la biblioteca de Impulse y pulsa **Jugar + trainer**. Steam inicia el juego e Impulse vuelve a abrirse en su prefijo.

Si el juego tiene su propio lanzador, inícialo primero en Steam. Espera al menú principal del juego antes de abrir Impulse.

## Inicia Impulse automáticamente con un juego
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Reinicia Steam. Haz clic derecho en el juego y abre **Propiedades**. Elige **una** opción:

- **General > Opciones de lanzamiento:** escribe `~/.local/bin/impulse-proton %command%` para conservar la versión de Proton seleccionada.
- **Compatibilidad:** activa **Forzar el uso de una herramienta de compatibilidad de Steam Play específica** y selecciona **Impulse**.

Inicia el juego en Steam. Sigue las indicaciones del [primer inicio](First-launch.md). Impulse se cierra junto con el juego.

<details>
<summary>Usa Impulse en todos los juegos de Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

En **Steam > Ajustes > Compatibilidad**, pon **Herramienta de compatibilidad predeterminada** en **Impulse**. Para juegos con versión nativa de Linux, selecciona una herramienta basada en Proton en los ajustes de **Compatibilidad** del propio juego para ejecutar la versión de Windows.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Ajustes de compatibilidad de Steam con Impulse seleccionado" width="560">

</details>

<details>
<summary>Rutas de instalación y actualizaciones</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

El instalador coloca el script en `~/.local/bin` e Impulse en `~/.local/share/impulse`. WebView2 puede tardar un par de minutos en instalarse la primera vez. Impulse se actualiza solo. Vuelve a ejecutar el comando de instalación para actualizar el script.

</details>

<details>
<summary>Solución de problemas</summary>
<!-- en: troubleshooting 6126846b -->

- **No se detecta el juego:** comprueba que Steam esté ejecutando la versión de Windows a través de Proton. Los trainers que tienen que lanzar el juego por sí mismos no funcionan bajo Proton.
- **Versión concreta de Proton:** con **Impulse** seleccionado como herramienta de compatibilidad, pon en las opciones de lanzamiento del juego `IMPULSE_PROTON="Proton 10.0" %command%`. Cambia el nombre según necesites.
- **Overlay no disponible:** Proton solo admite [En juego](Overlay.md). Prueba el [panel remoto](Remote-panel.md) en un móvil o en el navegador de Steam (**Shift+Tab**).
- **Barras de colores en lugar de video:** ejecuta `steam steam://unlockh264/`, reinicia Steam y vuelve a iniciar el juego.
- **NTFS:** la herramienta de Steam puede mover un prefijo nuevo a `~/.local/share/impulse/compatdata`. Para exFAT, mueve el juego a una unidad de Linux.

</details>
