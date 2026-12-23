// UI language follows the Windows user's display language, not the keyboard layout.
use std::cell::Cell;
thread_local! {static RU:Cell<bool>=const {Cell::new(true)};}
pub fn is_ru(langid: u16) -> bool {
    matches!(langid & 0x3ff, 0x19 | 0x23)
}
pub fn apply(choice: i32) {
    #[cfg(windows)]
    let auto = is_ru(unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() });
    #[cfg(not(windows))]
    let auto = true;
    RU.set(match choice {
        1 => true,
        2 => false,
        _ => auto,
    });
}
pub fn ru() -> bool {
    RU.get()
}
pub fn selected(n: u32) -> String {
    if ru() {
        format!("Выбрано {n} из 16")
    } else {
        format!("{n} of 16 selected")
    }
}
pub fn tr(s: &str) -> &str {
    if ru() {
        return s;
    }
    match s {
        "Подарки" => "Gifts",
        "Серебряная лента" => "Silver ribbon",
        "Лесная ель" => "Forest spruce",
        "Плюшевая" => "Plush",
        "Розовый иней" => "Pink frost",
        "Пуансеттия" => "Poinsettia",
        "Деревянная" => "Wooden",
        "Леденцы" => "Candy canes",
        "Снежная шапка" => "Snowcap",
        "Лунная ночь" => "Moonlight",
        "Оригами" => "Origami",
        "Пряники" => "Gingerbread",
        "Бордо" => "Burgundy",
        "Лёд и сапфир" => "Ice & sapphire",
        "Шампань" => "Champagne",
        "Северное сияние" => "Northern lights",
        "Ёлки" => "Trees",
        "Гирлянды" => "Garlands",
        "Подсветка" => "Lighting",
        "Снег" => "Snow",
        "Эффекты" => "Effects",
        "Система" => "System",
        "Ёлка" => "Tree",
        "Гирлянда" => "Garland",
        "Модель ёлки" => "Choose a tree",
        "Настройки света" => "Lighting",
        "Снег и ветер" => "Snow and wind",
        "Дополнительные эффекты" => "Extra effects",
        "Формы снежинок" => "Snowflake shapes",
        "Расположение" => "Placement",
        "Провод и подвесы" => "Wire and drops",
        "Выйти из программы" => "Quit app",
        "Палитра" => "Palette",
        "Анимация" => "Animation",
        "Нет" => "Off",
        "Свет" => "Steady",
        "Волна" => "Wave",
        "Дыхание" => "Pulse",
        "Мерцание" => "Twinkle",
        "Чередование" => "Alternating",
        "Перелив" => "Color fade",
        "Случайная при запуске" => "Random at startup",
        "Высота, пкс" => "Height, px",
        "Лампочки" => "Bulbs",
        "Хвойные ветки" => "Pine boughs",
        "Световая бахрома" => "Icicle lights",
        "Шарики" => "Baubles",
        "Круглые огоньки" => "Round lights",
        "Звёздочки" => "Stars",
        "Положение" => "Position",
        "Сверху" => "Top",
        "Верх и низ" => "Top & bottom",
        "Все 4 стороны" => "All four sides",
        "По бокам" => "Both sides",
        "Размер" => "Size",
        "Мини" => "Mini",
        "Обычный" => "Medium",
        "Крупный" => "Large",
        "Плотность, %" => "Density, %",
        "Огоньки на ёлке" => "Tree lights",
        "Звезда" => "Star",
        "Яркость" => "Brightness",
        "Скорость" => "Speed",
        "Медленно" => "Slow",
        "Умеренно" => "Medium",
        "Быстро" => "Fast",
        "Для перелива выберите палитру с несколькими цветами." => {
            "For a color fade, choose a palette with more than one color."
        }
        "Снежинки" => "Snowflakes",
        "Мелкий" => "Small",
        "Падение" => "Fall speed",
        "Обычно" => "Normal",
        "Метель" => "Blizzard",
        "Порывы ветра" => "Wind gusts",
        "Штиль" => "Calm",
        "Слабые" => "Light",
        "Умеренные" => "Moderate",
        "Сильные" => "Strong",
        "Количество" => "Count",
        "Непрозрачность" => "Opacity",
        "Отступ сверху, пкс" => "Top margin, px",
        "Иней по углам" => "Corner frost",
        "Лёгкий" => "Light",
        "Густой" => "Heavy",
        "Сугробы у нижней границы" => "Snowdrifts at the bottom",
        "‹   Гирлянды" => "‹   Garlands",
        "Включите нужные стороны. Каждую можно настроить отдельно." => {
            "Enable any combination of edges and adjust each one separately."
        }
        "Снизу" => "Bottom",
        "Слева" => "Left",
        "Справа" => "Right",
        "Настроить" => "Adjust",
        "Верх" => "Top",
        "Низ" => "Bottom",
        "Лево" => "Left",
        "Право" => "Right",
        "Отступ от края, %" => "Inset, %",
        "Длина полосы, %" => "Strand length, %",
        "Сдвиг вдоль края, %" => "Position, %",
        "Эта сторона выключена. Включите её переключателем выше." => {
            "This edge is off. Use the switch above to enable it."
        }
        "Уменьшите длину полосы, чтобы сдвинуть её вдоль края." => {
            "Shorten the strand to move it along the edge."
        }
        "Сдвиг от левого края к правому. 50% — по центру." => {
            "Move from left to right. Set to 50% to center the strand."
        }
        "Сдвиг от верхнего края к нижнему. 50% — по центру." => {
            "Move from top to bottom. Set to 50% to center the strand."
        }
        "Весь экран" => "All edges",
        "Сбросить отступы и длину" => "Reset placement",
        "Провод и подвесы   ›" => "Wire and drops   ›",
        "Вид провода" => "Wire style",
        "Гладкий" => "Smooth",
        "Пунктир" => "Dashed",
        "Витой" => "Twisted",
        "Цвет провода" => "Wire color",
        "Толщина, пкс" => "Thickness, px",
        "Непрозрачность, %" => "Opacity, %",
        "Провисание, пкс" => "Sag, px",
        "Шаг дуг, пкс" => "Loop spacing, px",
        "Длина бахромы, пкс" => "Icicle length, px",
        "Длина подвеса, пкс" => "Drop length, px",
        "Подвесы" => "Drops",
        "Обычные" => "Standard",
        "Через один" => "Alternating",
        "Разные" => "Varied",
        "Провисание изгибает провод. Подвесы задают расстояние от него до огней." => {
            "Sag curves the wire. Drop length sets the distance from the wire to each light."
        }
        "Сбросить провод и подвесы" => "Reset wire and drops",
        "Расположение   ›" => "Placement   ›",
        "‹   Снег и ветер" => "‹   Snow and wind",
        "Одна форма" => "One shape",
        "Свой набор" => "Custom mix",
        "Начать набор с этой формы" => "Start a mix with this shape",
        "Все формы" => "All shapes",
        "Кристаллы" => "Crystals",
        "Мягкий снег" => "Soft snow",
        "За курсором" => "Cursor trail",
        "Золото" => "Gold",
        "Цветные" => "Rainbow",
        "Отсчёт" => "Countdown",
        "Новый год" => "New Year",
        "7 января" => "January 7",
        "25 декабря" => "December 25",
        "Где показать" => "Position",
        "Слева внизу" => "Bottom left",
        "Справа внизу" => "Bottom right",
        "Слева вверху" => "Top left",
        "Справа вверху" => "Top right",
        "Рабочий стол" => "Desktop",
        "Ёлка под окнами" => "Tree behind windows",
        "Вернуть ёлку в правый угол" => "Move tree to bottom right",
        "Обои Windows" => "Wallpaper",
        "Установить «Сахалин»" => "Use Sakhalin",
        "Выбрать файл…" => "Choose a file…",
        "Вернуть прежние" => "Restore previous",
        "Обои изменятся только после выбора одной из этих команд." => {
            "Your wallpaper only changes when you choose one of these actions."
        }
        "Монитор" => "Display",
        "FPS снега" => "Snow FPS",
        "FPS подсветки" => "Lighting FPS",
        "Пауза в полноэкранных приложениях" => {
            "Pause in full-screen apps"
        }
        "Пауза во время заставки" => "Pause during screen saver",
        "Режим совместимости для снега" => "Snow compatibility mode",
        "Запускать с Windows" => "Start with Windows",
        "Экономный режим для табло" => "Low-power display mode",
        "Поднять поверх окон" => "Bring decorations to front",
        "Ctrl+Alt+F10 открывает настройки. Esc закрывает окно." => {
            "Ctrl+Alt+F10 opens settings. Esc goes back or closes the window."
        }
        "Закрепить ёлку" => "Lock tree",
        "Продолжить" => "Resume",
        "Пауза" => "Pause",
        "Изменения сохраняются автоматически" => {
            "Changes are saved automatically"
        }
        "Готово" => "Done",
        "Классика" => "Classic",
        "Папоротник" => "Fern",
        "Кружево" => "Lace",
        "Льдинка" => "Ice crystal",
        "Иголки" => "Needles",
        "Север" => "North",
        "Розетка" => "Rosette",
        "Соты" => "Honeycomb",
        "Корона" => "Crown",
        "Искра" => "Spark",
        "Компас" => "Compass",
        "Хлопья" => "Flurries",
        "Пушистые" => "Powder",
        "Крупа" => "Ice pellets",
        "Сияние" => "Glow",
        "Не удалось сохранить настройки в LocalAppData." => {
            "Could not save settings in LocalAppData."
        }
        "Слишком длинный путь к EXE для автозапуска." => {
            "The path to the application is too long for startup."
        }
        "Не удалось записать обои." => "Could not save the wallpaper.",
        "Нет сохранённых обоев." => "No previous wallpaper saved.",
        "Не удалось запомнить текущий фон. Обои не изменены." => {
            "Could not save the current wallpaper. No changes were made."
        }
        "Windows не удалось изменить обои." => {
            "Windows could not change the wallpaper."
        }
        "Windows не удалось выделить ресурсы для оформления." => {
            "Windows could not allocate resources for the decorations."
        }
        "Режим" => "Mode",
        "Без подсветки" => "Off",
        "Постоянный свет" => "Steady",
        "Перелив цветов" => "Color fade",
        "Разноцветная" => "Multicolor",
        "Ледяная" => "Ice",
        "Красный и золото" => "Red and gold",
        "Рубиновая" => "Ruby",
        "Бирюзовая" => "Turquoise",
        "Белая" => "White",
        "Открыть настройки…" => "Open settings…",
        "Возобновить" => "Resume",
        "Оформление ёлки" => "Tree settings",
        "Выбрать ёлку" => "Choose a tree",
        "Увеличить    +" => "Zoom in    +",
        "Уменьшить    −" => "Zoom out    −",
        "Вернуть в правый нижний угол" => "Move to bottom right",
        "Закрепить и пропускать клики" => "Lock and allow clicks through",
        "Под обычными окнами" => "Behind other windows",
        "Огоньки на ветках" => "Tree lights",
        "Свечение звезды" => "Star glow",
        "Настроить гирлянду" => "Garland settings",
        "Оформление" => "Style",
        "Стеклянные лампочки" => "Glass bulbs",
        "Только сверху" => "Top only",
        "Все четыре стороны" => "All four edges",
        "Провод" => "Wire",
        "Без провода" => "Hidden",
        "Снег и иней" => "Snow and frost",
        "Вернуться к смеси" => "Return to mix",
        "Смесь форм" => "Shape mix",
        "Количество снежинок" => "Snowflake count",
        "Скорость падения" => "Fall speed",
        "Отступ снега сверху, пкс" => "Snow top margin, px",
        "Копить сугробы внизу" => "Accumulate snow at the bottom",
        "Иней в углах" => "Corner frost",
        "Дополнительно" => "More",
        "След за курсором" => "Cursor trail",
        "Золотые искры" => "Gold sparks",
        "Цветные искры" => "Rainbow sparks",
        "Обратный отсчёт" => "Countdown",
        "Выключен" => "Off",
        "Рождество · 7 января" => "Christmas · January 7",
        "Рождество · 25 декабря" => "Christmas · December 25",
        "Положение счётчика" => "Countdown position",
        "Выбрать свой файл…" => "Choose a file…",
        "Вернуть прежний фон" => "Restore previous wallpaper",
        "Производительность и экран" => "Performance and display",
        "Кадров в секунду · снег" => "Snow FPS",
        "Кадров в секунду · подсветка" => "Lighting FPS",
        "Пауза при полноэкранном показе" => "Pause in full-screen apps",
        "Пауза при заставке" => "Pause during screen saver",
        "Режим совместимости" => "Compatibility mode",
        "Поднять оформление поверх окон" => "Bring decorations to front",
        "Как управлять" => "Controls",
        "Выход" => "Exit",
        "До Нового года" => "Until New Year",
        "До Рождества" => "Until Christmas",
        "Не удалось создать окно управления." => {
            "Could not create the control window."
        }
        "Снег · DirectComposition" => "Snow · DirectComposition",
        "Снег · совместимость, до 48 шт. / 15 FPS" => {
            "Snow · compatibility, up to 48 flakes at 15 FPS"
        }
        "Снег приостановлен" => "Snow paused",
        "Wanned Christmas   ·   Настройки" => "Wanned Christmas   ·   Settings",
        "Не удалось открыть настройки. Доступно меню по правой кнопке на значке W." => {
            "Could not open settings. Right-click the W tray icon for options."
        }
        "С Новым годом!" => "Happy New Year!",
        "С Рождеством!" => "Merry Christmas!",
        "Стиль счётчика" => "Timer style",
        "Полярный" => "Aurora",
        "Янтарь" => "Amber",
        "Лиловый" => "Lilac",
        "Компактный" => "Compact",
        "Язык" => "Language",
        "Авто" => "Auto",
        "Форма огней" => "Light shape",
        "Блики" => "Flares",
        "Шары" => "Orbs",
        "Искры" => "Sparkles",
        "Звёзды" => "Stars",
        "Капли" => "Drops",
        "Рисунок" => "Layout",
        "Исходный" => "Original",
        "Дуги" => "Swags",
        "Спираль" => "Spiral",
        "Зигзаг" => "Zigzag",
        "Россыпь" => "Scatter",
        "Контур" => "Outline",
        "Диаметр, пкс" => "Diameter, px",
        "Свой" => "Custom",
        "Расстановка" => "Placement",
        "Плотность" => "Density",
        "Шаг" => "Spacing",
        "Панель задач" => "Taskbar",
        "Край экрана" => "Screen edge",
        "Всегда над панелью" => "Always above",
        "Ламп на сторону" => "Lights per edge",
        "Шаг ламп, пкс" => "Spacing, px",
        "Пресеты" => "Presets",
        "Точный" => "Fixed",
        "Случайный" => "Random",
        "Своя" => "Custom",
        "Ветер" => "Wind",
        "Выкл." => "Off",
        "Постоянный" => "Steady",
        "По таймеру" => "Timed",
        "Направление" => "Direction",
        "Вправо" => "Right",
        "Влево" => "Left",
        "Сила, пкс/с" => "Strength, px/s",
        "Интервал, с" => "Interval, s",
        "Размер и падение" => "Size and fall speed",
        "Настройки ветра" => "Wind settings",
        "Лампы и панель" => "Lights and taskbar",
        "Гирлянда на ёлке" => "Tree garland",
        "Лампы и панель задач   ›" => "Lights and taskbar   ›",
        "Гирлянда на ёлке   ·   Форма, размер и расположение   ›" => {
            "Tree garland   ·   Shape, size and layout   ›"
        }
        "пкс" => "px",
        "Минимум, пкс" => "Minimum, px",
        "Максимум, пкс" => "Maximum, px",
        "Размер зависит от рисунка снежинки." => {
            "Size varies with the snowflake design."
        }
        "У всех снежинок один размер, независимо от формы." => {
            "All shapes use the same size."
        }
        "Каждая снежинка сохраняет свой размер до конца падения." => {
            "Each snowflake keeps its size as it falls."
        }
        "Скорость, пкс/с" => "Speed, px/s",
        "Разброс скорости, %" => "Speed variation, %",
        "При нулевом разбросе все снежинки падают с одной скоростью." => {
            "Set variation to zero to make all flakes fall at the same speed."
        }
        "Настройки ветра   ›" => "Wind settings   ›",
        "Вначале" => "Starts moving",
        "Интервал от, с" => "Min. interval, s",
        "Интервал до, с" => "Max. interval, s",
        "Разброс силы, %" => "Strength variation, %",
        "Время поворота, с" => "Turn time, s",
        "Покачивание, пкс/с" => "Sway, px/s",
        "Без ветра снежинки падают строго вниз." => {
            "Without wind, flakes fall straight down."
        }
        "Ветер дует в одну сторону с постоянной скоростью." => {
            "Wind blows in one direction at a steady speed."
        }
        "Направление меняется через равные интервалы. Нулевой поворот — мгновенно." => {
            "Wind reverses at regular intervals. Set turn time to zero for an instant switch."
        }
        "Ветер меняет направление через случайный интервал в заданных пределах." => {
            "Wind reverses at random intervals within your limits."
        }
        "Быстрый выбор" => "Quick presets",
        "Число огней задаётся для каждой стороны. На коротком проводе они могут перекрываться." => {
            "Count applies to each edge. Lights may overlap on short strands."
        }
        "Шаг вдоль провода между лампами или нитями бахромы." => {
            "Distance along the wire between lights or icicle strands."
        }
        "Число огней зависит от длины провода, стиля и размера ламп." => {
            "Light count varies with the strand length, style and bulb size."
        }
        "Круглые огоньки   ·   6 пкс через каждые 16 пкс" => {
            "Round lights   ·   6 px bulbs spaced 16 px apart"
        }
        "Резерв, пкс" => "Reserve, px",
        "Если панель скрыта, гирлянда возвращается к краю экрана." => {
            "When the taskbar hides, the garland returns to the edge."
        }
        "Гирлянда остаётся у края экрана даже поверх панели задач." => {
            "Keep the garland at the screen edge, even over the taskbar."
        }
        "Резерв сохраняется при скрытой панели. 0 — определить её размер автоматически." => {
            "Keep the gap when hidden. Set to 0 to detect the taskbar size."
        }
        "‹   Подсветка" => "‹   Lighting",
        "Выберите рисунок, чтобы менять число огней и их положение." => {
            "Choose a layout to adjust the light count and position."
        }
        "Количество ламп" => "Light count",
        "Ряды / витки" => "Rows / turns",
        "Ширина, %" => "Width, %",
        "Сдвиг по высоте, %" => "Vertical shift, %",
        "Радужный перелив" => "Rainbow wave",
        "Яркость и анимация   ›" => "Brightness and animation   ›",
        "Диаметр 0 — по высоте ёлки. Свет звезды настраивается отдельно." => {
            "Set diameter to 0 to match tree height. The star has separate controls."
        }
        "Панель задач   ›" => "Taskbar   ›",
        "Лёд" => "Ice",
        "Рубин" => "Ruby",
        "Хвоя" => "Pine",
        "Перекидной" => "Flip",
        "Панель в примере" => "Show in preview",
        _ => s,
    }
}

pub fn unit(index: usize, n: i32) -> &'static str {
    if !ru() {
        return [["DAY", "DAYS"], ["HOUR", "HOURS"], ["MINUTE", "MINUTES"]][index]
            [usize::from(n != 1)];
    }
    let form = match (n % 100, n % 10) {
        (11..=14, _) => 2,
        (_, 1) => 0,
        (_, 2..=4) => 1,
        _ => 2,
    };
    [
        ["ДЕНЬ", "ДНЯ", "ДНЕЙ"],
        ["ЧАС", "ЧАСА", "ЧАСОВ"],
        ["МИНУТА", "МИНУТЫ", "МИНУТ"],
    ][index][form]
}
