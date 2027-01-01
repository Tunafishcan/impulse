## Ігри й трейнери
<!-- en: games-and-trainers 46a33ee5 -->

<details>
<summary>Моєї гри немає в бібліотеці</summary>
<!-- en: my-game-is-missing-from-the-library d5416803 -->

[Перевірте фільтри бібліотеки](Games-and-trainers.md#find-a-missing-game), а за потреби натисніть **+ Додати**, щоб вибрати `.exe` гри.

</details>

<details>
<summary>Impulse пише «Чекаємо на гру», хоча вона вже запущена</summary>
<!-- en: impulse-says-waiting-for-the-game-but-its-already-running ba1dc0b8 -->

Перевірте, чи вибрана гра, магазин і видання збігаються з тим, що ви запустили. Якщо ви відкрили лаунчер або менеджер модів, дочекайтеся головного меню гри. Якщо з'явиться **Вибрати процес**, укажіть саму гру.

</details>

<details>
<summary>Мод не діє після оновлення гри</summary>
<!-- en: a-mod-has-no-effect-after-a-game-update 38325ad0 -->

Перевірте [версію трейнера](Games-and-trainers.md#pick-a-wand-trainer). Перезапустіть гру й спробуйте лише цей мод. Потім перевірте той самий трейнер у Wand або ту саму таблицю в Cheat Engine із закритим Impulse. Якщо й там не працює, зверніться до автора трейнера або таблиці.

</details>

<details>
<summary>Гра вилітає, втрачає звук або не відповідає</summary>
<!-- en: the-game-crashes-loses-sound-or-stops-responding 938ce610 -->

Спробуйте [запустити гру без модів](Games-and-trainers.md#start-the-game-first) із [вимкненим оверлеєм](Overlay.md#turn-off-the-overlay) та без інших модів. Якщо трейнер підтримує пізніше підключення, дочекайтеся головного меню й лише тоді натисніть **Підключити**.

</details>

<details>
<summary>Гарячі клавіші не працюють</summary>
<!-- en: hotkeys-do-nothing c0c52164 -->

Для модів перевірте, чи запущений трейнер. Відкрийте **Налаштування > Клавіші** й переконайтеся, що гарячі клавіші ввімкнені. Якщо в пункті **Де діють** вибрано **У грі**, вікно гри має бути активним. [Змініть гарячу клавішу](Hotkeys-and-collections.md), якщо одна клавіша призначена двом модам.

</details>

<details>
<summary>Оверлей не з'являється</summary>
<!-- en: the-overlay-doesnt-show c5d5e551 -->

Перевірте **Налаштування > Оверлей > Режим** і **⋯ > Режим оверлея** для гри. Якщо там не **Вимк**, спробуйте режим вікна без рамки або [змініть режим оверлея](Overlay.md#which-mode-should-i-use).

[Оверлей відкривається, але мітки карти не показуються](Pins-in-the-game.md#when-something-is-off)

</details>

<details>
<summary>Гра перестає зберігатися після підключення</summary>
<!-- en: the-game-stops-saving-after-i-attach c0a3beed -->

Перевірте історію захисту від програм-вимагачів у вашому антивірусі, чи не заблоковане збереження. Занотуйте файл і програму, які там вказані. Не вимикайте захист і не додавайте у винятки всю папку з іграми.

</details>

<details>
<summary>«Зберегти» ввімкнено, але значення постійно скидається</summary>
<!-- en: save-is-on-but-a-value-keeps-resetting 58b4b6d9 -->

Перевірте список [Збережено](Hotkeys-and-collections.md#restore-mods-next-time) перед запуском. Деякі трейнери не дозволяють Impulse відновлювати окремі моди. Для повзунка спробуйте натомість [гарячу клавішу для значення](Hotkeys-and-collections.md#switch-between-two-values).

</details>

## Вхід та оновлення
<!-- en: sign-in-and-updates d1f6b0db -->

<details>
<summary>Impulse підхопив не той акаунт Wand</summary>
<!-- en: impulse-picked-up-the-wrong-wand-account 2fb876c3 -->

Якщо у вашій збірці є вкладка **Wand** у **Налаштування > Джерела**, натисніть там **Вийти**, а потім **Увійти** з потрібним акаунтом. У самому Wand вихід не відбудеться.

</details>

<details>
<summary>Я входжу в Wand через Google і не маю пароля</summary>
<!-- en: i-used-google-for-wand-and-have-no-password b002dc69 -->

У формі входу Wand виберіть **Забули пароль?**, щоб задати пароль Wand. Не вводьте пароль від Google.

</details>

<details>
<summary>Не проходить перевірка безпеки або не завантажується компонент</summary>
<!-- en: the-security-check-or-a-component-download-fails bae7ffe5 -->

Якщо Impulse повідомляє про відсутність **WebView2 Runtime**, установіть його й перезапустіть Impulse. У разі помилки завантаження перевірте інтернет і **Налаштування > Програма > Проксі**. Якщо помилка повторюється, додайте її точний текст і лог до звіту.

</details>

<details>
<summary>Оновлення завантажилося, але версія не змінилася</summary>
<!-- en: an-update-downloaded-but-the-version-hasnt-changed a6eb8441 -->

Оновлення встановлюються, коли Impulse закривається. Якщо вікно під час закриття ховається в трей, клацніть правою кнопкою на значку й виберіть **Вийти**, а потім відкрийте Impulse знову.

</details>

## Підключення телефона
<!-- en: phone-connection 78501caf -->

- Використовуйте ту саму довірену мережу. Гостьовий Wi-Fi може ізолювати пристрої.
- У **Пульт > Мережа** виберіть адресу, доступну для телефона. Для Tailscale виберіть його адресу.
- Якщо підключення блокує брандмауер Windows, натискайте **Дозволити в брандмауері** лише в довіреній приватній мережі.
- [Відскануйте новий QR-код](Remote-panel.md). Кожен код діє один раз і змінюється кожні п'ять хвилин.

## Перевірка завантаження
<!-- en: verify-your-download d663faa2 -->

Завантажте `Impulse.zip` з [офіційного релізу](https://github.com/tweak-for-me/impulse/releases/latest). Архів збирає GitHub Actions. У [незмінному релізі](https://docs.github.com/en/code-security/supply-chain-security/understanding-your-software-supply-chain/immutable-releases) тег і файли не можна замінити після публікації.

Установіть [GitHub CLI](https://cli.github.com/) і виконайте цю команду в папці з останнім архівом:

```sh
gh release verify-asset Impulse.zip -R tweak-for-me/impulse
```

Збіг підтверджує, що у вас опублікований архів. Це не доводить безпечність файлу й не перевіряє окремо завантажені трейнери. Якщо сумніваєтеся в спрацюванні антивірусу, залиште файл у карантині й зверніться до виробника антивірусу для перевірки.

## Повідомити про помилку
<!-- en: report-a-bug 13fee4da -->

Перевірте [останній реліз](https://github.com/tweak-for-me/impulse/releases/latest). У рядку стану відкрийте **Лог > Папка** й прикріпіть повний файл `impulse.log` до [звіту про помилку](https://github.com/tweak-for-me/impulse/issues/new?template=bug_report.yml). Укажіть версію гри, магазин, спосіб запуску, інші інструменти, якими користуєтеся, і кроки для відтворення проблеми.

Перевірте вкладення на наявність приватних даних. Ніколи не публікуйте паролі, токени або коди сполучення. [Про проблеми безпеки повідомляйте приватно](https://github.com/tweak-for-me/impulse/security/policy).
