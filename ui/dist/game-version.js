(function () {
    'use strict';
    const native = window.electron;
    const tools = window.PTHubLaunchTools;
    if (!native || !tools) return;
    const {element, createDialog, block, button, statusText, choices} = tools.controls;
    const copy = {
        ru: {
            title: 'Версия Garry’s Mod', first: 'Какую версию запускать?',
            intro: 'Изменить выбор можно в меню рядом с кнопкой «Играть».',
            public: 'Стандартная x64', publicHelp: 'Общедоступная версия Steam.',
            estimate: 'Понадобится примерно',
            pinned: 'x86-64 · 10260', pinnedHelp: 'Сборка от 10 декабря 2026 г.',
            toggle: 'Обновлять игру в Hub', locked: 'Сборка 10260 закреплена. Обновления отключены.',
            automatic: 'При запуске Hub использует актуальную версию x64.',
            paused: 'Hub сохранит эту сборку x64. Обновления библиотеки Steam продолжат работать отдельно.',
            stock: 'Hub запустит x64 из библиотеки Steam.',
            path: 'Папка установки', choose: 'Изменить', space: 'Свободно', free: 'На диске с игрой общие файлы занимают место один раз.',
            source: 'Уже есть файлы?', folder: 'Папка', zip: 'ZIP', remove: 'Убрать', sourceHelp: 'Выберите папку с игрой, файлы депо или ZIP. Hub возьмёт только проверенные файлы игры.',
            direct: 'Оставьте Steam открытым. Hub скачает недостающие файлы. Для запуска нажмите «Играть».',
            apply: 'Выбрать', install: 'Подготовить', check: 'Проверить файлы', done: 'Готово',
            success: 'Игра готова', used: 'Дополнительно на диске', reused: 'Общие файлы',
            loading: 'Проверяем Steam…', checking: 'Проверяем файлы', manifest: 'Получаем список файлов Steam',
            waiting: 'Steam обновляет Garry’s Mod. Когда загрузка закончится, Hub проверит версию автоматически.',
            branches: 'Открыть бета-версии в Steam',
            finishing: 'Завершаем установку', downloading: 'Загружаем файлы через Steam',
            repairing: 'Steam загружает недостающие части файлов',
            cancelling: 'Завершаем текущую загрузку Steam перед отменой…', cancelled: 'Установка отменена. Проверенные файлы останутся для продолжения.',
            failure: 'Не удалось подготовить версию. Проверьте Steam и повторите попытку.',
            later: 'Позже', retry: 'Повторить', cancel: 'Отмена', version: 'Версия',
        },
        en: {
            title: 'Garry’s Mod version', first: 'Which version should Hub launch?',
            intro: 'You can change this in the menu next to Play.',
            public: 'Standard x64', publicHelp: 'The public Steam branch.',
            estimate: 'Estimated space required',
            pinned: 'x86-64 · 10260', pinnedHelp: 'Build from December 10, 2026.',
            toggle: 'Update the game in Hub', locked: 'Build 10260 is pinned. Updates are off.',
            automatic: 'Hub uses the latest x64 build at launch.',
            paused: 'Hub keeps this x64 build. Steam library updates are independent.',
            stock: 'Hub will launch x64 from your Steam library.',
            path: 'Install folder', choose: 'Change', space: 'Free', free: 'Shared files use space only once on the same drive as the game.',
            source: 'Already have the files?', folder: 'Folder', zip: 'ZIP', remove: 'Remove', sourceHelp: 'Choose a game folder, depot files or a ZIP. Personal files are skipped.',
            direct: 'Keep Steam open. Hub downloads the missing files. Select Play to start the game.',
            apply: 'Select', install: 'Prepare', check: 'Verify files', done: 'Done',
            success: 'Game ready', used: 'Additional space', reused: 'Shared files',
            loading: 'Checking Steam…', checking: 'Checking files', manifest: 'Getting the Steam file list',
            finishing: 'Finishing installation', downloading: 'Downloading via Steam',
            repairing: 'Downloading missing file parts via Steam',
            cancelling: 'Finishing the current Steam download before cancelling…', cancelled: 'Installation cancelled. Verified files are kept for the next attempt.',
            failure: 'Could not prepare this build. Check Steam and try again.',
            waiting: 'Steam is updating Garry’s Mod. Hub will check the version automatically when the download finishes.',
            branches: 'Open Steam betas',
            later: 'Later', retry: 'Retry', cancel: 'Cancel', version: 'Version',
        },
        fr: {
            title: 'Version de Garry’s Mod', first: 'Quelle version lancer ?',
            intro: 'Vous pourrez la modifier dans le menu à côté de « Jouer ».',
            public: 'x64 standard', publicHelp: 'Version publique de Steam.',
            estimate: 'Espace nécessaire estimé à',
            pinned: 'x86-64 · 10260', pinnedHelp: 'Version du 10 décembre 2026.',
            toggle: 'Mettre à jour le jeu dans le Hub', locked: 'Version 10260 fixe. Mises à jour désactivées.',
            automatic: 'Le Hub utilise la dernière version x64 au lancement.',
            paused: 'Le Hub conserve cette version x64. Les mises à jour de la bibliothèque Steam restent indépendantes.',
            stock: 'Le Hub lancera la version x64 de votre bibliothèque Steam.',
            path: 'Dossier d’installation', choose: 'Modifier', space: 'Libre', free: 'Sur le disque du jeu, les fichiers partagés n’occupent de l’espace qu’une fois.',
            source: 'Vous avez déjà les fichiers ?', folder: 'Dossier', zip: 'ZIP', remove: 'Retirer', sourceHelp: 'Sélectionnez un dossier du jeu, des dépôts ou un ZIP. Les données personnelles sont exclues.',
            direct: 'Gardez Steam ouvert. Le Hub télécharge les fichiers manquants. Cliquez sur « Jouer » pour lancer le jeu.',
            apply: 'Choisir', install: 'Préparer', check: 'Vérifier', done: 'Terminé',
            success: 'Jeu prêt', used: 'Espace supplémentaire', reused: 'Fichiers partagés',
            loading: 'Vérification de Steam…', checking: 'Vérification des fichiers', manifest: 'Récupération des fichiers Steam',
            finishing: 'Fin de l’installation', downloading: 'Téléchargement via Steam',
            repairing: 'Téléchargement des parties manquantes via Steam',
            cancelling: 'Fin du téléchargement Steam en cours avant annulation…', cancelled: 'Installation annulée. Les fichiers vérifiés sont conservés.',
            failure: 'Impossible de préparer le jeu. Vérifiez Steam et réessayez.',
            waiting: 'Steam met Garry’s Mod à jour. Hub vérifiera la version à la fin du téléchargement.',
            branches: 'Ouvrir les versions bêta dans Steam',
            later: 'Plus tard', retry: 'Réessayer', cancel: 'Annuler', version: 'Version',
        },
    };

    const lang = (value = document.documentElement.lang) => value.toLowerCase().split('-')[0];
    const labels = locale => copy[lang(locale)] || copy.en;
    function bytes(n, language) {
        const unit = n >= 1024 ** 3 ? 3 : 2;
        const locale = lang(language);
        const suffix = ({ru: ['МБ', 'ГБ'], fr: ['Mo', 'Go']}[locale] || ['MB', 'GB'])[unit - 2];
        return (n / 1024 ** unit).toLocaleString(locale || 'en', {maximumFractionDigits: unit === 3 ? 2 : 1}) + ' ' + suffix;
    }
    function progressText(event, locale) {
        const text = labels(locale);
        let message = text[event.phase] || text.loading;
        if (event.depot) message += ' · ' + event.depot;
        if (event.batches > 1) message += ' (' + event.batch + '/' + event.batches + ')';
        if (event.total > 0) message += ' · ' + bytes(event.done, locale) + ' / ' + bytes(event.total, locale);
        if (event.elapsed >= 10) message += ' · ' + Math.floor(event.elapsed / 60) + ':' + String(event.elapsed % 60).padStart(2, '0');
        return message;
    }

    let active;
    const folderPicker = async defaultPath => {
        const answer = await native.invoke('openDialog', {defaultPath, properties: ['openDirectory']});
        return !answer?.canceled && answer?.filePaths?.[0];
    };

    function show(state, initial) {
        const text = labels();
        const view = createDialog('pt-game-version', initial ? text.first : text.title, true);
        const {dialog, body, close, status} = view;
        const options = choices(text, text.version, 'pt-version', ['public', 'pinned']);
        const current = state.edition || (state.steamPublic ? 'public' : 'pinned');
        const panel = element('div', 'pt-version-options');
        const auto = element('input');
        auto.type = 'checkbox';
        auto.setAttribute('role', 'switch');
        auto.setAttribute('aria-label', text.toggle);
        const toggle = element('span', 'st-toggle');
        toggle.append(auto, element('span', 'st-toggle__track'), element('span', 'st-toggle__thumb'));
        const update = element('label', 'st-set-row pt-version-auto');
        const mode = element('span');
        const help = element('span', 'st-set-desc');
        mode.append(element('span', 'st-set-name', text.toggle), help);
        update.append(mode, toggle);

        const storage = block(text.path);
        const path = element('div', 'pt-version-path');
        const folder = element('span', 'st-set-name');
        const space = element('span', 'st-set-desc');
        path.append(folder, space);
        const where = element('div', 'st-set-row');
        const change = button(text.choose);
        where.append(path, change);
        const importRow = element('div', 'st-set-row');
        const source = element('span', 'pt-version-path');
        const sourceLabel = element('span', 'st-set-name', text.source);
        source.append(sourceLabel);
        const select = button(text.folder);
        const zip = button(text.zip);
        const clear = button(text.remove);
        const actions = element('div', 'pt-version-import');
        actions.append(select, zip, clear);
        importRow.append(source, actions);
        importRow.title = text.sourceHelp;
        storage.body.append(where, importRow);
        const note = element('p', 'pt-launch-copy');
        const footer = element('footer', 'pt-launch-footer');
        const back = button(initial ? text.later : text.cancel);
        const apply = button(text.apply, true);
        const info = element('div', 'pt-version-info');
        const meter = element('div', 'pt-version-meter');
        meter.setAttribute('role', 'progressbar');
        meter.setAttribute('aria-label', text.install);
        const bar = element('span');
        meter.append(bar);
        meter.hidden = true;
        info.append(status, meter);
        footer.append(info, back, apply);
        if (initial) body.append(element('p', 'pt-launch-copy pt-version-intro', text.intro));
        panel.append(options.section, update, storage.section, note);
        body.append(panel);
        dialog.append(footer);

        const locations = {public: state.locations?.public || state, pinned: state.locations?.pinned || state};
        let directory = locations[current].storage;
        let selected = current, automatic = (state.publicAutoUpdate ?? state.autoUpdate) !== false, sourcePath;
        let busy = false, saved = false, installedRoot;
        let stop = false;
        const managed = () => selected === 'pinned' || !automatic || !state.steamPublic;
        function render() {
            const pinned = selected === 'pinned';
            const local = managed();
            const same = directory === state.storage && state.edition === selected;
            const check = same && state.managed && (pinned || state.autoUpdate === automatic);
            const location = locations[selected];
            const reuse = pinned ? location.pinnedInstalled
                : (directory === (state.locations?.public?.storage || state.storage) && state.publicInstalled) || same && state.managed;
            options.inputs.forEach(input => {
                input.checked = input.value === selected;
                input.disabled = busy || saved;
            });
            auto.disabled = pinned || busy || saved;
            auto.checked = !pinned && automatic;
            help.textContent = pinned ? text.locked : automatic ? text.automatic : text.paused;
            update.classList.toggle('is-locked', pinned);
            storage.section.hidden = !local;
            const parent = directory.replace(/[\\/]+$/, '') + '\\PanopticonHub';
            folder.textContent = installedRoot || (pinned ? parent + '\\GMod-10260' : check ? state.root : parent);
            folder.title = folder.textContent;
            const estimate = !saved && pinned && Number.isFinite(location.estimate)
                ? text.estimate + ' ' + bytes(location.estimate) + '. ' : '';
            const available = Number.isFinite(location.free) ? text.space + ' ' + bytes(location.free) + '. ' : '';
            space.textContent = estimate + available + text.free;
            sourceLabel.textContent = sourcePath || text.source;
            sourceLabel.title = sourcePath || text.sourceHelp;
            select.hidden = zip.hidden = Boolean(sourcePath);
            clear.hidden = !sourcePath;
            note.textContent = local ? text.direct : text.stock;
            change.disabled = select.disabled = zip.disabled = clear.disabled = close.disabled = busy || saved;
            back.textContent = busy || !initial ? text.cancel : text.later;
            apply.textContent = saved ? text.done : busy ? text.install : !local ? text.apply
                : check ? text.check : reuse && !sourcePath ? text.apply : text.install;
            apply.disabled = busy;
            back.disabled = stop;
            back.hidden = saved;
            dialog.setAttribute('aria-busy', String(busy));
        }

        function reset() {
            statusText(status);
            meter.hidden = true;
            render();
        }
        options.inputs.forEach(input => input.addEventListener('change', () => {
            if (input.checked) {
                selected = input.value;
                directory = locations[selected].storage;
                reset();
            }
        }));
        auto.addEventListener('change', () => { automatic = auto.checked; reset(); });
        async function pick(kind) {
            try {
                const chosen = kind === 'zip' ? await native.invoke('pickGameArchive') : await folderPicker(directory);
                if (typeof chosen !== 'string' || !chosen || busy || saved) return;
                if (kind === 'storage') {
                    const edition = selected;
                    const info = await native.invoke('getGameStorage', chosen);
                    if (busy || saved || selected !== edition || !dialog.open) return;
                    locations[edition] = info || {storage: chosen};
                    directory = chosen;
                } else sourcePath = chosen;
                reset();
            } catch (error) {
                statusText(status, error.message || text.failure, true);
            }
        }
        change.addEventListener('click', () => pick('storage'));
        select.addEventListener('click', () => pick('source'));
        zip.addEventListener('click', () => pick('zip'));
        clear.addEventListener('click', () => { sourcePath = undefined; reset(); });

        function progress(event) {
            if (!busy || !event || (stop && event.phase !== 'cancelling')) return;
            statusText(status, progressText(event));
            const limited = event.total > 0 && Number.isFinite(event.done);
            meter.hidden = false;
            meter.classList.toggle('is-running', !limited);
            if (limited) {
                const n = Math.min(1, Math.max(0, event.done / event.total));
                meter.setAttribute('aria-valuenow', Math.round(n * 100));
                bar.style.transform = 'scaleX(' + n + ')';
            } else {
                meter.removeAttribute('aria-valuenow');
                bar.style.removeProperty('transform');
            }
        }
        native.on('gameVersionProgress', progress);
        back.addEventListener('click', async () => {
            if (!busy) { dialog.close(); return; }
            stop = true;
            render();
            progress({phase: 'cancelling'});
            try { await native.invoke('cancelGmodLaunch'); }
            catch (_) { stop = false; render(); }
        });
        apply.addEventListener('click', async () => {
            if (busy) return;
            if (saved) { dialog.close(); return; }
            busy = true;
            render();
            progress({phase: 'loading'});
            try {
                const result = await native.invoke('selectGameVersion', {
                    edition: selected, autoUpdate: selected === 'public' && automatic,
                    storage: directory, source: managed() ? sourcePath || null : null,
                });
                if (!result || result.pending) throw new Error(text.failure);
                saved = true;
                if (!result.summary) { dialog.close(); return; }
                statusText(status, text.success + ' · ' + text.used + ' ' + bytes(result.summary.extra)
                    + ' · ' + text.reused + ' ' + bytes(result.summary.reused));
                installedRoot = result.root;
                locations[selected] = result.locations?.[selected] || {storage: directory, free: result.free};
            } catch (error) {
                statusText(status, error?.message === 'LAUNCH_CANCELLED' ? text.cancelled : (error?.message || text.failure), true);
            } finally {
                busy = stop = false;
                meter.hidden = true;
                render();
                if (saved) { close.disabled = false; apply.focus({preventScroll: true}); }
                else apply.textContent = text.retry;
            }
        });
        render();
        view.show();
        return new Promise(resolve => {
            dialog.addEventListener('close', () => {
                native.removeListener('gameVersionProgress', progress);
                resolve(saved);
            }, {once: true});
        });
    }

    function retryAfterSteam(error) {
        const text = labels();
        const view = createDialog('pt-version-error', text.title);
        if (!view) return false;
        const retry = button(text.retry, true);
        const betas = button(text.branches);
        view.body.append(view.status, betas, retry);
        view.show();
        return new Promise(resolve => {
            let timer;
            const deadline = Date.now() + 30 * 60 * 1000;
            const display = cause => {
                const message = cause?.message || text.failure;
                const waiting = message.startsWith('STEAM_UPDATE_PENDING:') && Date.now() < deadline;
                statusText(view.status, waiting ? text.waiting : message.replace(/^STEAM_[A-Z_]+:\s*/, ''), !waiting);
                betas.hidden = !message.startsWith('STEAM_BRANCH_UNSUPPORTED:');
                if (waiting) timer = setTimeout(check, 2500);
            };
            const check = async () => {
                clearTimeout(timer);
                if (!view.dialog.open || retry.disabled) return;
                retry.disabled = true;
                try {
                    const state = await native.invoke('getGameVersion');
                    if (view.dialog.open) {
                        resolve(state);
                        view.dialog.close();
                    }
                } catch (cause) {
                    if (view.dialog.open) display(cause);
                } finally { retry.disabled = false; }
            };
            betas.addEventListener('click', () => native.invoke('openBetaSettings').catch(display));
            retry.addEventListener('click', check);
            view.dialog.addEventListener('close', () => { clearTimeout(timer); resolve(false); }, {once: true});
            display(error);
        });
    }

    async function open(force, play) {
        if (active) return active;
        active = (async () => {
            const consent = await native.invoke('store', 'get', 'legalConsent');
            if (!consent?.acceptedAt) return;
            let state;
            try { state = await native.invoke('getGameVersion'); }
            catch (error) {
                if (!force && !play && !/^STEAM_(UPDATE_PENDING|BRANCH_UNSUPPORTED):/.test(error?.message)) return;
                state = await retryAfterSteam(error);
                if (!state) return false;
            }
            if (!state || (!force && !state.pending)) return true;
            return show(state, !force);
        })().finally(() => { active = undefined; });
        return active;
    }

    window.panopticonSelectVersion = () => open(true, false);
    window.panopticonVersionReady = play => open(false, play);
    window.panopticonVersionProgress = progressText;
})();
