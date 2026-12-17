(function () {
    'use strict';

    const native = window.electron;
    if (!native) return;

    const copy = {
        ru: {
            menu: 'Меню запуска',
            settings: 'Настройки запуска',
            mode: 'Способ запуска',
            steam: 'Через Steam',
            steamHelp: 'Если Steam предложит выбрать вариант запуска, выберите 64-битный Garry’s Mod.',
            direct: 'Напрямую',
            directHelp: 'Hub откроет 64-битную игру из её папки. Войдите в Steam под аккаунтом с доступом к игре.',
            display: 'Режим экрана игры',
            profile: 'Как в игре',
            profileHelp: 'Garry’s Mod открывается в том режиме, который сохранён в его настройках.',
            fullscreen: 'Полный экран',
            fullscreenHelp: 'Hub просит игру запуститься в полноэкранном режиме.',
            shortcut: 'Добавить ярлык на рабочий стол',
            shortcutAdded: 'Ярлык доступен на рабочем столе.',
            shortcutConflict: 'Ярлык на рабочем столе уже указывает на другую установку Hub.',
            shortcutError: 'Не удалось создать ярлык. Повторите попытку.',
            updates: 'Проверить обновления',
            close: 'Закрыть',
            closeGame: 'Закрыть игру',
            cancel: 'Отмена',
            save: 'Сохранить',
            retry: 'Повторить',
            loading: 'Загружаем настройки…',
            saving: 'Сохраняем настройки…',
            loadError: 'Не удалось загрузить настройки запуска. Повторите попытку.',
            saveError: 'Не удалось сохранить настройки запуска. Повторите попытку.',
            version: 'Версия Garry’s Mod',
            managed: 'Hub запускает эту сборку из отдельной папки. Оставьте Steam открытым. По умолчанию оверлей Steam открывается по Shift+Tab.',
            separate: 'Отдельная сборка',
            preparingVersion: 'Проверяем версию игры',
            timeoutTitle: 'Игра не запустилась',
            timeoutText: 'Garry’s Mod не открыл окно за 60 секунд. Проверьте загрузки в Steam и повторите запуск.',
            timeoutSteam: 'Garry’s Mod не открыл окно за 60 секунд. Если Steam ждёт выбора варианта запуска, выберите 64-битный. Если игра обновляется, дождитесь окончания загрузки.',
            timeoutDirect: 'Garry’s Mod не открыл окно за 60 секунд. Проверьте, что Steam открыт и загрузка игры завершена.',
            gameError: 'Ошибка Garry’s Mod',
            later: 'Позже',
            checkingSteam: 'Проверяем Steam',
            checkingContent: 'Проверяем Workshop',
            preparingFiles: 'Готовим файлы',
            startingSteam: 'Передаём запуск в Steam',
            startingGame: 'Запускаем Garry’s Mod',
            waitingGame: 'Ждём окно игры',
        },
        en: {
            menu: 'Launch menu',
            settings: 'Launch settings',
            mode: 'Launch mode',
            steam: 'Through Steam',
            steamHelp: 'If Steam asks how to launch the game, choose the 64-bit option.',
            direct: 'Direct',
            directHelp: 'Hub runs the 64-bit game from its folder. Sign in to Steam with an account that has access to the game.',
            display: 'Game display mode',
            profile: 'As in game',
            profileHelp: 'Garry’s Mod opens in the mode saved in its own settings.',
            fullscreen: 'Fullscreen',
            fullscreenHelp: 'Hub asks the game to start in fullscreen.',
            shortcut: 'Add desktop shortcut',
            shortcutAdded: 'The shortcut is available on the desktop.',
            shortcutConflict: 'The desktop shortcut already points to another Hub installation.',
            shortcutError: 'Could not create the shortcut. Try again.',
            updates: 'Check for updates',
            close: 'Close',
            closeGame: 'Close game',
            cancel: 'Cancel',
            save: 'Save',
            retry: 'Retry',
            loading: 'Loading settings…',
            saving: 'Saving settings…',
            loadError: 'Could not load the launch settings. Try again.',
            saveError: 'Could not save the launch settings. Try again.',
            version: 'Garry’s Mod version',
            managed: 'Hub starts this build from its own folder. Keep Steam open. The default Steam overlay shortcut is Shift+Tab.',
            separate: 'Separate build',
            preparingVersion: 'Checking game version',
            timeoutTitle: 'The game did not start',
            timeoutText: 'Garry’s Mod did not open a window within 60 seconds. Check your Steam downloads and try again.',
            timeoutSteam: 'Garry’s Mod did not open a window within 60 seconds. If Steam is waiting for a launch option, choose 64-bit. If the game is updating, wait for the download to finish.',
            timeoutDirect: 'Garry’s Mod did not open a window within 60 seconds. Check that Steam is open and the game has finished downloading.',
            gameError: 'Garry’s Mod error',
            later: 'Later',
            checkingSteam: 'Checking Steam',
            checkingContent: 'Checking Workshop',
            preparingFiles: 'Preparing files',
            startingSteam: 'Handing off to Steam',
            startingGame: 'Starting Garry’s Mod',
            waitingGame: 'Waiting for the game window',
        },
        fr: {
            menu: 'Menu de lancement',
            settings: 'Paramètres de lancement',
            mode: 'Mode de lancement',
            steam: 'Via Steam',
            steamHelp: 'Si Steam vous propose plusieurs modes de lancement, choisissez l’option 64 bits.',
            direct: 'Direct',
            directHelp: 'Le Hub lance le jeu 64 bits depuis son dossier. Connectez-vous à Steam avec un compte qui a accès au jeu.',
            display: 'Mode d’affichage du jeu',
            profile: 'Comme dans le jeu',
            profileHelp: 'Garry’s Mod s’ouvre dans le mode enregistré dans ses propres réglages.',
            fullscreen: 'Plein écran',
            fullscreenHelp: 'Hub demande au jeu de démarrer en plein écran.',
            shortcut: 'Ajouter un raccourci sur le bureau',
            shortcutAdded: 'Le raccourci est disponible sur le bureau.',
            shortcutConflict: 'Le raccourci sur le bureau pointe déjà vers une autre installation de Hub.',
            shortcutError: 'Impossible de créer le raccourci. Réessayez.',
            updates: 'Vérifier les mises à jour',
            close: 'Fermer',
            closeGame: 'Fermer le jeu',
            cancel: 'Annuler',
            save: 'Enregistrer',
            retry: 'Réessayer',
            loading: 'Chargement des paramètres…',
            saving: 'Enregistrement des paramètres…',
            loadError: 'Impossible de charger les paramètres de lancement. Réessayez.',
            saveError: 'Impossible d’enregistrer les paramètres de lancement. Réessayez.',
            version: 'Version de Garry’s Mod',
            managed: 'Le Hub lance cette version depuis son propre dossier. Laissez Steam ouvert. Par défaut, Maj+Tab ouvre l’overlay Steam.',
            separate: 'Version séparée',
            preparingVersion: 'Vérification de la version du jeu',
            timeoutTitle: 'Le jeu ne démarre pas',
            timeoutText: 'Garry’s Mod n’a pas ouvert de fenêtre en 60 secondes. Vérifiez vos téléchargements dans Steam et réessayez.',
            timeoutSteam: 'Garry’s Mod n’a pas ouvert de fenêtre en 60 secondes. Si Steam attend un choix, sélectionnez l’option 64 bits. Si le jeu se met à jour, attendez la fin du téléchargement.',
            timeoutDirect: 'Garry’s Mod n’a pas ouvert de fenêtre en 60 secondes. Vérifiez que Steam est ouvert et que le téléchargement du jeu est terminé.',
            gameError: 'Erreur de Garry’s Mod',
            later: 'Plus tard',
            checkingSteam: 'Vérification de Steam',
            checkingContent: 'Vérification du Workshop',
            preparingFiles: 'Préparation des fichiers',
            startingSteam: 'Transfert à Steam',
            startingGame: 'Lancement de Garry’s Mod',
            waitingGame: 'Attente de la fenêtre du jeu',
        },
    };

    const icons = {
        close: '<path d="M18 6 6 18M6 6l12 12"/>',
        shortcut: '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="M12 12v4M10 14h4"/>',
        updates: '<path d="M21 12a9 9 0 1 1-2.64-6.36M21 3v6h-6"/>',
        settings: '<path d="M4 7h10M18 7h2M4 12h2M10 12h10M4 17h10M18 17h2"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="12" r="2"/><circle cx="16" cy="17" r="2"/>',
        version: '<path d="m12 3 10 5-10 5L2 8zM2 12l10 5 10-5M2 16l10 5 10-5"/>',
        arrow: '<path d="m9 6 6 6-6 6"/>',
    };

    const namedPhases = new Set(['checkingSteam', 'preparingVersion', 'checkingContent', 'preparingFiles', 'startingSteam', 'startingGame', 'waitingGame']);

    function labels(lang = document.documentElement.lang) {
        return copy[lang.toLowerCase().split('-')[0]] || copy.en;
    }

    function element(tag, className, text) {
        const node = document.createElement(tag);
        if (className) node.className = className;
        if (text !== undefined) node.textContent = text;
        return node;
    }

    function icon(name) {
        const className = name === 'arrow' ? 'ico pt-mi-arrow' : 'ico';
        return '<svg class="' + className + '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">' + icons[name] + '</svg>';
    }

    function button(text, primary = false) {
        const node = element('button', 'st-btn ' + (primary ? 'st-btn--gold' : 'st-btn--secondary'), text);
        node.type = 'button';
        return node;
    }

    function statusText(status, text = '', error = false) {
        status.textContent = text;
        status.classList.toggle('is-error', error);
    }

    function createDialog(id, title, wide = false) {
        const previous = document.getElementById(id);
        if (previous?.open) return;
        previous?.remove();
        const dialog = element('dialog', 'modal pt-launch-dialog no-drag-window' + (wide ? ' pt-launch-dialog--wide' : ''));
        dialog.id = id;
        const header = element('header', 'modal-head');
        const heading = element('h2', 'modal-title', title);
        heading.id = id + '-title';
        heading.tabIndex = -1;
        dialog.setAttribute('aria-labelledby', heading.id);
        const close = button();
        close.className = 'modal-x';
        close.setAttribute('aria-label', labels().close);
        close.innerHTML = icon('close');
        close.addEventListener('click', () => dialog.close());
        header.append(heading, close);
        const body = element('div', 'modal-body');
        dialog.append(header, body);
        const status = element('p', 'pt-launch-status');
        status.setAttribute('role', 'status');

        let backdropDown = false;
        const onBackdrop = event => {
            if (event.target !== dialog) return false;
            const rect = dialog.getBoundingClientRect();
            return event.clientX < rect.left || event.clientX > rect.right || event.clientY < rect.top || event.clientY > rect.bottom;
        };
        dialog.addEventListener('pointerdown', event => { backdropDown = onBackdrop(event); });
        dialog.addEventListener('click', event => {
            if (backdropDown && onBackdrop(event) && !close.disabled) dialog.close();
            backdropDown = false;
        });
        dialog.addEventListener('cancel', event => {
            if (close.disabled) event.preventDefault();
        });
        dialog.addEventListener('close', () => dialog.remove(), {once: true});
        function show(focus = heading) {
            document.body.append(dialog);
            dialog.showModal();
            focus.focus({preventScroll: true});
        }
        return {dialog, body, close, status, show};
    }

    function block(title) {
        const section = element('section', 'st-block');
        const heading = element('h3', 'st-block__head', title);
        const body = element('div', 'st-block__body');
        section.append(heading, body);
        return {section, body};
    }

    function choices(text, title, name, values) {
        const group = block(title);
        const inputs = values.map(value => {
            const row = element('label', 'st-set-row pt-launch-choice');
            const caption = element('span');
            const label = element('span', 'st-set-name', text[value]);
            label.id = 'pt-launch-' + value + '-name';
            const help = element('span', 'st-set-desc', text[value + 'Help']);
            help.id = 'pt-launch-' + value + '-help';
            caption.append(label, help);
            const input = element('input');
            input.type = 'radio';
            input.name = name;
            input.value = value;
            input.setAttribute('aria-labelledby', label.id);
            input.setAttribute('aria-describedby', help.id);
            row.append(caption, input);
            group.body.append(row);
            return input;
        });
        return {section: group.section, inputs};
    }

    function showSettings() {
        const text = labels();
        const view = createDialog('pt-launch-settings', text.settings, true);
        if (!view) return;

        const modes = choices(text, text.mode, 'pt-launch-mode', ['steam', 'direct']);
        const displays = choices(text, text.display, 'pt-launch-display', ['profile', 'fullscreen']);
        const options = modes.inputs.concat(displays.inputs);

        const change = button(text.version);
        change.addEventListener('click', () => {
            view.dialog.close();
            window.panopticonSelectVersion();
        });
        view.body.append(change, modes.section, displays.section, view.status);

        const actions = element('footer', 'pt-launch-footer');
        const cancel = button(text.cancel);
        const save = button(text.save, true);
        cancel.addEventListener('click', () => view.dialog.close());
        actions.append(cancel, save);
        view.dialog.append(actions);

        let loaded = false, managed = false;
        function enableOptions() {
            options.forEach(input => { input.disabled = false; });
            change.disabled = false;
        }
        async function loadMode() {
            save.disabled = true;
            options.forEach(input => { input.disabled = true; });
            statusText(view.status, text.loading);
            try {
                const [mode, display, version] = await Promise.all([
                    native.invoke('getLaunchMode'),
                    native.invoke('getGameDisplayMode'),
                    native.invoke('getGameVersion').catch(() => undefined),
                ]);
                if (mode !== 'steam' && mode !== 'direct') throw new Error('Invalid launch mode');
                if (display !== 'profile' && display !== 'fullscreen') throw new Error('Invalid display mode');
                loaded = true;
                managed = Boolean(version?.managed);
                modes.inputs.forEach(input => { input.checked = input.value === mode; });
                if (managed) {
                    const standalone = block(text.mode);
                    const row = element('div', 'st-set-row');
                    const caption = element('span', 'pt-version-path');
                    const build = version.edition === 'pinned' ? 'x86-64 · 10260' : 'x64';
                    caption.append(element('span', 'st-set-name', text.separate + ' · ' + build),
                        element('span', 'st-set-desc', text.managed));
                    row.append(caption);
                    standalone.body.append(row);
                    modes.section.replaceWith(standalone.section);
                }
                displays.inputs.forEach(input => { input.checked = input.value === display; });
                enableOptions();
                statusText(view.status);
            } catch (_) {
                statusText(view.status, text.loadError, true);
            } finally {
                save.textContent = loaded ? text.save : text.retry;
                save.disabled = false;
            }
        }
        save.addEventListener('click', async () => {
            if (!loaded) {
                await loadMode();
                return;
            }
            const mode = modes.inputs.find(input => input.checked);
            const display = displays.inputs.find(input => input.checked);
            if (!mode || !display) return;
            view.dialog.setAttribute('aria-busy', 'true');
            change.disabled = view.close.disabled = cancel.disabled = save.disabled = true;
            options.forEach(input => { input.disabled = true; });
            statusText(view.status, text.saving);
            try {
                if (!managed) await native.invoke('setLaunchMode', mode.value);
                await native.invoke('setGameDisplayMode', display.value);
                view.dialog.close();
            } catch (_) {
                statusText(view.status, text.saveError, true);
                view.close.disabled = cancel.disabled = save.disabled = false;
                enableOptions();
                save.focus({preventScroll: true});
            } finally {
                view.dialog.removeAttribute('aria-busy');
            }
        });
        view.show();
        void loadMode();
    }

    function showMenu() {
        const text = labels();
        const view = createDialog('pt-launch-menu', text.menu);
        if (!view) return;

        const menu = element('div', 'pt-launch-menu');
        function item(key, action) {
            const node = button();
            node.innerHTML = icon(key);
            node.append(element('span', null, text[key]));
            node.insertAdjacentHTML('beforeend', icon('arrow'));
            node.addEventListener('click', action);
            menu.append(node);
            return node;
        }
        const shortcut = item('shortcut', async () => {
            shortcut.disabled = true;
            statusText(view.status);
            try {
                await native.invoke('createShortcut', 'Desktop');
                statusText(view.status, text.shortcutAdded);
            } catch (error) {
                const conflict = error?.message?.startsWith('SHORTCUT_OTHER_INSTALLATION:');
                statusText(view.status, conflict ? text.shortcutConflict : text.shortcutError, true);
            } finally {
                shortcut.disabled = false;
                if (document.activeElement === view.dialog || document.activeElement === document.body) {
                    shortcut.focus({preventScroll: true});
                }
            }
        });
        item('version', () => {
            view.dialog.close();
            window.panopticonSelectVersion();
        });
        item('updates', () => {
            view.dialog.close();
            window.panopticonCheckUpdates();
        });
        item('settings', () => {
            view.dialog.close();
            showSettings();
        });
        view.body.append(menu, view.status);
        view.show(shortcut);
    }

    function showNotice(id, title, detail, action) {
        const text = labels();
        const view = createDialog(id, title);
        if (!view) return;
        view.body.append(element('p', 'pt-launch-copy', detail));
        const actions = element('footer', 'pt-launch-footer');
        const close = button(action ? text.later : text.close, !action);
        close.addEventListener('click', () => view.dialog.close());
        actions.append(close);
        if (action) {
            const settings = button(text.settings, true);
            settings.addEventListener('click', () => {
                view.dialog.close();
                action();
            });
            actions.append(settings);
        }
        view.dialog.append(actions);
        view.show();
    }

    native.on('launchTimeout', data => {
        const text = labels();
        const detail = data?.mode === 'steam' ? text.timeoutSteam : data?.mode === 'direct' ? text.timeoutDirect : text.timeoutText;
        showNotice('pt-launch-timeout', text.timeoutTitle, detail, showSettings);
    });

    async function gameExitError() {
        try {
            const message = await native.invoke('getGameExitError');
            if (typeof message === 'string' && message) showNotice('pt-game-error', labels().gameError, message);
        } catch (_) {
            // A native host that cannot answer cannot supply a crash report.
        }
    }

    native.on('gameExitError', gameExitError);
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', gameExitError, {once: true});
    else void gameExitError();

    window.PTHubLaunchTools = {
        labels,
        controls: {element, createDialog, block, button, statusText, choices},
        showMenu,
        phaseLabel(state, lang) {
            const detail = state?.detail || state?.phase;
            if (detail === 'preparingVersion' && state.version) return window.panopticonVersionProgress?.(state.version, lang) || labels(lang)[detail];
            return namedPhases.has(detail) ? labels(lang)[detail] : undefined;
        },
    };
})();
