<!-- en: top f85f7041 -->

Экспериментально. Используйте Steam из вашего дистрибутива, а не Flatpak. Запустите Steam хотя бы один раз. Установите `curl` и любую из утилит `unzip`, `python3` или `bsdtar`.

## Установка
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Сохраните привычные настройки Proton
<!-- en: keep-your-usual-proton-settings e175346c -->

**Требуется Impulse 0.16.0.** Если вы ставили Impulse раньше, выполните команду установки ещё раз.

Инструмент совместимости Impulse и параметры запуска не нужны. Откройте **Impulse** из меню приложений или выполните:

```sh
~/.local/bin/impulse-proton attach
```

- **Игра уже запущена?** Выберите игру в Impulse и нажмите **Подключить**. Impulse использует ту же версию Proton и тот же префикс, что и последняя запущенная игра.
- **Игра ещё не запущена?** Выберите игру Steam в библиотеке Impulse и нажмите **Игра + трейнер**. Steam запустит игру, а Impulse заново откроется в её префиксе.

Если у игры есть собственный лаунчер, сначала запустите её в Steam. Дождитесь главного меню игры и только потом открывайте Impulse.

## Запускайте Impulse автоматически вместе с игрой
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Перезапустите Steam. Щёлкните по игре правой кнопкой и откройте **Свойства**. Выберите **один** вариант:

- **Общие > Параметры запуска:** введите `~/.local/bin/impulse-proton %command%`, чтобы сохранить выбранную версию Proton.
- **Совместимость:** включите **Принудительно использовать определённый инструмент совместимости Steam Play** и выберите **Impulse**.

Запустите игру в Steam. Следуйте подсказкам [первого запуска](First-launch.md). Impulse закроется вместе с игрой.

<details>
<summary>Используйте Impulse для всех игр Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

В **Steam > Настройки > Совместимость** выберите **Impulse** в пункте **Инструмент совместимости по умолчанию**. Для игр с нативной версией под Linux выберите инструмент на базе Proton в разделе **Совместимость** самой игры, чтобы запускать Windows-версию.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Настройки совместимости Steam с выбранным Impulse" width="560">

</details>

<details>
<summary>Пути установки и обновления</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

Установщик кладёт скрипт в `~/.local/bin`, а Impulse в `~/.local/share/impulse`. При первом запуске установка WebView2 может занять пару минут. Impulse обновляется сам. Чтобы обновить скрипт, выполните команду установки ещё раз.

</details>

<details>
<summary>Решение проблем</summary>
<!-- en: troubleshooting 6126846b -->

- **Игра не определяется:** проверьте, что Steam запускает Windows-версию через Proton. Трейнеры, которым нужно запускать игру самостоятельно, под Proton не работают.
- **Конкретная версия Proton:** при выбранном инструменте совместимости **Impulse** укажите в параметрах запуска игры `IMPULSE_PROTON="Proton 10.0" %command%`. Подставьте нужное название.
- **Оверлей недоступен:** под Proton работает только режим [В игре](Overlay.md). Попробуйте [пульт управления](Remote-panel.md) на телефоне или в браузере Steam (**Shift+Tab**).
- **Цветные полосы вместо видео:** выполните `steam steam://unlockh264/`, перезапустите Steam и снова запустите игру.
- **NTFS:** инструмент Steam может перенести новый префикс в `~/.local/share/impulse/compatdata`. Для exFAT перенесите игру на раздел Linux.

</details>
