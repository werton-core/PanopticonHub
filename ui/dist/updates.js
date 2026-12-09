(function () {
    'use strict';

    const copy = {
        ru: {
            title: 'Обновления',
            mode: 'Режим обновлений',
            ask: 'Спрашивать',
            auto: 'Устанавливать автоматически',
            manual: 'Проверять вручную',
            installed: 'Установленная версия',
            check: 'Проверить обновления',
            checking: 'Проверяем обновления…',
            current: 'Установлена актуальная версия.',
            available: 'Доступно обновление',
            checkError: 'Не удалось проверить обновления. Повторите попытку.',
            loadError: 'Не удалось загрузить режим обновлений.',
            saveError: 'Не удалось сохранить режим обновлений.',
            install: 'Установить обновление',
            installing: 'Скачиваем обновление…',
            verifying: 'Проверяем скачанный файл…',
            megabytes: 'МБ',
            started: 'Установщик запущен.',
            installError: 'Не удалось установить обновление. Повторите попытку.',
            gameRunning: 'Закройте Garry’s Mod, чтобы установить обновление.',
            unmanaged: 'Для обновлений установите Panopticon Hub через официальный установщик.',
            unavailable: 'Это обновление больше недоступно. Проверьте обновления ещё раз.',
            later: 'Позже',
            dontAsk: 'Больше не спрашивать',
            dismiss: 'Закрыть',
            retry: 'Повторить проверку',
            closeTitle: 'Закрыть игру?',
            closeStandalone: 'Hub закроет Garry’s Mod. Несохранённый прогресс будет потерян.',
            closeBody: 'Чтобы установить обновление, нужно закрыть Garry’s Mod. Hub закроет игру сам. Несохранённый прогресс будет потерян.',
            closeCancel: 'Не сейчас',
            closeNow: 'Закрыть игру',
            closing: 'Ожидаем завершения игры…',
            gameLaunching: 'Дождитесь завершения запуска игры.',
            gameUnverified: 'Не удалось проверить, закрыта ли игра. Закройте Garry’s Mod и повторите проверку.',
            forceTitle: 'Игра не закрылась',
            forceBody: 'Игра не завершилась за отведённое время. Завершить процессы Garry’s Mod принудительно?',
            forceNow: 'Завершить принудительно',
            closeError: 'Не удалось закрыть игру. Закройте Garry’s Mod вручную и повторите попытку.',
        },
        en: {
            title: 'Updates',
            mode: 'Update mode',
            ask: 'Ask',
            auto: 'Install automatically',
            manual: 'Check manually',
            installed: 'Installed version',
            check: 'Check for updates',
            checking: 'Checking for updates…',
            current: 'You have the latest version.',
            available: 'Update available',
            checkError: 'Could not check for updates. Try again.',
            loadError: 'Could not load the update mode.',
            saveError: 'Could not save the update mode.',
            install: 'Install update',
            installing: 'Downloading the update…',
            verifying: 'Verifying the downloaded file…',
            megabytes: 'MB',
            started: 'The installer has started.',
            installError: 'Could not install the update. Try again.',
            gameRunning: 'Close Garry’s Mod to install the update.',
            unmanaged: 'To get updates, install Panopticon Hub using the official installer.',
            unavailable: 'This update is no longer available. Check for updates again.',
            later: 'Later',
            dontAsk: 'Don’t ask again',
            dismiss: 'Close',
            retry: 'Check again',
            closeTitle: 'Close the game?',
            closeStandalone: 'Hub will close Garry’s Mod. Unsaved progress will be lost.',
            closeBody: 'Garry’s Mod must be closed to install the update. Hub will close it for you. Unsaved progress will be lost.',
            closeCancel: 'Not now',
            closeNow: 'Close game',
            closing: 'Waiting for the game to exit…',
            gameLaunching: 'Wait for the game to finish launching.',
            gameUnverified: 'Could not verify that the game is closed. Close Garry’s Mod and try again.',
            forceTitle: 'The game did not close',
            forceBody: 'The game has not exited in time. Terminate the Garry’s Mod processes anyway?',
            forceNow: 'Terminate',
            closeError: 'Could not close the game. Close Garry’s Mod manually and try again.',
        },
        fr: {
            title: 'Mises à jour',
            mode: 'Mode de mise à jour',
            ask: 'Demander',
            auto: 'Installer automatiquement',
            manual: 'Vérifier manuellement',
            installed: 'Version installée',
            check: 'Rechercher des mises à jour',
            checking: 'Recherche de mises à jour…',
            current: 'Vous avez la dernière version.',
            available: 'Mise à jour disponible',
            checkError: 'Impossible de rechercher des mises à jour. Réessayez.',
            loadError: 'Impossible de charger le mode de mise à jour.',
            saveError: 'Impossible d’enregistrer le mode de mise à jour.',
            install: 'Installer la mise à jour',
            installing: 'Téléchargement de la mise à jour…',
            verifying: 'Vérification du fichier téléchargé…',
            megabytes: 'Mo',
            started: 'Le programme d’installation a démarré.',
            installError: 'Impossible d’installer la mise à jour. Réessayez.',
            gameRunning: 'Fermez Garry’s Mod pour installer la mise à jour.',
            unmanaged: 'Pour recevoir les mises à jour, installez Panopticon Hub avec le programme d’installation officiel.',
            unavailable: 'Cette mise à jour n’est plus disponible. Relancez la recherche.',
            later: 'Plus tard',
            dontAsk: 'Ne plus demander',
            dismiss: 'Fermer',
            retry: 'Relancer la recherche',
            closeTitle: 'Fermer le jeu ?',
            closeStandalone: 'Hub fermera Garry’s Mod. La progression non enregistrée sera perdue.',
            closeBody: 'Garry’s Mod doit être fermé pour installer la mise à jour. Hub le fermera pour vous. La progression non enregistrée sera perdue.',
            closeCancel: 'Pas maintenant',
            closeNow: 'Fermer le jeu',
            closing: 'Attente de la fermeture du jeu…',
            gameLaunching: 'Attendez la fin du lancement du jeu.',
            gameUnverified: 'Impossible de vérifier que le jeu est fermé. Fermez Garry’s Mod et réessayez.',
            forceTitle: 'Le jeu ne s’est pas fermé',
            forceBody: 'Le jeu ne s’est pas terminé à temps. Forcer l’arrêt des processus Garry’s Mod ?',
            forceNow: 'Forcer l’arrêt',
            closeError: 'Impossible de fermer le jeu. Fermez Garry’s Mod manuellement et réessayez.',
        },
    };

    const native = window.electron;
    if (!native) return;

    const modes = ['ask', 'auto', 'manual'];
    const otherModals = '.modal-dim.open, .st-dialog-dim, dialog[open]';
    const errors = ['checkError', 'installError', 'unavailable', 'unmanaged', 'gameRunning', 'gameLaunching', 'gameUnverified', 'loadError', 'saveError'];
    const installErrors = new Map([
        ['UPDATE_GAME_RUNNING', 'gameRunning'],
        ['UPDATE_GAME_LAUNCHING', 'gameLaunching'],
        ['UPDATE_GAME_UNVERIFIED', 'gameUnverified'],
        ['UPDATE_UNMANAGED', 'unmanaged'],
        ['UPDATE_NOT_AVAILABLE', 'unavailable'],
    ]);
    let mode, modeError, version, release, settings, prompt, floating, progress;
    let phase, savingMode = false, startupReady = false, startupChecked = false;
    let backgroundOffer = false, offerAfterCheck = false;
    let visible = false, running, launching = false;
    let gameRevision = 0, retryAfterGameRevision, gameSettleTimer;

    function element(tag, className) {
        const node = document.createElement(tag);
        if (className) node.className = className;
        return node;
    }

    function button(className, handler) {
        const node = element('button', className);
        node.type = 'button';
        node.addEventListener('click', handler);
        return node;
    }

    function setText(node, value) {
        if (node.textContent !== value) node.textContent = value;
    }

    function busy() {
        return phase === 'checking' || phase === 'installing' || phase === 'started';
    }

    function canInstall() {
        // Запущенную игру можно закрыть из предложения после нажатия.
        return release && !busy() && !savingMode && !launching
            && gameSettleTimer === undefined && phase !== 'unmanaged';
    }

    function showStatus(node, label, key) {
        setText(node, label || '');
        node.classList.toggle('is-error', errors.includes(key));
    }

    function buildProgress() {
        const box = element('div', 'pt-update-progress');
        box.hidden = true;
        const bar = element('progress', 'pt-update-progress__bar');
        bar.max = 100;
        const details = element('div', 'pt-update-progress__details');
        const size = element('span');
        const percent = element('strong');
        details.append(size, percent);
        box.append(bar, details);
        return {box, bar, details, size, percent};
    }

    function renderProgress(view, labels, lang) {
        view.box.hidden = phase !== 'installing';
        if (view.box.hidden) return;
        view.bar.setAttribute('aria-label', labels.installing);
        view.details.hidden = !progress;
        if (!progress) {
            view.bar.removeAttribute('value');
            view.bar.removeAttribute('aria-valuetext');
            return;
        }
        const {received, total} = progress;
        const percent = Math.floor(received / total * 100);
        const text = new Intl.NumberFormat(lang, {style: 'percent'}).format(percent / 100);
        const size = new Intl.NumberFormat(lang, {maximumFractionDigits: 1});
        setText(view.size, size.format(received / 1e6) + ' / ' + size.format(total / 1e6) + ' ' + labels.megabytes);
        setText(view.percent, text);
        view.bar.value = percent;
        view.bar.setAttribute('aria-valuetext', text);
    }

    function render() {
        const lang = document.documentElement.lang.toLowerCase().split('-')[0];
        const labels = copy[lang] || copy.en;
        const locale = copy[lang] ? lang : 'en';
        const releaseTitle = release ? labels.available + ' · ' + release.version : '';
        const installing = phase === 'installing';
        let statusKey = phase;
        if (phase === 'available') statusKey = launching ? 'gameLaunching' : running ? 'gameRunning' : undefined;
        if (installing && progress && progress.received === progress.total) statusKey = 'verifying';
        if (settings) {
            setText(settings.title, labels.title);
            setText(settings.label, labels.mode);
            settings.modeControl.update({
                value: mode,
                options: modes.map(value => ({value, label: labels[value]})),
                locked: !mode || savingMode || phase === 'installing' || phase === 'started',
            });
            setText(settings.version, version ? labels.installed + ' ' + version : '');
            setText(settings.check, labels.check);
            settings.check.disabled = busy();
            setText(settings.releaseTitle, releaseTitle);
            setText(settings.notes, release?.body || '');
            settings.notes.hidden = installing || !release?.body;
            setText(settings.install, labels.install);
            settings.install.hidden = !release;
            settings.install.disabled = !canInstall();
            showStatus(settings.modeStatus, labels[modeError], modeError);
            showStatus(settings.status, labels[statusKey], statusKey);
            renderProgress(settings.progress, labels, locale);
        }
        if (prompt) {
            setText(prompt.title, releaseTitle || labels.title);
            setText(prompt.notes, release?.body || '');
            prompt.notes.hidden = installing || !release?.body;
            setText(prompt.label, labels.dontAsk);
            const retry = prompt.manual && (phase === 'checkError' || phase === 'unavailable');
            setText(prompt.later, prompt.manual ? labels.dismiss : labels.later);
            setText(prompt.install, retry ? labels.retry : labels.install);
            prompt.checkbox.disabled = savingMode || busy();
            prompt.later.disabled = savingMode || (prompt.manual ? phase === 'installing' || phase === 'started' : busy());
            prompt.install.hidden = prompt.manual && !release && !retry;
            prompt.install.disabled = !retry && !canInstall();
            const promptStatus = installing ? statusKey : modeError || statusKey;
            showStatus(prompt.status, labels[promptStatus], promptStatus);
            renderProgress(prompt.progress, labels, locale);
        }
        if (floating) {
            floating.box.hidden = !installing || Boolean(prompt || settings);
            if (!floating.box.hidden) {
                setText(floating.title, labels.title + (release ? ' · ' + release.version : ''));
                showStatus(floating.status, labels[statusKey], statusKey);
                renderProgress(floating.progress, labels, locale);
            }
        }
    }

    async function saveMode(value) {
        if (value === mode) return true;
        savingMode = true;
        modeError = undefined;
        render();
        try {
            await native.invoke('updateSetMode', value);
            mode = value;
            if (mode === 'manual') backgroundOffer = false;
            return true;
        } catch (_) {
            modeError = 'saveError';
            return false;
        } finally {
            savingMode = false;
            render();
            tryBackground();
        }
    }

    async function check(background) {
        if (busy()) return;
        backgroundOffer = false;
        retryAfterGameRevision = undefined;
        release = undefined;
        phase = 'checking';
        offerAfterCheck = background;
        render();
        try {
            const result = await native.invoke('updateCheck');
            if (result != null && (typeof result.version !== 'string' || !result.version)) throw new Error('Invalid update.');
            if (result) {
                release = {version: result.version, body: typeof result.body === 'string' ? result.body : ''};
                backgroundOffer = offerAfterCheck && mode !== 'manual';
            }
            phase = release ? 'available' : 'current';
        } catch (_) {
            phase = 'checkError';
        }
        render();
        tryBackground();
    }

    async function install(automatic = false) {
        if (!canInstall()) return;
        const beforeInstall = gameRevision;
        backgroundOffer = false;
        progress = undefined;
        phase = 'installing';
        render();
        try {
            await native.invoke('updateInstall');
            phase = 'started';
        } catch (error) {
            phase = installErrors.get(error?.code) || installErrors.get(error?.message) || 'installError';
            if (phase === 'unavailable') release = undefined;
            if (automatic && (phase === 'gameRunning' || phase === 'gameLaunching')) {
                backgroundOffer = true;
                // The native scan may see a game before WebView receives a process event.
                if (!running && !launching && gameRevision === beforeInstall) retryAfterGameRevision = gameRevision;
            } else if (phase === 'gameRunning' && !automatic && !launching) {
                showClosePrompt();
            }
        } finally {
            progress = undefined;
        }
        render();
        tryBackground();
    }

    function buildSettings(viewport) {
        const section = element('section', 'st-block pt-update-settings');
        const title = element('h3', 'st-block__head');
        const body = element('div', 'st-block__body');
        const row = element('div', 'st-set-row');
        // Обычный текст, а не <label for>: клик по подписи не должен открывать список.
        const label = element('span', 'st-set-name');
        const mount = element('div', 'pt-update-mode-mount');
        label.id = 'pt-update-mode-label';
        const modeControl = window.PTHubMountDropdown(mount, {
            id: 'pt-update-mode', labelledBy: label.id, className: 'pt-update-mode',
            fixed: true, onChange: value => { void saveMode(value); },
        });
        row.append(label, mount);

        const actionRow = element('div', 'st-set-row');
        const version = element('span', 'st-set-desc');
        const checkButton = button('a-btn ghost pt-update-button', () => check(false));
        actionRow.append(version, checkButton);
        const modeStatus = element('p', 'pt-update-status');
        const status = element('p', 'pt-update-status');
        modeStatus.setAttribute('role', 'status');
        status.setAttribute('role', 'status');
        const releaseTitle = element('p', 'st-set-name pt-update-release-title');
        releaseTitle.setAttribute('aria-live', 'polite');
        const notes = element('p', 'pt-update-notes');
        const installButton = button('a-btn pt-update-button', () => install());
        const progress = buildProgress();
        body.append(row, modeStatus, actionRow, releaseTitle, notes, status, progress.box, installButton);
        section.append(title, body);
        viewport.append(section);
        return {viewport, section, title, label, modeControl, version, check: checkButton, releaseTitle, notes, status, modeStatus, progress, install: installButton};
    }

    function showPrompt(manual = false) {
        if (prompt) return;
        const dialog = element('dialog', 'modal pt-update-dialog no-drag-window');
        const head = element('header', 'modal-head');
        const title = element('h2', 'modal-title');
        title.id = 'pt-update-title';
        title.tabIndex = -1;
        dialog.setAttribute('aria-labelledby', title.id);
        head.append(title);

        const body = element('div', 'modal-body');
        const notes = element('p', 'pt-update-notes');
        const choice = element('label', 'pt-update-choice');
        const checkbox = element('input');
        checkbox.type = 'checkbox';
        const label = element('span');
        choice.append(checkbox, label);
        const status = element('p', 'pt-update-status');
        status.setAttribute('role', 'status');
        const progress = buildProgress();
        body.append(notes);
        if (!manual) body.append(choice);
        body.append(status, progress.box);

        async function choose(accept) {
            if (savingMode || (accept ? busy() : prompt.later.disabled)) return;
            if (checkbox.checked && !(await saveMode('manual'))) return;
            if (!accept) dialog.close();
            else if (manual && (phase === 'checkError' || phase === 'unavailable')) await check(false);
            else await install();
        }

        const actions = element('footer', 'pt-update-actions');
        const later = button('a-btn ghost pt-update-button', () => choose(false));
        const installButton = button('a-btn pt-update-button', () => choose(true));
        actions.append(later, installButton);
        dialog.append(head, body, actions);
        dialog.addEventListener('cancel', event => {
            event.preventDefault();
            void choose(false);
        });
        dialog.addEventListener('close', () => {
            prompt = undefined;
            modeError = undefined;
            dialog.remove();
            render();
        }, {once: true});
        prompt = {manual, title, notes, label, checkbox, status, progress, later, install: installButton};
        render();
        document.body.append(dialog);
        dialog.showModal();
        title.focus({preventScroll: true});
    }

    function showClosePrompt(forUpdate = true) {
        if (document.querySelector('.pt-game-close-dialog')) return;
        const labels = copy[document.documentElement.lang.toLowerCase().split('-')[0]] || copy.en;
        const dialog = element('dialog', 'modal pt-update-dialog pt-game-close-dialog no-drag-window');
        const head = element('header', 'modal-head');
        const title = element('h2', 'modal-title');
        title.tabIndex = -1;
        dialog.setAttribute('aria-labelledby', 'pt-game-close-title');
        title.id = 'pt-game-close-title';
        head.append(title);
        const body = element('div', 'modal-body');
        const text = element('p', 'pt-update-notes');
        const status = element('p', 'pt-update-status');
        status.setAttribute('role', 'status');
        body.append(text, status);
        const actions = element('footer', 'pt-update-actions');
        const cancel = button('a-btn ghost pt-update-button', () => dialog.close());
        let force = false, closing = false, closed = false;
        const confirm = button('a-btn pt-update-button', async () => {
            closing = confirm.disabled = cancel.disabled = true;
            dialog.setAttribute('aria-busy', 'true');
            showStatus(status, labels.closing);
            try {
                const result = await native.invoke('closeGame', {force});
                if (result?.closed === true) {
                    closed = true;
                    dialog.close();
                    return;
                }
                if (result?.closed !== false || force) throw new Error();
                force = true;
                setText(title, labels.forceTitle);
                setText(text, labels.forceBody);
                setText(confirm, labels.forceNow);
                showStatus(status);
                confirm.disabled = false;
            } catch (error) {
                const key = installErrors.get(error?.message);
                showStatus(status, labels[key] || labels.closeError, key || 'installError');
                confirm.hidden = true;
            } finally {
                dialog.removeAttribute('aria-busy');
                closing = cancel.disabled = false;
                if (!closed) title.focus({preventScroll: true});
            }
        });
        actions.append(cancel, confirm);
        dialog.append(head, body, actions);
        dialog.addEventListener('cancel', event => {
            event.preventDefault();
            if (!closing) dialog.close();
        });
        dialog.addEventListener('close', () => {
            dialog.remove();
            if (!closed || !forUpdate) return;
            clearTimeout(gameSettleTimer);
            gameSettleTimer = undefined;
            phase = 'available';
            void install();
        }, {once: true});
        setText(title, labels.closeTitle);
        setText(text, forUpdate ? labels.closeBody : labels.closeStandalone);
        cancel.textContent = labels.closeCancel;
        confirm.textContent = labels.closeNow;
        document.body.append(dialog);
        dialog.showModal();
        title.focus({preventScroll: true});
    }

    window.panopticonCheckUpdates = function () {
        if (prompt) return;
        offerAfterCheck = backgroundOffer = false;
        showPrompt(true);
        if (!busy()) {
            void check(false);
        }
    };

    window.panopticonCloseGame = () => showClosePrompt(false);

    function tryBackground() {
        if (!startupReady || !mode || savingMode || !visible || document.hidden || running !== false || launching
            || gameSettleTimer !== undefined || retryAfterGameRevision === gameRevision
            || !document.querySelector('.hub') || document.querySelector(otherModals)) return;
        if (!startupChecked) {
            startupChecked = true;
            if (mode !== 'manual' && !phase) void check(true);
            return;
        }
        if (!backgroundOffer || !canInstall()) return;
        backgroundOffer = false;
        if (mode === 'ask') showPrompt();
        if (mode === 'auto') void install(true);
    }

    function gameStateChanged() {
        gameRevision++;
        clearTimeout(gameSettleTimer);
        gameSettleTimer = undefined;
        if (running !== false || launching) return;
        // Launch progress and the game PID arrive as separate events.
        gameSettleTimer = setTimeout(() => {
            gameSettleTimer = undefined;
            if (phase === 'gameRunning' || phase === 'gameLaunching') phase = 'available';
            render();
            tryBackground();
        }, 120);
    }

    window.panopticonUpdatesReady = async function () {
        if (startupReady) return;
        try {
            const consent = await native.invoke('store', 'get', 'legalConsent');
            if (!consent?.acceptedAt) return;
            startupReady = true;
            tryBackground();
        } catch (_) {
            // A later first-run callback may succeed.
        }
    };

    function syncDom() {
        const viewport = document.querySelector('.modal.m-settings > .modal-body');
        if (!viewport || !window.PTHubMountDropdown) {
            const closed = Boolean(settings);
            settings?.modeControl.dispose();
            settings = undefined;
            if (closed) render();
        } else if (settings?.viewport !== viewport || !viewport.contains(settings.section)) {
            settings?.modeControl.dispose();
            settings = buildSettings(viewport);
            render();
        }
        tryBackground();
    }

    function bindSnapshot(channel, event, apply, fallback) {
        let received = false;
        function update(value) {
            received = true;
            apply(value);
            render();
            tryBackground();
        }
        native.on(event, update);
        native.invoke(channel).then(value => {
            if (!received) update(value);
        }).catch(() => {
            if (!received) update(fallback);
        });
    }

    function start() {
        const box = element('div', 'st-toast pt-update-floating');
        box.hidden = true;
        const title = element('div', 'st-toast__title');
        const status = element('p', 'pt-update-status');
        status.setAttribute('role', 'status');
        const download = buildProgress();
        box.append(title, status, download.box);
        document.body.append(box);
        floating = {box, title, status, progress: download};
        native.on('updateDownloadProgress', value => {
            if (phase !== 'installing' || !Number.isSafeInteger(value?.total) || value.total <= 0
                || !Number.isSafeInteger(value.received) || value.received < (progress?.received ?? 0)
                || value.received > value.total) return;
            progress = value;
            render();
        });
        new MutationObserver(syncDom).observe(document.body, {
            childList: true, subtree: true, attributes: true, attributeFilter: ['open'],
        });
        new MutationObserver(render).observe(document.documentElement, {attributes: true, attributeFilter: ['lang']});
        document.addEventListener('visibilitychange', tryBackground);
        bindSnapshot('getGmodPid', 'gmodUpdatePid', value => {
            running = Boolean(value);
            gameStateChanged();
        }, undefined);
        bindSnapshot('isHubWindowVisible', 'hubWindowVisible', value => { visible = value === true; }, false);
        native.on('gmodLaunchState', state => {
            launching = state != null;
            gameStateChanged();
            render();
            tryBackground();
        });
        window.addEventListener('focus', () => {
            if (retryAfterGameRevision === gameRevision) gameStateChanged();
        });
        native.invoke('updateCurrentVersion').then(value => {
            if (typeof value === 'string') version = value;
            render();
        }).catch(() => {});
        native.invoke('updateGetMode').then(value => {
            if (!modes.includes(value)) throw new Error('Invalid update mode.');
            mode = value;
            render();
            tryBackground();
        }).catch(() => {
            modeError = 'loadError';
            render();
        });
        syncDom();
    }

    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start, {once: true});
    else start();
})();
