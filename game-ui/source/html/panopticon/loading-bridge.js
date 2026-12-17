(function () {
    'use strict';
    var logo = document.querySelector('.enter-screen__logo');
    if (logo) {
        logo.style.left = '50%';
        logo.style.maxWidth = '90%';
        logo.style.transform = 'translateX(-50%)';
    }
    var russianStatuses = {
        'connecting to server': 'Подключение к серверу…',
        'authenticating with steam': 'Проверка через Steam…',
        'retrieving server info': 'Получение данных сервера…',
        'retrieving string tables': 'Получение таблиц сервера…',
        'sending client info': 'Отправка данных клиента…',
        'client info sent': 'Данные клиента отправлены',
        'waiting for steam workshop to finish': 'Ожидание Steam Workshop…',
        'fetching info about workshop addons': 'Получение списка аддонов…',
        'mounting addons': 'Подключение аддонов…',
        'mounting workshop addons': 'Подключение аддонов из Steam Workshop…',
        'workshop complete': 'Аддоны подключены',
        'loading server cache content': 'Загрузка кэша сервера…',
        'loading the map': 'Загрузка карты…',
        'received all lua files we needed': 'Файлы Lua получены',
        'starting lua': 'Запуск Lua…',
        'lua started': 'Скрипты Lua запущены',
        'fully connected': 'Подключение установлено',
        'ready to play': 'Всё готово к игре'
    };
    var lang = 'ru';
    var tipTitle = '', tipText = '';
    var status = '', hasNativeStatus = false;
    var framePending = false;

    function paint() {
        framePending = false;
        var russian = lang === 'ru';
        var next = { lang: lang, tipTitle: tipTitle, tipText: tipText };
        var queue = status.match(/^(\d+)\/(\d+)(?:\s*\(([^)]+)\))?\s+-\s+(.+?)\s+is downloading[.!]?$/i);
        var workshop = status.match(/\bDownloading\s+'(.+)'\s+via Workshop[.!]?$/i);
        var download = status.match(/^Downloading\s+(.+)$/i);
        var addon = russian && status.match(/^(\d+\/\d+)(?:\s*\([^)]+\))?\s+-\s+(Downloaded!|Downloading Workshop content)\s+'(.+)'(?:\s+\(([^)]+)\))?$/i);
        var lua = russian && status.match(/^Downloaded (\d+) of (\d+) Lua files?$/i);
        var requested = russian && status.match(/^Requesting (\d+) Lua files? from the server[.!]*$/i);

        if (queue) {
            next.label = russian ? 'Загрузка файла' : 'Downloading file';
            next.detail = queue[4].replace(/\\/g, '/');
            var current = Number(queue[1]);
            var total = Number(queue[2]);
            if (Number.isSafeInteger(total) && current >= 1 && current <= total) {
                next.current = current;
                next.total = total;
                // Движок сообщает номер файла в начале передачи.
                next.percent = 100 * (current - 1) / total;
            }
            var filePercent = (queue[3] || '').match(/^(\d+(?:[.,]\d+)?)\s*%$/);
            if (filePercent && Number(filePercent[1].replace(',', '.')) <= 100) {
                next.detail += ' · ' + queue[3];
            }
        } else if (addon) {
            next.label = (addon[2].toLowerCase() === 'downloaded!' ? 'Загружен аддон ' : 'Загрузка аддона ') + addon[1];
            next.detail = addon[3] + (addon[4] ? ' · ' + addon[4] : '');
        } else if (lua) {
            next.label = 'Загрузка файлов Lua';
            next.detail = lua[1] + ' из ' + lua[2];
        } else if (requested) {
            next.label = 'Запрос файлов Lua…';
            next.detail = requested[1];
        } else if (workshop) {
            next.label = russian ? 'Загрузка из Steam Workshop…' : 'Downloading from Steam Workshop…';
            next.detail = workshop[1];
        } else if (download) {
            next.label = russian ? 'Загрузка файла…' : 'Downloading file…';
            next.detail = download[1];
        } else {
            var key = status.replace(/^\d+\/\d+(?:\s*\([^)]+\))?\s+-\s+/, '').replace(/[.!…]+$/, '').toLowerCase();
            var localized = russian && Object.prototype.hasOwnProperty.call(russianStatuses, key) && russianStatuses[key];
            next.label = localized || status || (russian ? 'Подключение к серверу…' : 'Connecting to server…');
        }

        window.STLoadingProgress(next);
    }

    function publish() {
        if (framePending) return;
        framePending = true;
        window.requestAnimationFrame(paint);
    }
    function setStatus(value) {
        var next = String(value || '').trim();
        if (next === status) return;
        status = next;
        publish();
    }

    window.GameDetails = function (name, url, map, maxPlayers, steamId, mode, volume, language, title) {
        // Сведения о сервере могут уточняться уже после получения статуса.
        tipTitle = name || (window.PTHubGameDesign && window.PTHubGameDesign.gameName) || 'Panopticon Hub';
        tipText = [title || mode || "Garry's Mod", map].filter(Boolean).join(' · ');
        if (language) lang = language;
        publish();
    };

    window.STLoadingStatus = function (value) {
        hasNativeStatus = true;
        setStatus(value);
    };

    // Старые версии меню передают статус и имя текущего файла отдельно.
    window.DownloadingFile = function (file) {
        if (!hasNativeStatus && file) setStatus('Downloading ' + file);
    };
    window.SetStatusChanged = function (value) {
        if (!hasNativeStatus) setStatus(value);
    };

    paint();
})();
