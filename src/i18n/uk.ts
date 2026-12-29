import type {
  errors as ruErrors,
  names as ruNames,
  texts as ruTexts,
} from './ru';

/** Every text of the pages. */
export const texts: Record<keyof typeof ruTexts, string> = {
  Home: 'Головна',
  Themes: 'Теми',
  Wallpapers: 'Шпалери',
  Fans: 'Вентилятори',
  Devices: 'Пристрої',
  Settings: 'Налаштування',
  Pages: 'Сторінки',
  'This page stopped working': 'Ця сторінка перестала працювати',
  'Try again': 'Спробувати ще раз',
  'Could not read the themes': 'Не вдалося прочитати теми',
  'Could not read the devices': 'Не вдалося прочитати пристрої',
  'Could not read the fans': 'Не вдалося прочитати вентилятори',
  'Could not read the fan profiles':
    'Не вдалося прочитати профілі вентиляторів',
  'Could not read the display of this theme':
    'Не вдалося прочитати дисплей цієї теми',
  'Could not read the look of the window': 'Не вдалося прочитати вигляд вікна',
  'Could not read the Windows look of this theme':
    'Не вдалося прочитати вигляд Windows у цій темі',
  'Could not read your wallpapers': 'Не вдалося прочитати ваші шпалери',
  Minimize: 'Згорнути',
  Restore: 'Відновити',
  Maximize: 'Розгорнути',
  'Close to tray': 'Закрити в трей',
  Close: 'Закрити',
  Cancel: 'Скасувати',
  'Close message': 'Закрити повідомлення',
  Save: 'Зберегти',
  Saved: 'Збережено',
  Delete: 'Видалити',
  'Delete…': 'Видалити…',
  'Delete {name}': 'Видалити «{name}»',
  'Delete {name}?': 'Видалити «{name}»?',
  Remove: 'Прибрати',
  Rename: 'Перейменувати',
  'Rename {name}': 'Перейменувати «{name}»',
  Name: 'Назва',
  Apply: 'Застосувати',
  'Apply {name}': 'Застосувати «{name}»',
  Applying: 'Застосовується',
  'Applying {name}': 'Застосовується «{name}»',
  Active: 'Активна',
  Loading: 'Завантаження',
  'Changes apply at once': 'Зміни застосовуються одразу',
  'and are saved in {name}': 'і зберігаються в темі «{name}»',
  'Changes are saved': 'Зміни зберігаються',
  'in {name}. Your PC changes when you apply it':
    'у темі «{name}». ПК зміниться, коли ви її застосуєте',
  'Changes reach your devices at once': 'Зміни одразу видно на пристроях',
  'and wait here until you save them to {name}':
    'і чекають тут, доки ви не збережете їх у «{name}»',
  'but no theme is on to keep them': '— немає активної теми, щоб їх зберегти',
  'On your devices now': 'Уже на пристроях',
  'but not saved in {name} yet': '— ще не збережено в «{name}»',
  'Not in use yet': 'Ще не використовується',
  'in {name}': 'у темі «{name}»',
  '{number} GB': '{number} ГБ',
  '{number} TB': '{number} ТБ',
  System: 'Система',
  Processor: 'Процесор',
  'Graphics card': 'Відеокарта',
  Memory: 'Пам’ять',
  'Memory, of {size}': 'Пам’ять, із {size}',
  Motherboard: 'Материнська плата',
  'Hard disk': 'Жорсткий диск',
  Load: 'Навантаження',
  'in use': 'зайнято',
  Usable: 'Доступно',
  Temperature: 'Температура',
  'Readings are only available for NVIDIA cards':
    'Показники доступні лише для карт NVIDIA',
  '{speed} rpm': '{speed} об/хв',
  '{speed} rpm, nothing connected?': '{speed} об/хв, нічого не під’єднано?',
  'of {size}': 'із {size}',
  '{letter}: free': '{letter}: вільно',
  '{free} of {size}': '{free} із {size}',
  Lighting: 'Підсвітка',
  Display: 'Дисплей',
  Windows: 'Windows',
  'Design the display': 'Оформити дисплей',
  'No lights found.': 'Підсвітку не знайдено.',
  'Check the connections': 'Перевірте підключення',
  'Switch theme': 'Змінити тему',
  'New theme': 'Нова тема',
  'Nothing connected': 'Нічого не під’єднано',
  'The board cannot count its LEDs. Enter how many are connected, or 0 for none.':
    'Плата не вміє рахувати світлодіоди. Введіть, скільки їх під’єднано, або 0, якщо жодного.',
  'No answer': 'Немає відповіді',
  'No lights that can be changed.': 'Немає підсвітки, яку можна змінити.',
  'Not connected': 'Не під’єднано',
  'not connected': 'не під’єднано',
  Waiting: 'Очікування',
  'DPI and buttons': 'DPI і кнопки',
  'Looking for devices…': 'Пошук пристроїв…',
  'Look again': 'Шукати знову',
  'No devices found': 'Пристроїв не знайдено',
  'Connect a device or switch it on, then look again. Programs of the makers, such as MSI Center, can hold a device for themselves.':
    'Під’єднайте або ввімкніть пристрій і шукайте знову. Програми виробників, як-от MSI Center, можуть займати пристрій.',
  'Number of LEDs on {name}': 'Кількість світлодіодів на {name}',
  'Up to {max}. 0 if nothing is connected.':
    'До {max}. 0, якщо нічого не під’єднано.',
  LEDs: 'LED',
  'Needs your attention': 'Потребує вашої уваги',
  Connections: 'Підключення',
  Connected: 'Під’єднано',
  'Needs permission': 'Потрібен дозвіл',
  Error: 'Помилка',
  'Allow memory control': 'Дозволити керувати пам’яттю',
  'Restart the display': 'Перезапустити дисплей',
  'Display of the cooler': 'Дисплей кулера',
  'Windows does not see the display. Check its USB cable, or switch the PC off at the power supply for 30 seconds.':
    'Windows не бачить дисплей. Перевірте його USB-кабель або вимкніть ПК і його блок живлення на 30 секунд.',
  'The display does not tell when it stays black. Then restart it. If that does not help, switch the PC off at the power supply for 30 seconds.':
    'Дисплей не повідомляє, що залишився чорним. У такому разі перезапустіть його. Якщо не допоможе, вимкніть ПК і його блок живлення на 30 секунд.',
  'Send again': 'Надіслати знову',
  'If the display shows its own picture instead of this one':
    'Якщо дисплей показує свою заставку замість цього зображення',
  'Restarting…': 'Перезапускається…',
  'Remove permission': 'Скасувати дозвіл',
  Background: 'Тло',
  'Choose file': 'Вибрати файл',
  'Search pictures': 'Шукати зображення',
  'Choose visible area': 'Видима ділянка',
  'Choose the visible area': 'Виберіть видиму ділянку',
  'Use this area': 'Використати цю ділянку',
  'Remove picture': 'Прибрати зображення',
  'PNG, JPEG, BMP, WebP, GIF, or an MP4, MOV or WebM video of up to a minute. Sound is left out.':
    'PNG, JPEG, BMP, WebP, GIF або відео MP4, MOV, WebM до однієї хвилини. Без звуку.',
  '{name}. Move it with the arrow keys.':
    '{name}. Переміщуйте клавішами зі стрілками.',
  'The video is long, so only the first minute is used.':
    'Відео довге, тому використано лише першу хвилину.',
  Layers: 'Шари',
  'Add a text': 'Додати текст',
  Text: 'Текст',
  'Add a reading, for example a temperature':
    'Додати показник, наприклад температуру',
  Reading: 'Показник',
  'Converting video, {progress}%': 'Перетворення відео, {progress}%',
  'Converting video': 'Перетворення відео',
  'Checking video…': 'Перевірка відео…',
  '{size}, the full display.': '{size}, увесь дисплей.',
  'The cooler shows this now.': 'Кулер показує це зараз.',
  'The cooler shows it when you apply this theme.':
    'Кулер покаже це, коли ви застосуєте тему.',
  'Search videos, GIFs and pictures': 'Пошук відео, GIF і зображень',
  GIFs: 'GIF',
  Pictures: 'Зображення',
  Kind: 'Вид',
  Videos: 'Відео',
  'Find online': 'Знайти в інтернеті',
  'On this PC': 'На цьому комп’ютері',
  'No video wallpapers yet. Get some below.':
    'Відеошпалер поки немає. Їх можна знайти нижче.',
  'More in the Steam Workshop': 'Ще в майстерні Steam',
  'Search videos': 'Шукати відео',
  'Choose a video and subscribe to it in Steam. When Steam has downloaded it, it appears above in full quality.':
    'Виберіть відео й підпишіться на нього в Steam. Коли Steam його завантажить, воно з’явиться вище в повній якості.',
  'Get in Steam: {title}': 'Отримати в Steam: {title}',
  'Windows cannot play this video. Save it as MP4 with H.264.':
    'Windows не може відтворити це відео. Збережіть його як MP4 з кодеком H.264.',
  'Search GIFs': 'Шукати GIF',
  Genre: 'Жанр',
  'Sort by': 'Сортування',
  Category: 'Категорія',
  Topic: 'Тема зображення',
  Type: 'Тип',
  Resolution: 'Роздільна здатність',
  Size: 'Розмір',
  Shape: 'Формат',
  'Small animated previews from the Steam Workshop, at most 256 pixels wide. They look soft on the display. Videos and pictures are sharp.':
    'Маленькі анімовані прев’ю з майстерні Steam, не більше 256 точок завширшки. На дисплеї вони нечіткі. Відео та зображення чіткі.',
  'The Steam Workshop': 'Майстерня Steam',
  'Pictures from wallhaven.cc. English words find the most.':
    'Зображення з wallhaven.cc. Найбільше знаходять англійські слова.',
  'Picture {id}, {resolution}': 'Зображення {id}, {resolution}',
  'Picture, {width} × {height}': 'Зображення, {width} × {height}',
  'Show on the display: {title}': 'Показати на дисплеї: {title}',
  'Downloading…': 'Завантаження…',
  Chosen: 'Вибрано',
  'Layers, front to back': 'Шари, від переднього до заднього',
  'Bring {name} forward': 'Перемістити «{name}» вперед',
  'Bring forward': 'Перемістити вперед',
  'Send {name} backward': 'Перемістити «{name}» назад',
  'Send backward': 'Перемістити назад',
  '{count} of {max} layers. Top of the list is in front.':
    'Шарів: {count} із {max}. Верхній у списку — спереду.',
  'Empty text': 'Порожній текст',
  '{count} of {max} characters': 'Символів: {count} із {max}',
  'Label in front': 'Підпис попереду',
  Label: 'Підпис',
  'No label': 'Без підпису',
  Color: 'Колір',
  'Saturation and brightness': 'Насиченість і яскравість',
  Hue: 'Відтінок',
  'Hex color': 'Колір у форматі hex',
  'Enter a color like #78d2ff.': 'Введіть колір, наприклад #78d2ff.',
  Alignment: 'Вирівнювання',
  'Align left': 'Ліворуч',
  'Align center': 'По центру',
  'Align right': 'Праворуч',
  Bold: 'Жирний',
  'Position {x}, {y}. Drag it, or use the arrow keys. Shift moves 10 pixels.':
    'Позиція {x}, {y}. Перетягуйте або користуйтеся стрілками. З Shift — крок 10 пікселів.',
  'Delete layer': 'Видалити шар',
  'Display of {name}': 'Дисплей теми «{name}»',
  'This file has no video': 'У цьому файлі немає відео',
  'The video could not be converted': 'Не вдалося перетворити відео',
  'The video is empty': 'Відео порожнє',
  'The video is damaged or has an unknown format':
    'Відео пошкоджене або має невідомий формат',
  'A frame could not be converted': 'Не вдалося перетворити кадр',
  'Reading the picture…': 'Читання зображення…',
  Zoom: 'Масштаб',
  'Visible area. Move it with the arrow keys.':
    'Видима ділянка. Переміщуйте клавішами зі стрілками.',
  'The frame has the shape of your display ({size}).':
    'Рамка має форму вашого дисплея ({size}).',
  'The display could not be asked for its size, so the frame uses {size}.':
    'Не вдалося дізнатися розмір дисплея, тому рамка має розмір {size}.',
  '{name}: speed by processor temperature':
    '{name}: швидкість за температурою процесора',
  'Lowest speed {speed}%': 'Мінімум {speed}%',
  'Always 100% by {temperature}°': 'Завжди 100% до {temperature}°',
  'Now {temperature} °C, {speed}%': 'Зараз {temperature} °C, {speed}%',
  'Point {number}: {temperature} °C, {speed}%. Move it with the arrow keys.':
    'Точка {number}: {temperature} °C, {speed}%. Переміщуйте клавішами зі стрілками.',
  'How {name} is controlled': 'Як керується {name}',
  'Fixed speed': 'Стала швидкість',
  'By temperature': 'За температурою',
  Speed: 'Швидкість',
  Point: 'Точка',
  'Heat, °C': 'Нагрів, °C',
  'Point {number}, temperature': 'Точка {number}, температура',
  'Speed, %': 'Швидкість, %',
  'Point {number}, speed': 'Точка {number}, швидкість',
  'To protect the processor, this one never runs below {minSpeed}% and always reaches 100% by {fullSpeedBy} °C, also at a fixed speed.':
    'Щоб захистити процесор, цей вентилятор ніколи не опускається нижче {minSpeed}% і завжди досягає 100% до {fullSpeedBy} °C, навіть за сталої швидкості.',
  'To protect the processor, this one never runs below {minSpeed}% and always reaches 100% by {fullSpeedBy} °C.':
    'Щоб захистити процесор, цей вентилятор ніколи не опускається нижче {minSpeed}% і завжди досягає 100% до {fullSpeedBy} °C.',
  'Runs at {minSpeed}% or more.': 'Працює на {minSpeed}% або швидше.',
  'Allow on the Fans page': 'Дозволити на сторінці «Вентилятори»',
  'Allow fan control': 'Дозволити керування вентиляторами',
  '{program} only lets administrators change the fans and read their speeds. The app installs a small Windows service for this, which accepts nothing but safe fan curves. Windows asks for your permission once.':
    '{program} дозволяє змінювати вентилятори й читати їхню швидкість лише адміністраторам. Для цього застосунок установить невелику службу Windows, яка приймає тільки безпечні криві. Windows один раз попросить вашого дозволу.',
  'The fan service does not answer': 'Служба вентиляторів не відповідає',
  'Installing it again usually helps. Windows asks for your permission.':
    'Зазвичай допомагає повторне встановлення. Windows попросить вашого дозволу.',
  'Install again': 'Установити знову',
  'The fan service has to be updated': 'Службу вентиляторів потрібно оновити',
  'Fan speeds and the temperature of the processor are only shown after that. Windows asks for your permission.':
    'Швидкість вентиляторів і температура процесора з’являться лише після цього. Windows попросить вашого дозволу.',
  Update: 'Оновити',
  'Working…': 'Виконується…',
  'Fans can only be controlled on the motherboards MSI PRO B850M-A WIFI PZ and Gigabyte B550M AORUS ELITE AX.':
    'Керувати вентиляторами можна лише на материнських платах MSI PRO B850M-A WIFI PZ і Gigabyte B550M AORUS ELITE AX.',
  'Do not change the fans': 'Не змінювати вентилятори',
  'Choose the fan profile that {name} turns on when you apply it.':
    'Виберіть профіль вентиляторів, який вмикає тема «{name}», коли ви її застосовуєте.',
  'Fan profile of this theme': 'Профіль вентиляторів цієї теми',
  'The profile in use stays.': 'Залишається поточний профіль.',
  'The lines are {names}. Change the curves on the {page}.':
    'Лінії: {names}. Змінити криві можна на {page}.',
  'Fans page': 'сторінці «Вентилятори»',
  'Not available on this PC': 'Недоступно на цьому ПК',
  'My fans': 'Мої вентилятори',
  'My fans {i}': 'Мої вентилятори {i}',
  'Your changes to {name} are not saved': 'Зміни в «{name}» не збережено',
  '{name} is built in, so your changes become a new profile':
    'Профіль «{name}» вбудований, тому зміни стануть новим профілем',
  'This copy of {name} becomes a new profile':
    'Ця копія «{name}» стане новим профілем',
  'Fan profile': 'Профіль вентиляторів',
  'In use': 'Активний',
  'New profile': 'Новий профіль',
  'A profile in use cannot be deleted': 'Активний профіль не можна видалити',
  'Use {name}': 'Увімкнути «{name}»',
  'processor now': 'процесор зараз',
  Fan: 'Вентилятор',
  'Fan service is ready': 'Служба вентиляторів готова',
  'Set in {program}': 'Задано в {program}',
  'The fans follow the curves you have chosen there. Take another profile, or make your own, to control them here.':
    'Вентилятори слідують кривим, які ви вибрали там. Щоб керувати ними тут, візьміть інший профіль або створіть свій.',
  'The curves set in {program}.': 'Криві, задані в {program}.',
  'The fans go back to the curves of {program}':
    'Вентилятори повернуться до кривих {program}',
  'Profile name': 'Назва профілю',
  Discard: 'Відкинути',
  'Save and use': 'Зберегти й увімкнути',
  'Themes that bring it along no longer change the fans. This cannot be undone.':
    'Теми з цим профілем більше не змінюватимуть вентилятори. Цю дію не можна скасувати.',
  'Remove the fan service?': 'Видалити службу вентиляторів?',
  'Remove service': 'Видалити службу',
  'The fans go back to the curves of {program}. Your profiles stay, and you can allow the service again later. Windows asks you to confirm.':
    'Вентилятори повернуться до кривих {program}. Ваші профілі залишаться, а службу можна буде дозволити знову. Windows попросить підтвердження.',
  Off: 'Вимкнено',
  On: 'Увімкнено',
  'Turn on': 'Увімкнути',
  'Turn off': 'Вимкнути',
  Effect: 'Ефект',
  Static: 'Статичний',
  'Nothing to control': 'Немає чим керувати',
  'Colors can be set here once a supported device is connected.':
    'Кольори можна буде налаштувати тут, коли буде під’єднано підтримуваний пристрій.',
  '{names} did not take the change': 'Зміну не прийнято: {names}',
  'These work on all of your devices. Choose one device to see everything it can do.':
    'Ці ефекти працюють на всіх ваших пристроях. Виберіть один пристрій, щоб побачити всі його можливості.',
  'This effect needs the app': 'Для цього ефекту потрібен застосунок',
  '{names} cannot show it alone. The app draws it in small steps, and it stops when you quit from the tray.':
    'Самостійно його не показує: {names}. Застосунок малює ефект дрібними кроками, і він зупиниться, коли ви вийдете через трей.',
  '{effect} chooses its own colors.': 'Ефект «{effect}» сам вибирає кольори.',
  Brightness: 'Яскравість',
  'Different zones': 'Різні зони',
  'What to light': 'Що підсвічувати',
  'All devices': 'Усі пристрої',
  'This color is already in the palette': 'Цей колір уже є в палітрі',
  'The palette can have at most {max} colors':
    'Найбільша кількість кольорів у палітрі: {max}',
  'Add {hex} to the palette': 'Додати {hex} до палітри',
  Palette: 'Палітра',
  'Use {hex}': 'Вибрати {hex}',
  'Remove from palette': 'Прибрати з палітри',
  'Remove {hex} from the palette': 'Прибрати {hex} з палітри',
  'Restore original': 'Повернути початкову',
  Buttons: 'Кнопки',
  'Press a button on the mouse and its row lights up here. DPI, media and keyboard actions work while the app runs, also in the tray. Choose “Cap, no button” where the mouse has a cap instead of a button.':
    'Натисніть кнопку на миші, і її рядок тут підсвітиться. Дії DPI, медіа та клавіатури працюють, поки застосунок запущено, зокрема в треї. Якщо замість кнопки стоїть заглушка, виберіть «Заглушка, кнопки немає».',
  'Cap, no button': 'Заглушка, кнопки немає',
  'Left side, back': 'Ліворуч ззаду',
  'Left side, front': 'Ліворуч спереду',
  'Under the mouse': 'Знизу миші',
  'Right side, back': 'Праворуч ззаду',
  'Right side, front': 'Праворуч спереду',
  'Action of {name}': 'Дія: {name}',
  'Default ({action})': 'Типово ({action})',
  'Pressed now': 'Натиснуто',
  Back: 'Назад',
  Forward: 'Вперед',
  'Cycle DPI': 'Перемикати DPI',
  'Next DPI level': 'Наступний рівень DPI',
  'Previous DPI level': 'Попередній рівень DPI',
  Keyboard: 'Клавіатура',
  Battery: 'Заряд',
  'Battery is low': 'Низький заряд',
  Charging: 'Заряджається',
  Charged: 'Заряджено',
  'On cable': 'Через кабель',
  'Google Chrome can take on the accent color too: open a new tab, press “Customize Chrome” and turn on “Follow device colors”.':
    'Google Chrome теж може брати колір акценту: відкрийте нову вкладку, натисніть «Налаштувати Chrome» й увімкніть «Підлаштовуватися до кольорів пристрою».',
  Mouse: 'Миша',
  'Middle click': 'Клік коліщатком',
  'Left click': 'Лівий клік',
  'Right click': 'Правий клік',
  DPI: 'DPI',
  Media: 'Медіа',
  'Play or pause': 'Відтворення або пауза',
  'Next track': 'Наступний трек',
  'Previous track': 'Попередній трек',
  'Volume up': 'Гучніше',
  'Volume down': 'Тихіше',
  Mute: 'Без звуку',
  Other: 'Інше',
  'Keyboard shortcut': 'Сполучення клавіш',
  'Now {dpi}': 'Зараз {dpi}',
  'Level {number}': 'Рівень {number}',
  'DPI of level {number}': 'DPI рівня {number}',
  'Remove level {number}': 'Прибрати рівень {number}',
  'Add level': 'Додати рівень',
  'Up to {max} levels, each from {minDpi} to {maxDpi}.':
    'Рівнів — до {max}, кожен від {minDpi} до {maxDpi}.',
  'Levels can be changed once the mouse has answered.':
    'Рівні можна змінити, коли миша відповість.',
  'Key for {label}': 'Клавіша: {label}',
  'Press a key…': 'Натисніть клавішу…',
  None: 'Немає',
  'Waiting for the mouse': 'Очікування миші',
  'Switch it on, move it or press a button to wake it.':
    'Увімкніть її, порухайте нею або натисніть кнопку, щоб розбудити.',
  'Your changes are sent as soon as it answers.':
    'Ваші зміни буде надіслано, щойно вона відповість.',
  'Set up the mouse with this app': 'Налаштовувати мишу в цьому застосунку',
  'The memory of the mouse stays as it is. The app sends these settings each time the mouse is switched on.':
    'Пам’ять миші не змінюється. Застосунок надсилає ці налаштування щоразу, коли миша вмикається.',
  'Back to Devices': 'Назад до пристроїв',
  'The theme': 'Тема',
  '{count} of {lights} lights have answered': 'Відповіло {count} із {lights}',
  'The lights are done. Now the display, Windows and the fans.':
    'Підсвітка готова. Тепер дисплей, Windows і вентилятори.',
  '{name} did not answer': 'немає відповіді від {name}',
  '{site} did not answer': 'Немає відповіді: {site}',
  'not everything worked': 'не все вдалося',
  '{name} is on, but {what}': 'Тему «{name}» увімкнено, але {what}',
  'Undo changes': 'Скасувати зміни',
  'Save to theme': 'Зберегти в тему',
  Edit: 'Редагувати',
  Animated: 'Анімація',
  'Fans stay as they are.': 'Вентилятори без змін.',
  'Fans: {fans}.': 'Вентилятори: {fans}.',
  'More for {name}': 'Більше дій: {name}',
  'Replace colors with current lighting':
    'Замінити кольори поточною підсвіткою',
  'Create theme': 'Створити тему',
  'It starts with the lights you have on now. Add a display picture and a Windows look next.':
    'Вона почнеться з поточної підсвітки. Далі додайте зображення для дисплея й вигляд Windows.',
  'Replace the colors of {name}?': 'Замінити кольори теми «{name}»?',
  'Replace colors': 'Замінити кольори',
  Now: 'Зараз',
  After: 'Після',
  'Its colors, display and Windows look are removed. Your PC keeps the look it has now. This cannot be undone.':
    'Її кольори, дисплей і вигляд Windows буде видалено. ПК збереже теперішній вигляд. Цю дію не можна скасувати.',
  'Save your lights in {name}?': 'Зберегти підсвітку в «{name}»?',
  'Do not save': 'Не зберігати',
  'You changed lights that are not in {name} yet. They are lost when you switch to {next} without saving.':
    'Ви змінили підсвітку, якої ще немає в темі «{name}». Якщо перейти до «{next}» без збереження, зміни буде втрачено.',
  'Transparent window': 'Прозоре вікно',
  Transparency: 'Прозорість',
  'Same as Windows': 'Як у Windows',
  'Transparency effects are turned off in Windows, so nothing shows through.':
    'У Windows вимкнено ефекти прозорості, тому нічого не просвічує.',
  'Text outside the panels can be hard to read over bright windows.':
    'Текст поза панелями може бути важко прочитати на тлі яскравих вікон.',
  'The color follows the accent color of Windows.':
    'Колір відповідає кольору акценту Windows.',
  'Saved as {path}.': 'Збережено як {path}.',
  'Your previous settings are in {previous}.':
    'Попередні налаштування збережено в {previous}.',
  Backup: 'Резервна копія',
  'One file with all themes, pictures, wallpapers, your palette, these settings and the LED counts. Keep it on another drive before you reinstall Windows.':
    'Один файл з усіма темами, зображеннями, шпалерами, палітрою, цими налаштуваннями й кількістю світлодіодів. Збережіть його на іншому диску перед перевстановленням Windows.',
  Export: 'Експорт',
  Import: 'Імпорт',
  'Backup imported': 'Копію імпортовано',
  'Backup saved': 'Копію збережено',
  'Replace everything with this backup?': 'Замінити все цією копією?',
  'Importing…': 'Імпорт…',
  'Replace and import': 'Замінити й імпортувати',
  File: 'Файл',
  'Pictures and wallpapers': 'Зображення та шпалери',
  'Palette colors': 'Кольори палітри',
  'Your present themes, palette and settings are replaced. A copy of them is kept, and your saved wallpapers stay.':
    'Поточні теми, палітру й налаштування буде замінено. Їхня копія збережеться, а збережені шпалери залишаться.',
  Language: 'Мова',
  'Changes at once. The names of your themes and files stay as they are.':
    'Змінюється одразу. Назви ваших тем і файлів залишаються без змін.',
  'Installing version {version}': 'Установлення версії {version}',
  'Downloading version {version}': 'Завантаження версії {version}',
  'Downloading version {version}, {percent}%':
    'Завантаження версії {version}, {percent}%',
  'The app closes and opens again by itself.':
    'Застосунок сам закриється й відкриється знову.',
  'Version {version} could not be installed':
    'Не вдалося встановити версію {version}',
  'Version {version} is available': 'Доступна версія {version}',
  'Version {version} is available.': 'Доступна версія {version}.',
  'Download updates in the background': 'Завантажувати оновлення у фоні',
  'The app only asks to restart once a new version is downloaded.':
    'Застосунок попросить лише перезапуск, коли нову версію вже завантажено.',
  'Version {version} is downloaded': 'Версію {version} завантажено',
  'Restart and update': 'Перезапустити й оновити',
  'Update now': 'Оновити зараз',
  Later: 'Пізніше',
  'Looking for a new version…': 'Пошук нової версії…',
  'This is the newest version.': 'Це найновіша версія.',
  'Looks for new versions when it starts.':
    'Шукає нові версії під час запуску.',
  'What is new': 'Що нового',
  'What is new in version {version}': 'Що нового у версії {version}',
  'Look for updates': 'Перевірити оновлення',
  'Start with Windows': 'Запускати разом із Windows',
  'Only the installed app can start with Windows.':
    'Разом із Windows може запускатися лише встановлений застосунок.',
  'The app starts hidden in the tray. Closing the window also keeps it there.':
    'Застосунок запускається приховано в треї. Після закриття вікна він теж залишається там.',
  'Save to My wallpapers': 'Зберегти в «Мої шпалери»',
  'Your own wallpapers still work.': 'Ваші власні шпалери працюють і далі.',
  'Everything you save or set is added to My wallpapers.':
    'Усе, що ви зберігаєте чи встановлюєте, додається до «Моїх шпалер».',
  Desktop: 'Робочий стіл',
  'Lock screen': 'Екран блокування',
  'Desktop and lock screen': 'Робочий стіл та екран блокування',
  'Delete this picture?': 'Видалити це зображення?',
  'Delete picture': 'Видалити зображення',
  'Delete this picture': 'Видалити це зображення',
  'It is also taken out of {names}. This cannot be undone.':
    'Його також буде прибрано з тем: {names}. Цю дію не можна скасувати.',
  'The copy in this app is deleted. This cannot be undone.':
    'Копію в застосунку буде видалено. Цю дію не можна скасувати.',
  'Wallpaper Engine, {kind}': 'Wallpaper Engine, {kind}',
  'Wallpaper Engine: {title}': 'Wallpaper Engine: {title}',
  'Put {title} back': 'Повернути «{title}»',
  'Take {title} off this list': 'Прибрати «{title}» зі списку',
  'Put back': 'Повернути',
  'Take off this list': 'Прибрати зі списку',
  'Unsubscribe from {title} in Steam':
    'Скасувати підписку на «{title}» у Steam',
  'Unsubscribe in Steam': 'Скасувати підписку в Steam',
  'Find pictures': 'Знайти зображення',
  'No wallpapers yet': 'Шпалер ще немає',
  'Add pictures from your PC, or look for new ones.':
    'Додайте зображення з ПК або знайдіть нові.',
  'Show wallpapers taken off this list':
    'Показувати прибрані зі списку шпалери',
  'Show wallpapers taken off this list ({count})':
    'Показувати прибрані зі списку шпалери ({count})',
  'Wallpaper Engine is not running, so its wallpapers are not listed.':
    'Wallpaper Engine не запущено, тому його шпалер немає у списку.',
  'To delete the files of a Wallpaper Engine wallpaper, unsubscribe in Steam.':
    'Щоб видалити файли шпалер Wallpaper Engine, скасуйте підписку в Steam.',
  'Used by {names}': 'Використовується: {names}',
  'Saved picture': 'Збережене зображення',
  'Nothing found for “{text}”': 'За запитом «{text}» нічого не знайдено',
  'Nothing found': 'Нічого не знайдено',
  'Clear search': 'Очистити пошук',
  'Check the spelling, or use fewer filters.':
    'Перевірте написання або приберіть частину фільтрів.',
  'Searching…': 'Пошук…',
  'Show more': 'Показати більше',
  'Press Get in Steam and subscribe there. When Steam has downloaded the wallpaper, you can set it here. Wallpaper Engine has to be running.':
    'Натисніть «Отримати в Steam» і підпишіться там. Коли Steam завантажить шпалери, їх можна буде встановити тут. Wallpaper Engine має бути запущено.',
  'Subscribers: {count}': 'Підписників: {count}',
  'Waiting for Steam…': 'Очікування Steam…',
  'Get in Steam': 'Отримати в Steam',
  'Taking a picture…': 'Створення знімка…',
  'Taking a picture of the wallpaper…': 'Створення знімка шпалер…',
  'My wallpapers': 'Мої шпалери',
  'Search my wallpapers': 'Шукати в моїх шпалерах',
  'Steam Workshop': 'Майстерня Steam',
  'Search the Workshop': 'Шукати в майстерні',
  'Search wallhaven.cc, best in English':
    'Шукати на wallhaven.cc, найкраще англійською',
  'Where to look': 'Де шукати',
  'Add pictures': 'Додати зображення',
  'For theme': 'Для теми',
  'Wallpapers belong to a theme': 'Шпалери належать до теми',
  'Go to Themes': 'Перейти до тем',
  'Create a theme first, then set its desktop and lock screen here. You can already save pictures.':
    'Спочатку створіть тему, а потім налаштуйте тут її робочий стіл та екран блокування. Зберігати зображення можна вже зараз.',
  '{screen} changed and saved in {name}.':
    '{screen}: змінено й збережено в темі «{name}».',
  '{screen} saved in {name}. Apply the theme to see it.':
    '{screen}: збережено в темі «{name}». Застосуйте тему, щоб побачити.',
  'Smooth taskbar': 'Панель завдань Smooth',
  'Changes wait here, because Smooth restarts for a moment.':
    'Зміни чекають тут, бо Smooth на мить перезапускається.',
  'Change with this theme': 'Змінювати з цією темою',
  'Change Smooth with this theme': 'Змінювати Smooth з цією темою',
  Theme: 'Режим',
  'Theme of Smooth': 'Режим Smooth',
  'Accent color': 'Колір акценту',
  'Accent color of Smooth': 'Колір акценту Smooth',
  'Seen through panels': 'Що видно крізь панелі',
  'Panel transparency': 'Прозорість панелей',
  'Apply to Smooth': 'Застосувати до Smooth',
  'Like Windows': 'Як у Windows',
  Dark: 'Темний',
  Light: 'Світлий',
  'From wallpaper': 'Зі шпалер',
  'Own color': 'Свій колір',
  'Windows behind': 'Вікна позаду',
  'Wallpaper only': 'Лише шпалери',
  Nothing: 'Нічого',
  'Reading your wallpapers…': 'Читання ваших шпалер…',
  'You have no wallpapers yet.': 'У вас ще немає шпалер.',
  'Wallpaper Engine is not running. Start it and open this list again to see its wallpapers.':
    'Wallpaper Engine не запущено. Запустіть його й відкрийте цей список знову, щоб побачити його шпалери.',
  'The lock screen cannot move, so Wallpaper Engine wallpapers become a still picture. That takes some seconds.':
    'Екран блокування не може рухатися, тому шпалери Wallpaper Engine стануть нерухомим зображенням. Це займе кілька секунд.',
  'Wallpaper Engine has to be running when the theme is applied.':
    'Під час застосування теми Wallpaper Engine має бути запущено.',
  'Find more': 'Знайти ще',
  'Choose a picture file': 'Вибрати файл зображення',
  'Do not change': 'Не змінювати',
  Sound: 'Звук',
  'Desktop picture': 'Зображення робочого стола',
  'Moving wallpaper': 'Рухомі шпалери',
  'Same as moving wallpaper': 'Як рухомі шпалери',
  'Only the picture is shown': 'Показується лише зображення',
  'Choose a picture too. It is seen whenever Wallpaper Engine does not run.':
    'Виберіть і зображення: його видно щоразу, коли Wallpaper Engine не запущено.',
  'The moving wallpaper of the theme covers this picture.':
    'Це зображення закривають рухомі шпалери теми.',
  'Same as desktop': 'Як на робочому столі',
  'Windows look': 'Вигляд Windows',
  'Windows mode': 'Режим Windows',
  'Anything set to “Do not change” stays the way the previous theme left it.':
    'Усе з позначкою «Не змінювати» залишається таким, як було в попередній темі.',
  '{title} of this theme': '{title} цієї теми',
  'No preview': 'Немає ескізу',
  'Not changed by this theme': 'Ця тема не змінює',
  'No theme yet': 'Теми ще немає',
  'No themes yet': 'Тем ще немає',
  'Set the lights the way you like them, then keep them as a theme. You can add a display picture and a Windows look later.':
    'Налаштуйте підсвітку на свій смак і збережіть її як тему. Зображення для дисплея й вигляд Windows можна додати пізніше.',
  'Set lights': 'Налаштувати підсвітку',
  'New theme from current lighting': 'Нова тема з поточної підсвітки',
  'New from current lighting': 'Нова з поточної підсвітки',
  'No theme is on': 'Жодну тему не ввімкнено',
  'Choose one below. Until then your PC keeps its look.':
    'Виберіть тему нижче. До того ПК зберігає свій вигляд.',
  'Set the lights the way you like them, then press “New from current lighting”.':
    'Налаштуйте підсвітку на свій смак, а потім натисніть «Нова з поточної підсвітки».',
  'Back to Themes': 'Назад до тем',
  'Theme to edit': 'Тема для редагування',
  'Parts of the theme': 'Частини теми',
  'Lights are edited live': 'Підсвітка змінюється наживо',
  'Apply {name} and edit': 'Застосувати «{name}» і редагувати',
  'You see every change on your devices, so {name} has to be the active theme first.':
    'Кожну зміну видно на ваших пристроях, тому спершу тема «{name}» має стати активною.',
  'Apply the last theme when the app starts':
    'Застосовувати останню тему під час запуску',
  Pump: 'Помпа',
  'Quick panel': 'Швидка панель',
  'No theme yet. Open the app to create one.':
    'Тем ще немає. Відкрийте застосунок, щоб створити тему.',
  'Not everything worked': 'Не все вдалося',
  'Open the app to see why.': 'Відкрийте застосунок, щоб дізнатися чому.',
  Open: 'Відкрити',
  Quit: 'Вийти',
};

/** Words that come from Rust or a website. */
export const names: Record<keyof typeof ruNames, string> = {
  Static: 'Статичний',
  Off: 'Вимкнено',
  Breathing: 'Дихання',
  'Color cycle': 'Зміна кольорів',
  Rainbow: 'Веселка',
  Flashing: 'Спалахи',
  'Double flash': 'Подвійний спалах',
  Marquee: 'Рухомий рядок',
  Meteor: 'Метеор',
  Staircase: 'Сходи',
  Flowers: 'Квіти',
  Wave: 'Хвиля',
  'Vertical wave': 'Вертикальна хвиля',
  'Wave from the center': 'Хвиля від центру',
  Fountain: 'Фонтан',
  Galaxy: 'Галактика',
  Rotation: 'Обертання',
  Ripple: 'Брижі',
  'Single point': 'Одна точка',
  Grid: 'Сітка',
  'Flowing light': 'Плинне світло',
  Rain: 'Дощ',
  Windmill: 'Вітряк',
  Diagonal: 'Діагональ',
  Rhythm: 'Ритм',
  Silent: 'Тихий',
  Balanced: 'Баланс',
  Performance: 'Потужний',
  Keys: 'Клавіші',
  'Side lights': 'Бічні смуги',
  'Gigabyte graphics card': 'Відеокарта Gigabyte',
  'MSI motherboard': 'Материнська плата MSI',
  'Gigabyte motherboard': 'Материнська плата Gigabyte',
  'Logitech keyboard': 'Клавіатура Logitech',
  'Memory via iCUE': 'Пам’ять через iCUE',
  'Memory via MSI Center': 'Пам’ять через MSI Center',
  'NuPhy keyboard': 'Клавіатура NuPhy',
  'Logitech mouse': 'Миша Logitech',
  'Ocypus LCD': 'Дисплей Ocypus',
  'CPU load': 'Навантаження процесора',
  'CPU temperature': 'Температура процесора',
  'RAM usage': 'Зайнято пам’яті',
  'GPU load': 'Навантаження відеокарти',
  'GPU temperature': 'Температура відеокарти',
  'GPU memory usage': 'Зайнято відеопам’яті',
  'Disk usage': 'Зайнято на диску',
  'Disk temperature': 'Температура диска',
  'Pump speed': 'Швидкість помпи',
  'CPU Fan 1 speed': 'Швидкість CPU Fan 1',
  'SYS Fan 1 speed': 'Швидкість SYS Fan 1',
  'SYS Fan 2 speed': 'Швидкість SYS Fan 2',
  'SYS Fan 3 speed': 'Швидкість SYS Fan 3',
  Pump: 'Помпа',
  Fan: 'Вент.',
  'Best match': 'Найкраща відповідність',
  'Most popular': 'Найпопулярніші',
  Newest: 'Найновіші',
  'All categories': 'Усі категорії',
  General: 'Загальне',
  Anime: 'Аніме',
  People: 'Люди',
  'All topics': 'Усі теми',
  Abstract: 'Абстракція',
  Animals: 'Тварини',
  Animal: 'Тварини',
  Cars: 'Автомобілі',
  Cats: 'Коти',
  City: 'Місто',
  Cyberpunk: 'Кіберпанк',
  Dark: 'Темне',
  'Digital art': 'Цифрове мистецтво',
  'Fantasy art': 'Фентезі',
  Fantasy: 'Фентезі',
  Forest: 'Ліс',
  Landscape: 'Краєвид',
  Minimalism: 'Мінімалізм',
  Motorcycle: 'Мотоцикли',
  Mountains: 'Гори',
  Movies: 'Фільми',
  Nature: 'Природа',
  Night: 'Ніч',
  'Pixel art': 'Піксель-арт',
  Samurai: 'Самураї',
  'Science fiction': 'Наукова фантастика',
  'Sci-Fi': 'Наукова фантастика',
  Sea: 'Море',
  Space: 'Космос',
  Sunset: 'Захід сонця',
  Technology: 'Технології',
  'Video games': 'Відеоігри',
  Winter: 'Зима',
  'All genres': 'Усі жанри',
  Cartoon: 'Мультфільми',
  Game: 'Ігри',
  Girls: 'Дівчата',
  Guys: 'Хлопці',
  Medieval: 'Середньовіччя',
  Memes: 'Меми',
  Music: 'Музика',
  Relaxing: 'Релакс',
  Retro: 'Ретро',
  Sports: 'Спорт',
  Television: 'Телебачення',
  Vehicle: 'Транспорт',
  'Any size': 'Будь-який розмір',
  'Full HD or larger': 'Full HD або більше',
  '2K or larger': '2K або більше',
  '4K or larger': '4K або більше',
  'Any shape': 'Будь-який формат',
  'All types': 'Усі типи',
  Picture: 'Зображення',
  Video: 'Відео',
  Scene: 'Сцена',
  Web: 'Вебсторінка',
  video: 'відео',
  scene: 'сцена',
  web: 'вебсторінка',
  'Any resolution': 'Будь-яка роздільна здатність',
  'via iCUE': 'через iCUE',
  'via MSI Center': 'через MSI Center',
};

/** Messages of Rust, see `errorText`. */
export const errors: Record<keyof typeof ruErrors, string> = {
  'Install the app to start it with Windows':
    'Установіть застосунок, щоб запускати його разом із Windows',
  'Start with Windows could not be changed: {error}':
    'Не вдалося змінити запуск разом із Windows: {error}',
  'Choose a video first': 'Спочатку виберіть відео',
  'Could not read the video: {error}': 'Не вдалося прочитати відео: {error}',
  'The video can be at most 500 MB': 'Відео може мати щонайбільше 500 МБ',
  'The video is missing': 'Відео немає',
  'The profile is missing': 'Теми немає',
  'This profile no longer exists': 'Цієї теми вже немає',
  'Could not read the picture: {error}':
    'Не вдалося прочитати зображення: {error}',
  'Could not save the picture: {error}':
    'Не вдалося зберегти зображення: {error}',
  'Could not delete the picture: {error}':
    'Не вдалося видалити зображення: {error}',
  'The picture file is missing': 'Файлу зображення немає',
  'The picture is empty': 'Зображення порожнє',
  'This picture is no longer saved': 'Це зображення вже не збережено',
  'This picture does not exist': 'Такого зображення немає',
  'This GIF does not exist': 'Такого GIF немає',
  'This GIF is not available any more': 'Цей GIF більше не доступний',
  'The chosen area is outside the picture':
    'Вибрана ділянка виходить за межі зображення',
  'GIF and WebP files can be at most 64 MB':
    'Файли GIF і WebP можуть мати щонайбільше 64 МБ',
  'The animation is damaged: {error}': 'Анімацію пошкоджено: {error}',
  'The animation is too long (at most {max} frames)':
    'Анімація задовга (кадрів — щонайбільше {max})',
  'This Wallpaper Engine wallpaper is no longer installed':
    'Ці шпалери Wallpaper Engine більше не встановлено',
  'This wallpaper is not installed': 'Ці шпалери не встановлено',
  'Wallpaper Engine is not running': 'Wallpaper Engine не запущено',
  'Wallpaper Engine could not be reached: {error}':
    'Не вдалося зв’язатися з Wallpaper Engine: {error}',
  'Wallpaper Engine did not show this wallpaper':
    'Wallpaper Engine не показав ці шпалери',
  'Choose a desktop wallpaper first':
    'Спочатку виберіть шпалери робочого стола',
  'Could not change the wallpaper: {error}':
    'Не вдалося змінити шпалери: {error}',
  'Could not change the moving wallpaper: {error}':
    'Не вдалося змінити рухомі шпалери: {error}',
  'Could not change the lock screen: {error}':
    'Не вдалося змінити екран блокування: {error}',
  'Could not change the Windows colors: {error}':
    'Не вдалося змінити кольори Windows: {error}',
  'Could not change the look of Smooth: {error}':
    'Не вдалося змінити вигляд Smooth: {error}',
  'Windows did not answer': 'Windows не відповіла',
  'its settings are damaged: {error}': 'його налаштування пошкоджено: {error}',
  'Smooth was not found on this PC': 'Smooth не знайдено на цьому ПК',
  'it could not be started again: {error}':
    'його не вдалося запустити знову: {error}',
  'it did not close, so nothing was changed':
    'він не закрився, тому нічого не змінено',
  'Smooth does not allow this transparency':
    'Smooth не дозволяє таку прозорість',
  'The LEDs of this device cannot be changed':
    'Світлодіоди цього пристрою не можна змінити',
  'Unknown integration {id}': 'Невідоме підключення {id}',
  'Unknown device {id}': 'Невідомий пристрій {id}',
  '{name}: each point needs a higher temperature than the one before, and no lower speed':
    '{name}: кожна точка має мати вищу температуру, ніж попередня, і не меншу швидкість',
  '{name}: the last point is too high': '{name}: остання точка зависоко',
  '{name}: the speed has to be at least {min}%':
    '{name}: швидкість має бути не менше ніж {min}%',
  '{name} cools the processor, so it has to reach 100% at {temperature} °C or earlier':
    '{name} охолоджує процесор, тому має досягати 100% за {temperature} °C або раніше',
  'The fans of this motherboard are not supported':
    'Вентилятори цієї материнської плати не підтримуються',
  'The fan helper could not be changed: {error}':
    'Не вдалося змінити службу вентиляторів: {error}',
  'The fan helper did not answer: {error}':
    'Служба вентиляторів не відповіла: {error}',
  'the folder could not be removed': 'не вдалося видалити папку',
  'the service did not react': 'служба не відреагувала',
  'The permission was not given': 'Дозвіл не надано',
  'The permission was not changed': 'Дозвіл не змінено',
  'Could not ask for permission: {error}':
    'Не вдалося запитати дозвіл: {error}',
  'The curves of MSI Center could not be read':
    'Не вдалося прочитати криві MSI Center',
  'This fan profile no longer exists': 'Цього профілю вентиляторів уже немає',
  'This fan profile is in use. Choose another one first.':
    'Цей профіль вентиляторів активний. Спочатку виберіть інший.',
  'Fan control is not set up. Open the Fans page to allow it.':
    'Керування вентиляторами не налаштовано. Дозвольте його на сторінці «Вентилятори».',
  'MSI Center refused to change {name}': 'MSI Center відмовився змінити {name}',
  'MSI Center did not answer': 'MSI Center не відповів',
  'The service of MSI Center is not running': 'Службу MSI Center не запущено',
  'Gigabyte Control Center could not be reached: {error}':
    'Не вдалося зв’язатися з Gigabyte Control Center: {error}',
  'Gigabyte Control Center did not answer':
    'Gigabyte Control Center не відповів',
  'Gigabyte Control Center lists other fans than expected':
    'Gigabyte Control Center показує інші вентилятори, ніж очікувалося',
  'Gigabyte Control Center does not know the temperature of the processor':
    'Gigabyte Control Center не знає температуру процесора',
  'Gigabyte Control Center uses an unknown fan curve':
    'У Gigabyte Control Center стоїть невідома крива вентилятора',
  'Gigabyte Control Center did not take the fan curves':
    'Gigabyte Control Center не прийняв криві вентиляторів',
  'The fan curves of Gigabyte could not be stored: {error}':
    'Не вдалося зберегти криві Gigabyte: {error}',
  'This fan profile was made for another motherboard':
    'Цей профіль вентиляторів створено для іншої материнської плати',
  'The fan curves are not valid': 'Криві вентиляторів неправильні',
  'MSI Center could not be reached: {error}':
    'Не вдалося зв’язатися з MSI Center: {error}',
  'The sensors of MSI Center could not be read: {error}':
    'Не вдалося прочитати датчики MSI Center: {error}',
  'Unknown sensors of MSI Center: {error}':
    'Невідомі датчики MSI Center: {error}',
  'The mouse refused a setting (error {code})':
    'Миша відхилила налаштування (помилка {code})',
  'The mouse does not answer': 'Миша не відповідає',
  'Switch the mouse on or move it to wake it up.':
    'Увімкніть мишу або порухайте нею, щоб розбудити.',
  'This mouse light does not exist': 'Такої підсвітки миші немає',
  'The mouse was not found': 'Мишу не знайдено',
  'These mouse settings are not valid': 'Ці налаштування миші неправильні',
  'The display hangs. Quit the app, shut the PC down and switch off its power supply for 30 seconds.':
    'Дисплей завис. Вийдіть із застосунку, вимкніть ПК і його блок живлення на 30 секунд.',
  'Lost the connection to the display: {error}':
    'Утрачено зв’язок із дисплеєм: {error}',
  'The display did not restart': 'Дисплей не перезапустився',
  'The display was not found on USB.': 'Дисплей не знайдено на USB.',
  'The Ocypus display was not found on USB.':
    'Дисплей Ocypus не знайдено на USB.',
  'Could not open the display on {port} ({error}). Quit Ocypus Display completely, including its tray icon.':
    'Не вдалося відкрити дисплей на {port} ({error}). Повністю закрийте Ocypus Display, зокрема його значок у треї.',
  'The display has no lighting': 'Дисплей не має підсвітки',
  'This display is not supported ({model}, firmware {version})':
    'Цей дисплей не підтримується ({model}, прошивка {version})',
  'the display did not answer': 'дисплей не відповів',
  'the display sent an unknown answer ({count} bytes)':
    'дисплей надіслав невідому відповідь ({count} Б)',
  'A display can have at most {max} layers':
    'На дисплеї може бути щонайбільше {max} шарів',
  'A layer is outside the display or its text is too long':
    'Шар виходить за межі дисплея або його текст задовгий',
  'Could not save the backup: {error}':
    'Не вдалося зберегти резервну копію: {error}',
  'Could not import the backup: {error}':
    'Не вдалося імпортувати резервну копію: {error}',
  'Could not open the backup: {error}':
    'Не вдалося відкрити резервну копію: {error}',
  'The backup could not be unpacked: {error}':
    'Не вдалося розпакувати резервну копію: {error}',
  'The backup is damaged: {error}': 'Резервну копію пошкоджено: {error}',
  '{name} in the backup is too large':
    'Файл {name} у резервній копії завеликий',
  'This file is not a backup of this app':
    'Цей файл не є резервною копією цього застосунку',
  'This file is not a backup': 'Цей файл не є резервною копією',
  'This backup was made by a newer version of this app. Update it first.':
    'Цю копію створено новішою версією застосунку. Спочатку оновіть його.',
  'the transparency is not valid': 'неправильна прозорість',
  'the fan profile {name} is not valid':
    'неправильний профіль вентиляторів «{name}»',
  'the profile {name} is not valid': 'неправильна тема «{name}»',
  'The transparency has to be between 0 and 100%':
    'Прозорість має бути від 0 до 100%',
  'The volume has to be between 0 and 100%': 'Гучність має бути від 0 до 100%',
  'Could not save the profiles: {error}': 'Не вдалося зберегти теми: {error}',
  'There is no lighting to save. Check the connections on the Devices page.':
    'Немає підсвітки, яку можна зберегти. Перевірте підключення на сторінці «Пристрої».',
  'Enter a name of up to 40 characters': 'Введіть назву до 40 символів',
  'No lighting devices are connected':
    'Не під’єднано жодного пристрою з підсвіткою',
  '{name} is not connected': '{name} не під’єднано',
  'The light controller of the graphics card gave an unknown answer: {answer}':
    'Контролер підсвітки відеокарти дав невідому відповідь: {answer}',
  'The graphics card was not found': 'Відеокарту не знайдено',
  'Only the Gigabyte RTX 5070 Ti Eagle OC ICE is supported.':
    'Підтримується лише Gigabyte RTX 5070 Ti Eagle OC ICE.',
  'This light of the graphics card does not exist':
    'Такої підсвітки відеокарти немає',
  '{name} does not have this effect': '{name} не має цього ефекту',
  'The light controller of the board could not be opened: {error}':
    'Не вдалося відкрити контролер підсвітки плати: {error}',
  'The board did not accept a color: {error}':
    'Плата не прийняла колір: {error}',
  'Only the MSI PRO B850M-A WIFI PZ is supported.':
    'Підтримується лише MSI PRO B850M-A WIFI PZ.',
  'Enter how many LEDs are connected to the board on the Devices page.':
    'Введіть на сторінці «Пристрої», скільки світлодіодів під’єднано до плати.',
  'This light of the board does not exist': 'Такої підсвітки плати немає',
  'The light controller of the board was not found':
    'Контролер підсвітки плати не знайдено',
  'The keyboard was not found': 'Клавіатуру не знайдено',
  'Start iCUE to change the color of the memory.':
    'Запустіть iCUE, щоб змінювати колір пам’яті.',
  'iCUE does not let other programs change colors. Turn on its SDK in the settings of iCUE.':
    'iCUE не дозволяє іншим програмам змінювати кольори. Увімкніть SDK у налаштуваннях iCUE.',
  'iCUE refused the color (error {code})':
    'iCUE відхилила колір (помилка {code})',
  "Corsair's SDK could not be loaded: {error}":
    'Не вдалося завантажити SDK від Corsair: {error}',
  "Corsair's SDK could not be saved: {error}":
    'Не вдалося зберегти SDK від Corsair: {error}',
  "The download of Corsair's SDK is not the known file":
    'Завантажений SDK від Corsair не збігається з перевіреним файлом',
  'The keyboard does not answer': 'Клавіатура не відповідає',
  'The keyboard refused a setting (error {code})':
    'Клавіатура відхилила налаштування (помилка {code})',
  'This version of the keyboard is not supported':
    'Ця версія клавіатури не підтримується',
  '{name} has no LEDs here. Enter how many there are on the Devices page.':
    '{name}: тут немає світлодіодів. Введіть їхню кількість на сторінці «Пристрої».',
  'This header does not exist': 'Такого роз’єму немає',
  'A header can have up to {max} LEDs':
    'Світлодіодів на роз’ємі — щонайбільше {max}',
  'Could not change the memory color: {error}':
    'Не вдалося змінити колір пам’яті: {error}',
  'MSI Center is applying other lighting settings, try again':
    'MSI Center застосовує інші налаштування підсвітки, спробуйте ще раз',
  'MSI Center stores its selected devices in an unknown format':
    'MSI Center зберігає вибрані пристрої в невідомому форматі',
  'MSI Center stores its settings in an unknown format':
    'MSI Center зберігає налаштування в невідомому форматі',
  'The MSI Center lighting service did not apply the color':
    'Служба підсвітки MSI Center не застосувала колір',
  'MSI Center with Mystic Light was not found.':
    'MSI Center із Mystic Light не знайдено.',
  'MSI Center does not list any memory in a known format.':
    'MSI Center не показує пам’ять у відомому форматі.',
  'The MSI Center lighting service is not running.':
    'Службу підсвітки MSI Center не запущено.',
  'The MSI Center lighting service is not running':
    'Службу підсвітки MSI Center не запущено',
  "Windows has to allow this app to change MSI Center's lighting settings.":
    'Windows має дозволити цьому застосунку змінювати налаштування підсвітки MSI Center.',
  'This memory module does not exist': 'Такого модуля пам’яті немає',
  'The memory has no {effect} effect': 'Пам’ять не має ефекту «{effect}»',
  'This keyboard light has no {effect} effect':
    'Ця підсвітка клавіатури не має ефекту «{effect}»',
  'This keyboard light does not exist': 'Такої підсвітки клавіатури немає',
  'NuPhy Air75 V3: {error}': 'NuPhy Air75 V3: {error}',
  'the keyboard refused command {id}': 'клавіатура відхилила команду {id}',
  'the keyboard is in the unknown mode {mode}':
    'клавіатура в невідомому режимі {mode}',
  'the keyboard sent too little data': 'клавіатура надіслала замало даних',
  'the keyboard did not answer': 'клавіатура не відповіла',
  'Changing the light needs the USB cable. Connect it and switch the keyboard to wired mode. The color stays after unplugging.':
    'Щоб змінити підсвітку, потрібен кабель USB. Під’єднайте його й перемкніть клавіатуру в дротовий режим. Колір залишиться після від’єднання.',
  'No NuPhy Air75 V3 is connected with a USB cable.':
    'Жодної NuPhy Air75 V3 не під’єднано кабелем USB.',
  'The NVIDIA driver is not supported': 'Цей драйвер NVIDIA не підтримується',
  'The NVIDIA driver has no function {number}':
    'Драйвер NVIDIA не має функції {number}',
  'The NVIDIA driver reports error {code}':
    'Драйвер NVIDIA повідомляє про помилку {code}',
  'Lost the connection to OpenRGB: {error}':
    'Утрачено зв’язок з OpenRGB: {error}',
  'OpenRGB 1.0 or newer is required (server uses SDK protocol {version}, this app needs {needed})':
    'Потрібен OpenRGB 1.0 або новіший (сервер використовує протокол SDK {version}, а застосунку потрібен {needed})',
  'OpenRGB rejected the request (status {code})':
    'OpenRGB відхилив запит (стан {code})',
  'Optional. Only for devices this app cannot control itself.':
    'Необов’язково. Лише для пристроїв, якими цей застосунок не може керувати сам.',
  'The LED counts could not be restored: {error}. Start OpenRGB and import again.':
    'Не вдалося відновити кількість світлодіодів: {error}. Запустіть OpenRGB і повторіть імпорт.',
  '{name} did not accept the {effect} mode':
    '{name}: режим «{effect}» не прийнято',
  '{name} has no {effect} effect': '{name}: немає ефекту «{effect}»',
  '{name} has no mode with a fixed color':
    '{name}: немає режиму зі сталим кольором',
  '{name} has no zone {zone}': '{name}: немає зони {zone}',
  '{name} has no LEDs configured. Set the zone sizes in OpenRGB.':
    '{name}: світлодіоди не налаштовано. Укажіть розміри зон в OpenRGB.',
  '{name} can only have one color for all zones':
    '{name}: для всіх зон можливий лише один колір',
  'There is no new version': 'Нової версії немає',
  'The signature verification failed': 'Підпис оновлення не пройшов перевірку',
  'Could not fetch a valid release JSON from the remote':
    'Не вдалося отримати відомості про нову версію',
  'error sending request for url ({url})': 'немає зв’язку з {url}',
  'Too many requests to {site}. Wait a minute.':
    'Забагато запитів: {site}. Зачекайте хвилину.',
  '{site} answered with error {code}': 'Сайт відповів помилкою {code}: {site}',
  '{site} sent an answer this app does not understand':
    'Незрозуміла відповідь від {site}',
  '{site} sent a page this app does not understand':
    'Незрозуміла сторінка від {site}',
  '{site} sent an unexpected address': 'Неочікувана адреса від {site}',
  '{site} could not be reached: {error}':
    'Не вдалося зв’язатися з {site}: {error}',
  'Steam could not be opened': 'Не вдалося відкрити Steam',
  'The Rust backend is not running. Start the desktop app with "npm run tauri dev".':
    'Серверна частина на Rust не працює. Запустіть застосунок командою "npm run tauri dev".',
};
