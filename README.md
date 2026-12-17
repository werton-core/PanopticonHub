# Panopticon Hub

[English](#english) · [Русский](#русский) · [Download for Windows / Скачать для Windows](https://github.com/werton-core/PanopticonHub/releases/latest) · [Changelog](https://github.com/werton-core/PanopticonHub/releases)

## English

Panopticon Hub is Werton’s unofficial Windows launcher for the Steam edition of Garry’s Mod. It provides a server browser for Panopticon Trial and Shinri Trial, Steam Workshop setup, and a customizable launcher, game menu, and connection screen.

Werton develops and releases Panopticon Hub independently of the Shinri Trial team.

### Install and play

1. Install Garry’s Mod through Steam on 64-bit Windows. The standard branch (`public`) and the **x86-64** beta are supported as sources. Let Steam finish any active downloads. Hub requires the Microsoft Edge WebView2 Runtime.
2. Download **PanopticonHubSetup.exe** from the [latest GitHub release](https://github.com/werton-core/PanopticonHub/releases/latest) and run the installer.
3. Keep Steam open and signed in. Start **Panopticon Hub**, select **Standard x64** or **x86-64 · 10260**, then choose your theme and optional Panopticon Trial Workshop content. Use **Play** to start the game.
4. Open the server browser in the game menu to choose a community, region, and server.

Change the version from the menu next to **Play**. Hub asks you to confirm your choice after an update to Hub or the installed Steam build. **Standard x64** follows the public branch by default. Turn off game updates in Hub to keep the current build. **x86-64** stays on build **10260** from December 10, 2026. These preferences only control what Hub launches. Steam keeps its own branch and update settings.

Hub uses the public Steam installation directly when possible. For a separate build, choose a folder on the same drive to share matching large files. You can also supply an existing game folder, depot folder or ZIP. Hub checks the files against the selected build and requests missing files through the running Steam client. If a depot is unavailable, supply the missing files locally and retry. Hub never asks for Steam credentials.

Separate builds always start directly. The Steam installation also supports **Through Steam** mode. Choose the 64-bit option if prompted. Hub restores the original menu files when the game closes.

The Hub window can be resized by its edges and corners; the normal size and position are restored on the next start. **F11** switches the Hub window itself to fullscreen, and **Esc** returns it to the normal size when no dialog needs that key. The animated background is controlled under **Settings → Interface**.

**Launch settings** also hold the game display mode. **As in game** keeps the mode saved in the Garry’s Mod profile, including a deliberately windowed one. **Fullscreen** asks the game to start fullscreen in both launch modes.

**Settings → Graffiti** hides entertainment or roleplay graffiti for you only; your own graffiti stays visible. The same switches are available in the game menu under **Interface → General** and apply without reconnecting.

### Updates

Hub checks GitHub Releases and asks before installing by default. In **Settings → Updates**, choose **Ask**, **Install automatically**, or **Check manually**. **Check for updates** works in every mode. Hub verifies the downloaded installer against the SHA-256 digest published by GitHub before running it. Installation waits until Garry’s Mod closes. An all-users installation may require Windows administrator approval.

Version 0.2.36 is the first to include the updater. If you use an earlier version, run the installer once to enable future update checks. For a manual update, close Garry’s Mod and Hub, then run the latest installer over your existing installation. Your settings and appearance profile carry over. [Browse releases](https://github.com/werton-core/PanopticonHub/releases).

### Customize

Select the brush beside Settings to open **Appearance**. Change the accent, window names and icons, logos, backgrounds, layout, decorations, and music. Use **Apply** to save. Game appearance takes effect the next time you launch through Hub. You can exchange appearance presets with their media as `.pthubtheme` files.

### Network

Hub polls Panopticon servers for player counts and checks GitHub Releases according to your preferences. The in-game Shinri Trial browser gets addresses and group order from the regional public API. If it is unavailable, Hub can use a mirror, fetch the same API in an isolated WebView2 session or reuse cached addresses. The game queries the selected group directly for ping, map and player count. Steam handles game and Workshop downloads. Website and social links open when selected.

### Build

Use PowerShell on x64 Windows with Rust’s `x86_64-pc-windows-msvc` toolchain, the MSVC build tools, and the Windows SDK. The repository includes the editable Rust, Lua and customization code, plus the inherited interface bundles used at build time in `ui/dist` and `game-ui/dist`.

```powershell
.\tools\build-host.ps1
.\tools\build-release.ps1
```

The first command builds `target/release/PanopticonHub.exe`. The second builds the host, game module, uninstaller, and installer, then writes `dist/PanopticonHubSetup.exe` and prints its SHA-256.

For a new release, bump the setup version in `installer/Cargo.toml`, update `Cargo.lock`, and push a matching version tag such as `v0.2.36`, then run `.\tools\publish-release.ps1 -NotesFile <release-notes.md>` with an authenticated GitHub CLI. The script verifies the installer uploaded to the draft before publishing it. To release only a setup change, keep the host version and pass its existing matching EXE to `installer/build-setup.ps1` with `-HostExe`. Setup leaves installed binaries in place when their SHA-256 matches the payload.

### Credits

- Parts of the launcher and game menu build on interface code and media from the Shinri Trial team’s official launcher. These materials are included with permission. [Official Shinri Hub documentation](https://blog.shinri-trial.ru/docs/tutorial-start/shinri-hub/).
- The academy backdrops come from screenshots published by the Shinri Trial team. [Shinri Trial 1.6 update notes](https://blog.shinri-trial.ru/updates/update-1-6/).
- The official Shinri Trial site identifies ООО «ШИНРИ ДЕВЕЛОПМЕНТ» as its operator. [Shinri Trial website](https://shinri-trial.ru/).

The original creators and rights holders retain ownership of their code, media, and marks. The official Shinri Trial launcher is Shinri Hub.

[Third-party credits and license notices](THIRD_PARTY.md)

## Русский

Panopticon Hub — неофициальный лаунчер Werton для Steam-версии Garry’s Mod на Windows. В нём можно открыть каталог серверов Panopticon Trial и Shinri Trial, настроить Steam Workshop и оформить лаунчер, главное меню игры и экран подключения.

Werton разрабатывает и выпускает Panopticon Hub независимо от команды Shinri Trial.

### Установка и запуск

1. Установите Garry’s Mod через Steam на 64-битной Windows. Подойдёт стандартная ветка (`public`) или бета **x86-64**. Дождитесь окончания загрузки игры. Для окна лаунчера требуется Microsoft Edge WebView2 Runtime.
2. Скачайте **PanopticonHubSetup.exe** из [последнего релиза на GitHub](https://github.com/werton-core/PanopticonHub/releases/latest) и запустите установщик.
3. Войдите в Steam и откройте **Panopticon Hub**. Выберите **Стандартная x64** или **x86-64 · 10260**, затем настройте оформление и решите, скачивать ли коллекцию Panopticon Trial из Steam Workshop. Кнопка **Играть** запускает Garry’s Mod.
4. В игровом меню откройте каталог, выберите проект, регион и сервер. Часто используемые серверы можно добавить в избранное.

Сменить версию можно в меню рядом с кнопкой **Играть**. После обновления Hub или смены номера сборки в Steam лаунчер снова предложит подтвердить выбор. **Стандартная x64** по умолчанию обновляется. Чтобы остаться на выбранной сборке x64, отключите **Обновлять игру в Hub**. Для **x86-64** закреплена сборка **10260** от 10 декабря 2026 года. Переключатель действует только на игру, которую запускает Hub. Ветка и параметры обновления библиотеки Steam сохраняются.

Если в Steam уже установлена стандартная x64 и обновления включены, Hub использует её напрямую. Для отдельной версии выберите папку на том же диске. Тогда совпадающие крупные файлы займут место один раз. Можно указать готовую папку игры, файлы депо или ZIP. Hub проверит файлы по списку выбранной сборки и запросит недостающие через открытый Steam. Если Steam не выдаёт депо, укажите папку или ZIP с недостающими файлами и повторите подготовку. Вводить пароль Steam в Hub не нужно.

Отдельные сборки Hub запускает напрямую. Для игры из библиотеки доступен также режим **Через Steam**. Если Steam предложит выбор, укажите 64-битный вариант. После выхода Hub восстанавливает исходные файлы меню. Выбор языка доступен в главном меню и по Esc. В настройках Workshop можно управлять подготовкой коллекции Panopticon Trial и ограничить подключаемые при запуске подписки коллекциями двух проектов.

Окно Hub меняет размер за края и углы. Нормальный размер и положение восстанавливаются при следующем запуске с учётом монитора и масштаба DPI. **F11** переводит само окно Hub в полноэкранный режим, **Esc** возвращает нормальный размер, если клавиша не нужна открытому диалогу. Анимацию фона можно отключить в разделе **Настройки → Интерфейс**.

В **Меню запуска → Настройки запуска** вместе со способом запуска выбирается режим экрана игры. **Как в игре** сохраняет режим из профиля Garry’s Mod, включая намеренно выбранный оконный. **Полный экран** добавляет `-fullscreen` при обоих способах запуска.

**Настройки → Граффити** скрывают развлекательные или ролевые граффити только у вас; свои граффити видны всегда. Те же переключатели есть в игровом меню в разделе **Интерфейс → Общее** и применяются без переподключения. Значения хранятся в общем `data/drp.settings.txt` рабочего профиля игры.

В игровом меню раздел **Экран и изображение → Экран** содержит разрешение, режим отображения и вертикальную синхронизацию в одной группе.

**Настройки → Подключение → Идентификатор Shinri Hub** включает отдельный режим совместимости для серверов Shinri Trial. По умолчанию он включён; его можно выключить вручную. Та же настройка доступна в игровом меню: **Интерфейс → Общее**, до подключения. Panopticon продолжает использовать обычный протокол 24 при любом положении переключателя.

Режим проверяет сервер по публичному реестру Shinri, запрашивает A2S_INFO, подготавливает объявленный Lua-пак и передаёт протокол `-1` штатным транспортом GMod. При ошибке A2S выполняются ещё две попытки с паузами 0,5 и 1 секунду; отмена действует и во время ожидания. Запускается исходный Steam gmod.exe; файлы engine.dll на диске и Steam-аутентификация сохраняются. Совместимость зависит от версии движка; при неизвестных сигнатурах Hub показывает ошибку. Проверен вход с загрузкой карты и клиентского Lua до экрана регистрации Shinri. Завершение регистрации и дальнейшие серверные проверки не проверялись.

### Обновления

По умолчанию Hub проверяет GitHub Releases при запуске и предлагает установить новую версию. Откройте **Настройки → Обновления**, чтобы выбрать режим.

- **Спрашивать**. При наличии новой версии Hub предлагает установить её или отложить.
- **Устанавливать автоматически**. Hub скачивает и запускает установку новой версии.
- **Проверять вручную**. Проверка запускается по кнопке **Проверить обновления**. Эта кнопка доступна в любом режиме.

Перед запуском установщика Hub сверяет SHA-256 файла с хешем, опубликованным GitHub. Установка откладывается до выхода из Garry’s Mod. Windows может запросить повышение прав, если Hub установлен для всех пользователей.

Обновления из приложения доступны начиная с 0.2.36. Если у вас версия ниже, один раз запустите новый установщик. Чтобы обновиться вручную, закройте игру и Hub, скачайте новый `PanopticonHubSetup.exe` и установите поверх текущей версии в тот же каталог. Настройки и профиль оформления сохраняются. [Все релизы](https://github.com/werton-core/PanopticonHub/releases).

### Оформление

Нажмите кисть рядом с шестерёнкой. Во вкладке **Стиль** можно выбрать тему, изменить акцент, логотипы, имена и значки окон. **Медиа** содержит отдельные фоны лаунчера, главного меню, каталога и загрузки. Тон, насыщенность и яркость настраиваются для каждого фона. **Раскладка** и **Декор** меняют размещение элементов и оформление лаунчера.

Для изображений подходят PNG, JPEG, WebP и GIF. Для фонов подходит WebM. В лаунчере также поддерживается MP4, а видео можно добавить в качестве декора. Видео воспроизводится без звука. Значки окон задаются через ICO. Во вкладке **Звук** можно назначить MP3, OGG или WAV отдельно для лаунчера, меню игры и загрузки.

**Импорт** и **Сброс** меняют черновик. Нажмите **Применить**, чтобы сохранить изменения. Оформление игры вступит в силу при следующем запуске из Hub. Экспорт `.pthubtheme` включает выбранные медиафайлы. Активный профиль находится в `%LOCALAPPDATA%\PanopticonHub\design`.

### Сетевое подключение

Hub опрашивает серверы Panopticon для счётчиков онлайна и проверяет GitHub Releases в выбранном режиме обновлений. Адреса и порядок серверов Shinri Trial в игровом меню поступают из публичного API региона. Если он недоступен, Hub может обратиться к зеркалу, открыть тот же API в отдельном сеансе WebView2 или использовать сохранённые адреса. Пинг, карту и число игроков клиент запрашивает напрямую у серверов выбранной категории. Steam скачивает игру и подписки Workshop. Сайты и социальные ссылки открываются по нажатию.

### Сборка

Для сборки нужны 64-битная Windows, PowerShell, Rust с целевой платформой `x86_64-pc-windows-msvc`, инструменты сборки MSVC и Windows SDK. В репозитории есть редактируемый код Rust, Lua и скрипты оформления. Сборка также использует унаследованные пакеты интерфейсов из `ui/dist` и `game-ui/dist`.

Из корня проекта выполните нужную команду.

```powershell
.\tools\build-host.ps1
.\tools\build-release.ps1
```

Первая команда собирает лаунчер в `target/release/PanopticonHub.exe`. Вторая собирает лаунчер, модуль игры, деинсталлятор и установщик. Результат сохраняется в `dist/PanopticonHubSetup.exe`. Сценарий выводит его SHA-256.

Для выпуска обновления поднимите версию в `installer/Cargo.toml`, обновите `Cargo.lock` и отправьте в репозиторий тег, например `v0.2.36`, и выполните `.\tools\publish-release.ps1 -NotesFile <release-notes.md>` с авторизованным GitHub CLI. Скрипт проверит загруженный установщик в черновике релиза и опубликует его. Если изменился только установщик, сохраните версию лаунчера и передайте готовый EXE соответствующей версии через `-HostExe` в `installer/build-setup.ps1`. Установщик сохраняет установленные файлы, если их SHA-256 совпадает с файлами из пакета.

### Авторы и материалы

- В лаунчере и игровом меню использованы части кода интерфейса и медиа из официального лаунчера команды Shinri Trial. Эти материалы включены с разрешения. [Документация Shinri Hub](https://blog.shinri-trial.ru/docs/tutorial-start/shinri-hub/).
- Для фонов академии использованы скриншоты, опубликованные командой Shinri Trial. [Описание обновления Shinri Trial 1.6](https://blog.shinri-trial.ru/updates/update-1-6/).
- На официальном сайте Shinri Trial указано ООО «ШИНРИ ДЕВЕЛОПМЕНТ». [Сайт Shinri Trial](https://shinri-trial.ru/).

Права на исходный код, медиа и товарные знаки принадлежат их авторам и правообладателям. Официальный лаунчер Shinri Trial — Shinri Hub.

[Сторонние материалы и лицензии](THIRD_PARTY.md)
