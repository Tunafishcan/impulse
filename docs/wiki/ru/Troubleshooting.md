## Игры и трейнеры
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Моей игры нет в библиотеке</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Проверьте фильтры библиотеки](Games-and-trainers.md#find-a-missing-game). Если игры всё равно нет, нажмите **+ Игра** и выберите её `.exe`.

</details>

<details>
<summary>Impulse пишет «Ожидание игры», хотя она запущена</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Проверьте, что выбранные игра, магазин и издание совпадают с запущенными. Если вы открыли лаунчер или менеджер модов, дождитесь главного меню игры. Если появится **Выбрать процесс**, укажите саму игру.

</details>

<details>
<summary>После обновления игры мод не действует</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Проверьте [версию трейнера](Games-and-trainers.md#pick-a-wand-trainer). Перезапустите игру и включите только этот мод. Затем закройте Impulse и попробуйте тот же трейнер в Wand или ту же таблицу в Cheat Engine. Если и там не работает, напишите автору трейнера или таблицы.

</details>

<details>
<summary>Игра вылетает, зависает или теряет звук</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Попробуйте [запустить её без модов](Games-and-trainers.md#start-the-game-first) с [выключенным оверлеем](Overlay.md#turn-off-the-overlay) и без других модов. Если трейнер умеет подключаться позже, дождитесь главного меню и только потом нажмите **Подключить**.

</details>

<details>
<summary>Хоткеи не работают</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Для мода проверьте, что трейнер запущен. Откройте **Настройки > Хоткеи** и убедитесь, что они включены. Если в **Где работают** выбрано **В игре**, окно игры должно быть активным. Если одна клавиша назначена двум модам, [смените хоткей](Hotkeys-and-collections.md).

</details>

<details>
<summary>Оверлей не появляется</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Проверьте **Настройки > Оверлей > Режим** и пункт **⋯ > Режим оверлея** у игры. Если нигде не выбрано **Выкл**, попробуйте оконный режим без рамки или [смените режим оверлея](Overlay.md#which-mode-should-i-use).

[Оверлей открывается, но точки карты не видны](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Игра перестаёт сохраняться после подключения</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Посмотрите в журнале защиты от программ-вымогателей вашего антивируса, не заблокировано ли сохранение. Запишите, какие файл и приложение там указаны. Не выключайте защиту и не добавляйте в исключения всю папку с играми.

</details>

<details>
<summary>«Сохранять» включено, но значение сбрасывается</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Перед запуском проверьте список [Сохранено](Hotkeys-and-collections.md#restore-mods-next-time). Некоторые трейнеры не дают Impulse восстанавливать отдельные моды. Для ползунка попробуйте вместо этого [хоткей на значение](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Вход и обновления
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse вошёл не в тот аккаунт Wand</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Если в вашей сборке в **Настройки > Источники** есть вкладка **Wand**, нажмите там **Выйти**, затем **Войти** и войдите в нужный аккаунт. Из самого Wand вы при этом не выйдете.

</details>

<details>
<summary>Я вхожу в Wand через Google, и пароля у меня нет</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

На форме входа в Wand нажмите **Забыли пароль?** и задайте пароль Wand. Не вводите пароль от Google.

</details>

<details>
<summary>Не проходит проверка безопасности или не скачивается компонент</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Если Impulse сообщает, что нет **WebView2 Runtime**, установите его и откройте Impulse снова. При ошибке загрузки проверьте интернет и **Настройки > Общие > Прокси**. Если ошибка повторяется, приложите к сообщению её точный текст и лог.

</details>

<details>
<summary>Обновление скачалось, но версия прежняя</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Обновление ставится, когда Impulse завершает работу. Если при закрытии окно прячется в трей, нажмите на значок правой кнопкой, выберите **Выйти** и откройте Impulse снова.

</details>

## Подключение телефона
<!-- en: phone-connection 78501caf -->

- Подключите оба устройства к одной доверенной сети. Гостевой Wi-Fi может изолировать устройства друг от друга.
- В **Пульт управления > Сеть** выберите адрес, который доступен телефону. Для Tailscale выберите его адрес.
- Если подключение блокирует брандмауэр Windows, нажимайте **Разрешить в брандмауэре** только в доверенной частной сети.
- [Отсканируйте новый QR-код](Remote-panel.md). Каждый код работает один раз и меняется каждые пять минут.

## Проверка загрузки
<!-- en: verify-your-download d663faa2 -->

Скачайте `Impulse.zip` из [официального релиза](https://github.com/tweak-for-me/impulse/releases/latest). Архив собирает GitHub Actions. В [неизменяемом релизе](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases) тег и файлы нельзя заменить после публикации.

Установите [GitHub CLI](https://cli.github.com/) и выполните в папке с последним архивом:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Совпадение подтверждает, что у вас опубликованный архив. Оно не доказывает, что файл безопасен, и не проверяет отдельно скачанные трейнеры. Если не уверены в срабатывании антивируса, оставьте файл в карантине и попросите разработчика антивируса его проверить.

## Сообщить об ошибке
<!-- en: report-a-bug 13fee4da -->

Проверьте, что у вас [последний релиз](https://github.com/tweak-for-me/impulse/releases/latest). В строке состояния откройте **Лог > Папка** и приложите весь `impulse.log` к [сообщению об ошибке](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Укажите версию игры, магазин, способ запуска, другие используемые программы и шаги, которые приводят к проблеме.

Проверьте, что во вложениях нет личных данных. Никогда не публикуйте пароли, токены и коды подключения. [О проблемах безопасности пишите в закрытую форму](https://github.com/tweak-for-me/impulse/security/policy).
