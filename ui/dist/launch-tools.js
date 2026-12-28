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

    function startSnow() {
        if (!document.body || window.PTHubSnow) return;
        const motion = window.matchMedia('(prefers-reduced-motion: reduce)');
        const overlay = 'dialog[open], .modal:not(dialog), [role="dialog"]:not(dialog)';
        const canvas = document.createElement('canvas');
        canvas.className = 'pt-snow';
        canvas.setAttribute('aria-hidden', 'true');
        document.body.append(canvas);
        const ctx = canvas.getContext('2d');
        if (!ctx) { canvas.remove(); return; }
        const STEP = 6;
        const MAX_GROUND = 9;
        const MAX_CAP = 6;
        let width = 0, height = 0, dpr = 1, columns = 0;
        let ground = new Float32Array(0);
        let surfaces = [];
        let flakes = [];
        let raf = 0, last = 0, measureAt = 0, resizeTimer = 0;
        let sparkles = [];
        let ripples = [];

        function collectSurfaces() {
            const next = [];
            const previous = new Map();
            for (const surface of surfaces) previous.set(surface.key, surface);
            function add(node, inset) {
                if (!node || !node.isConnected) return;
                const rect = node.getBoundingClientRect();
                if (rect.width < 28 || rect.height < 8 || rect.bottom < 0 || rect.top > height) return;
                const left = Math.max(2, rect.left + inset);
                const right = Math.min(width - 2, rect.right - inset);
                if (right - left < 16) return;
                const key = node;
                const old = previous.get(key);
                const taper = Math.min(24, (right - left) * 0.22);
                next.push({key, left, right, top: rect.top, taper, piles: old && old.piles.length === Math.ceil((right - left) / STEP) + 1 ? old.piles : new Float32Array(Math.ceil((right - left) / STEP) + 1)});
            }
            for (const node of document.querySelectorAll('.btn-main')) add(node, 8);
            for (const node of document.querySelectorAll('.pt-design-actual-decor .pt-design-decoration')) {
                add(node.querySelector('img, video') || node, 2);
            }
            surfaces = next;
        }

        function spawn(flake) {
            flake.x = Math.random() * width;
            flake.y = -6 - Math.random() * 26;
            flake.prevY = flake.y;
            flake.r = 0.7 + Math.random() * 1.5;
            flake.vy = 15 + Math.random() * 24;
            flake.wind = 2 + Math.random() * 6;
            flake.sway = 6 + Math.random() * 14;
            flake.freq = 0.5 + Math.random() * 1.2;
            flake.phase = Math.random() * Math.PI * 2;
            flake.alpha = 0.32 + Math.random() * 0.45;
            return flake;
        }

        function resize() {
            dpr = Math.min(window.devicePixelRatio || 1, 1.5);
            width = Math.max(1, window.innerWidth);
            height = Math.max(1, window.innerHeight);
            canvas.width = Math.round(width * dpr);
            canvas.height = Math.round(height * dpr);
            canvas.style.width = width + 'px';
            canvas.style.height = height + 'px';
            ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
            const nextColumns = Math.max(1, Math.ceil(width / STEP));
            const scaled = new Float32Array(nextColumns);
            for (let i = 0; i < nextColumns; i++) {
                scaled[i] = ground.length ? ground[Math.min(ground.length - 1, Math.floor(i * ground.length / nextColumns))] : 1.6 + Math.sin(i * 0.19);
            }
            ground = scaled;
            columns = nextColumns;
            surfaces = [];
            collectSurfaces();
            const target = Math.max(26, Math.min(72, Math.round(width / 22)));
            while (flakes.length < target) {
                const flake = spawn({});
                flake.y = Math.random() * height;
                flakes.push(flake);
            }
            flakes.length = target;
            measureAt = 0;
        }

        function settle(piles, x, maximum) {
            const center = x / STEP;
            for (let i = Math.max(0, Math.ceil(center - 4)); i <= Math.min(piles.length - 1, center + 4); i++) {
                const shape = 0.74 + 0.16 * Math.sin(i * 0.19) + 0.1 * Math.cos(i * 0.47);
                const weight = 0.5 + 0.5 * Math.cos((i - center) * Math.PI / 4);
                piles[i] += (maximum * shape - piles[i]) * weight * 0.16;
            }
        }

        function capHeight(surface, x, value) {
            const edge = Math.max(0, Math.min(1, (x - surface.left) / surface.taper, (surface.right - x) / surface.taper));
            return value * edge * edge * (3 - 2 * edge);
        }

        function drawGround() {
            ctx.beginPath();
            ctx.moveTo(0, height);
            ctx.lineTo(0, height - ground[0]);
            let px = 0, py = height - ground[0];
            for (let i = 1; i < columns; i++) {
                const x = i * STEP, y = height - ground[i];
                ctx.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
                px = x; py = y;
            }
            ctx.lineTo(width, py);
            ctx.lineTo(width, height);
            ctx.closePath();
            ctx.fillStyle = 'rgba(238, 244, 255, 0.88)';
            ctx.fill();
        }

        function drawSurface(surface) {
            const piles = surface.piles;
            let any = false;
            for (let i = 0; i < piles.length; i++) if (piles[i] > 0.15) { any = true; break; }
            if (!any) return;
            ctx.beginPath();
            ctx.moveTo(surface.left, surface.top + 0.4);
            let px = surface.left, py = surface.top;
            ctx.lineTo(px, py);
            for (let i = 1; i < piles.length; i++) {
                const x = Math.min(surface.right, surface.left + i * STEP), y = surface.top - capHeight(surface, x, piles[i]);
                ctx.quadraticCurveTo(px, py, (px + x) / 2, (py + y) / 2);
                px = x; py = y;
            }
            ctx.lineTo(px, py);
            ctx.lineTo(surface.right, surface.top + 0.4);
            ctx.closePath();
            ctx.fillStyle = 'rgba(240, 246, 255, 0.9)';
            ctx.fill();
        }

        function spawnSparkles(x, y, count, power) {
            for (let i = 0; i < count; i++) {
                const angle = Math.random() * Math.PI * 2;
                const speed = (26 + Math.random() * 85) * (power || 1);
                sparkles.push({
                    x, y,
                    vx: Math.cos(angle) * speed,
                    vy: Math.sin(angle) * speed - 16,
                    age: 0,
                    life: 0.18 + Math.random() * 0.14,
                    size: 1.1 + Math.random() * 1.9
                });
            }
            if (sparkles.length > 96) sparkles.splice(0, sparkles.length - 96);
        }

        function meltSnowAt(x, y, amount, radius) {
            let melted = 0, meltedX = 0, meltedY = 0;
            const reach = radius || 58;
            if (y > height - 55) {
                const from = Math.max(0, Math.floor((x - reach) / STEP));
                const to = Math.min(columns - 1, Math.ceil((x + reach) / STEP));
                for (let i = from; i <= to; i++) {
                    const distance = Math.abs(i * STEP - x);
                    if (distance >= reach) continue;
                    const falloff = 1 - distance / reach;
                    const loss = Math.min(ground[i], amount * falloff * falloff);
                    if (loss > 0) {
                        ground[i] -= loss;
                        melted += loss;
                        meltedX = i * STEP;
                        meltedY = height - ground[i];
                    }
                }
            }
            for (const surface of surfaces) {
                if (Math.abs(y - surface.top) > 38 || x < surface.left - reach || x > surface.right + reach) continue;
                const from = Math.max(0, Math.floor((x - reach - surface.left) / STEP));
                const to = Math.min(surface.piles.length - 1, Math.ceil((x + reach - surface.left) / STEP));
                for (let i = from; i <= to; i++) {
                    const px = surface.left + i * STEP;
                    const distance = Math.abs(px - x);
                    if (distance >= reach) continue;
                    const edge = Math.min(1, (px - surface.left) / surface.taper, (surface.right - px) / surface.taper);
                    if (edge <= 0) continue;
                    const falloff = 1 - distance / reach;
                    const loss = Math.min(surface.piles[i], amount * falloff * falloff * edge);
                    if (loss > 0) {
                        surface.piles[i] -= loss;
                        melted += loss;
                        meltedX = px;
                        meltedY = surface.top - surface.piles[i];
                    }
                }
            }
            return melted > 0 ? { x: meltedX, y: meltedY } : null;
        }

        function addRipple(x, y) {
            ripples.push({ x, y, age: 0, life: 0.24, start: 4, maxRadius: 48 });
            if (ripples.length > 12) ripples.shift();
            spawnSparkles(x, y, 6, 0.9);
            for (const flake of flakes) {
                const dx = flake.x - x, dy = flake.y - y;
                if (dx * dx + dy * dy < 11025) {
                    spawnSparkles(flake.x, flake.y, 4, 1.1);
                    spawn(flake);
                }
            }
            meltSnowAt(x, y, 9, 78);
        }

        function onSnowClick(event) {
            if (event.button !== undefined && event.button !== 0) return;
            if (canvas.hidden || motion.matches || document.hidden) return;
            addRipple(event.clientX, event.clientY);
            render();
        }
        const downEvent = window.PointerEvent ? 'pointerdown' : 'mousedown';
        window.addEventListener(downEvent, onSnowClick, { capture: true, passive: true });

        function drawSparkles() {
            for (const sparkle of sparkles) {
                const k = 1 - sparkle.age / sparkle.life;
                if (k <= 0) continue;
                const radius = sparkle.size * (0.35 + 0.65 * k);
                ctx.globalAlpha = Math.min(1, k * 1.15);
                ctx.fillStyle = '#ffffff';
                ctx.beginPath();
                ctx.arc(sparkle.x, sparkle.y, radius, 0, Math.PI * 2);
                ctx.fill();
                ctx.strokeStyle = 'rgba(222, 240, 255, ' + (k * 0.8) + ')';
                ctx.lineWidth = Math.max(0.5, radius * 0.42);
                const arm = radius * 2.4;
                ctx.beginPath();
                ctx.moveTo(sparkle.x - arm, sparkle.y);
                ctx.lineTo(sparkle.x + arm, sparkle.y);
                ctx.moveTo(sparkle.x, sparkle.y - arm);
                ctx.lineTo(sparkle.x, sparkle.y + arm);
                ctx.stroke();
            }
            ctx.globalAlpha = 1;
        }

        function drawRipples() {
            for (const ripple of ripples) {
                const k = Math.min(1, ripple.age / ripple.life);
                const radius = ripple.start + (ripple.maxRadius - ripple.start) * (1 - Math.pow(1 - k, 2));
                ctx.globalAlpha = (1 - k) * 0.6;
                ctx.strokeStyle = 'rgba(235, 246, 255, 1)';
                ctx.lineWidth = 2.2 * (1 - k) + 0.5;
                ctx.beginPath();
                ctx.arc(ripple.x, ripple.y, radius, 0, Math.PI * 2);
                ctx.stroke();
            }
            ctx.globalAlpha = 1;
        }

        function render() {
            ctx.clearRect(0, 0, width, height);
            drawGround();
            for (const surface of surfaces) drawSurface(surface);
            ctx.fillStyle = '#ffffff';
            for (const flake of flakes) {
                ctx.globalAlpha = flake.alpha;
                ctx.beginPath();
                ctx.arc(flake.x, flake.y, flake.r, 0, Math.PI * 2);
                ctx.fill();
            }
            ctx.globalAlpha = 1;
            drawSparkles();
            drawRipples();
        }

        function tick(now) {
            raf = 0;
            if (document.hidden) return;
            if (last && !ripples.length && !sparkles.length && now - last < 1000 / 30 - 1) {
                raf = requestAnimationFrame(tick);
                return;
            }
            if (!last) last = now;
            const dt = Math.min(0.05, Math.max(0.001, (now - last) / 1000));
            last = now;
            if (now >= measureAt) { collectSurfaces(); measureAt = now + 400; }
            const t = now / 1000;
            for (const flake of flakes) {
                flake.prevY = flake.y;
                flake.y += flake.vy * dt;
                flake.x += (flake.wind + Math.sin(t * flake.freq + flake.phase) * flake.sway) * dt;
                if (flake.x < -6) flake.x = width + 6;
                else if (flake.x > width + 6) flake.x = -6;
                let landed = false;
                for (const surface of surfaces) {
                    if (flake.x < surface.left || flake.x > surface.right) continue;
                    let idx = Math.floor((flake.x - surface.left) / STEP);
                    if (idx < 0) idx = 0; else if (idx >= surface.piles.length) idx = surface.piles.length - 1;
                    const level = surface.top - capHeight(surface, flake.x, surface.piles[idx]);
                    if (flake.y >= level && flake.prevY < level) {
                        settle(surface.piles, flake.x - surface.left, MAX_CAP);
                        landed = true;
                        break;
                    }
                }
                if (!landed) {
                    let idx = Math.floor(flake.x / STEP);
                    if (idx < 0) idx = 0; else if (idx >= columns) idx = columns - 1;
                    if (flake.y >= height - ground[idx]) {
                        settle(ground, flake.x, MAX_GROUND);
                        landed = true;
                    }
                }
                if (landed || flake.y > height + 8) spawn(flake);
            }
            for (let i = sparkles.length - 1; i >= 0; i--) {
                const sparkle = sparkles[i];
                sparkle.age += dt;
                if (sparkle.age >= sparkle.life) { sparkles.splice(i, 1); continue; }
                sparkle.vy += 95 * dt;
                sparkle.x += sparkle.vx * dt;
                sparkle.y += sparkle.vy * dt;
                const drag = Math.pow(0.22, dt);
                sparkle.vx *= drag;
                sparkle.vy *= drag;
            }
            for (let i = ripples.length - 1; i >= 0; i--) {
                ripples[i].age += dt;
                if (ripples[i].age >= ripples[i].life) ripples.splice(i, 1);
            }
            render();
            raf = requestAnimationFrame(tick);
        }

        function start() {
            if (raf || document.hidden) return;
            last = 0;
            raf = requestAnimationFrame(tick);
        }
        function stop() {
            if (raf) cancelAnimationFrame(raf);
            raf = 0;
            last = 0;
        }

        function syncSnow() {
            canvas.hidden = document.hidden || Boolean(document.querySelector(overlay));
            if (canvas.hidden || motion.matches) {
                stop();
                sparkles.length = ripples.length = 0;
                if (!canvas.hidden) render();
                return;
            }
            if (!raf) {
                measureAt = 0;
                start();
            }
        }

        document.addEventListener('visibilitychange', syncSnow);
        motion.addEventListener('change', syncSnow);
        new MutationObserver(syncSnow).observe(document.body, {
            subtree: true, childList: true, attributes: true, attributeFilter: ['open']
        });
        window.addEventListener('resize', () => {
            cancelAnimationFrame(resizeTimer);
            resizeTimer = requestAnimationFrame(() => { resize(); render(); });
        });
        resize();
        render();
        syncSnow();
        window.PTHubSnow = {refresh: () => { measureAt = 0; }};
    }
    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', startSnow, {once: true});
    else startSnow();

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
