<!-- en: top f85f7041 -->

Експериментальна підтримка. Використовуйте Steam із вашого дистрибутива, а не Flatpak. Запустіть Steam один раз. Встановіть `curl` і одну з утиліт: `unzip`, `python3` або `bsdtar`.

## Встановлення
<!-- en: install 4aefddac -->

```sh
curl -fsSL https://raw.githubusercontent.com/tweak-for-me/impulse/master/scripts/linux/impulse-proton | sh
```

## Збережіть звичні налаштування Proton
<!-- en: keep-your-usual-proton-settings e175346c -->

**Потрібен Impulse 0.16.0.** Якщо ви встановлювали Impulse раніше, виконайте команду встановлення ще раз.

Засіб сумісності Impulse або параметри запуску не потрібні. Відкрийте **Impulse** з меню програм або виконайте:

```sh
~/.local/bin/impulse-proton attach
```

- **Уже граєте?** Виберіть гру в Impulse і натисніть **Підключити**. Impulse використає ту саму версію Proton і префікс, що й остання запущена гра.
- **Гра не запущена?** Виберіть гру Steam у бібліотеці Impulse і натисніть **Гра + трейнер**. Steam запустить гру, а Impulse перезапуститься в її префіксі.

Якщо гра має власний лаунчер, спершу запустіть її у Steam. Дочекайтеся головного меню гри, перш ніж відкривати Impulse.

## Запускайте Impulse автоматично разом із грою
<!-- en: start-impulse-automatically-with-a-game e84280f1 -->

Перезапустіть Steam. Клацніть гру правою кнопкою миші й відкрийте **Властивості**. Виберіть **один** варіант:

- **Загальні > Параметри запуску:** введіть `~/.local/bin/impulse-proton %command%`, щоб зберегти вибрану версію Proton.
- **Сумісність:** увімкніть **Примусово використовувати певний засіб сумісності Steam Play** і виберіть **Impulse**.

Запустіть гру у Steam. Дотримуйтеся підказок [першого запуску](First-launch.md). Impulse закриється разом із грою.

<details>
<summary>Використовувати Impulse для всіх ігор Steam</summary>
<!-- en: use-impulse-for-all-steam-games c5259670 -->

У **Steam > Налаштування > Сумісність** задайте для **Стандартний засіб сумісності** значення **Impulse**. Для ігор із нативною версією для Linux виберіть засіб на основі Proton у власних параметрах **Сумісність** гри, щоб запускати Windows-версію.

<img src="https://raw.githubusercontent.com/tweak-for-me/impulse/master/.github/media/linux-compat-tool.webp" alt="Налаштування сумісності Steam із вибраним Impulse" width="560">

</details>

<details>
<summary>Шляхи встановлення й оновлення</summary>
<!-- en: installation-paths-and-updates ff660f48 -->

Встановлювач кладе скрипт у `~/.local/bin`, а Impulse - у `~/.local/share/impulse`. Під час першого запуску встановлення WebView2 може зайняти кілька хвилин. Impulse оновлюється сам. Щоб оновити скрипт, виконайте команду встановлення ще раз.

</details>

<details>
<summary>Усунення несправностей</summary>
<!-- en: troubleshooting 6126846b -->

- **Гру не знайдено:** перевірте, що Steam запускає Windows-версію через Proton. Трейнери, які мають самі запускати гру, не працюють під Proton.
- **Конкретна версія Proton:** коли як засіб сумісності вибрано **Impulse**, вкажіть у параметрах запуску гри `IMPULSE_PROTON="Proton 10.0" %command%`. Замініть назву на потрібну.
- **Оверлей недоступний:** Proton підтримує лише режим [У грі](Overlay.md). Спробуйте [пульт](Remote-panel.md) на телефоні або у браузері Steam (**Shift+Tab**).
- **Кольорові смуги замість відео:** виконайте `steam steam://unlockh264/`, перезапустіть Steam і знову запустіть гру.
- **NTFS:** засіб для Steam може перенести новий префікс у `~/.local/share/impulse/compatdata`. Для exFAT перенесіть гру на диск Linux.

</details>
