(function () {
  'use strict';

  var service = '/game-region';
  var descriptions = {
    'Регион': {
      help: 'Выбирает вкладку по умолчанию при первом открытии списка серверов после запуска Garry’s Mod. В игре регион можно переключить.',
      loadError: 'Не удалось прочитать сохранённый регион.',
      error: 'Не удалось сохранить регион.',
    },
    'Region': {
      help: 'Sets the default server tab the first time you open the list after starting Garry’s Mod. You can switch regions in the game.',
      loadError: 'Could not read the saved region.',
      error: 'Could not save the region.',
    },
    'Région': {
      help: 'Définit l’onglet affiché à la première ouverture de la liste des serveurs après le lancement de Garry’s Mod. La région reste modifiable en jeu.',
      loadError: 'Impossible de lire la région enregistrée.',
      error: 'Impossible d’enregistrer la région.',
    },
  };
  var viewportSelector = '.modal.m-settings > .modal-body';
  var viewports = new WeakMap();
  var pendingRegionWrite;
  var pendingLoadingWrite;
  var reducedMotion = window.matchMedia('(prefers-reduced-motion: reduce)');
  var dragProperties = ['app-region', '-webkit-app-region'];
  var oldDrag;
  var identitySettings = new WeakMap();

  function connectionToggle(id, text, description) {
    var row = document.createElement('div');
    row.className = 'st-set-row';
    var labels = document.createElement('div');
    var name = document.createElement('div');
    name.className = 'st-set-name';
    name.id = id + '-name';
    name.textContent = text;
    var help = document.createElement('div');
    help.className = 'st-set-desc';
    help.id = id + '-help';
    help.textContent = description;
    labels.append(name, help);
    var toggle = document.createElement('label');
    toggle.className = 'st-toggle';
    var input = document.createElement('input');
    input.id = id;
    input.type = 'checkbox';
    input.disabled = true;
    input.setAttribute('role', 'switch');
    input.setAttribute('aria-labelledby', name.id);
    input.setAttribute('aria-describedby', help.id);
    var track = document.createElement('span'); track.className = 'st-toggle__track';
    var thumb = document.createElement('span'); thumb.className = 'st-toggle__thumb';
    toggle.append(input, track, thumb);
    row.append(labels, toggle);
    var error = document.createElement('p');
    error.className = 'st-set-desc'; error.setAttribute('role', 'status'); error.hidden = true;
    return {row, input, name, help, error};
  }

  function configureLoadingScreen(body) {
    var copy = {
      ru: ['Пропускать экран загрузки', 'Пропускает вступительный экран с логотипом и предупреждением при следующем запуске Garry’s Mod.', 'Не удалось прочитать настройку экрана загрузки.', 'Не удалось сохранить настройку экрана загрузки.'],
      en: ['Skip loading screen', 'Skips the intro with the logo and warning the next time Garry’s Mod starts.', 'Could not read the loading screen setting.', 'Could not save the loading screen setting.'],
      fr: ['Passer l’écran de chargement', 'Passe l’introduction avec le logo et l’avertissement au prochain lancement de Garry’s Mod.', 'Impossible de lire le réglage de l’écran de chargement.', 'Impossible d’enregistrer le réglage de l’écran de chargement.'],
    };
    var {row, input, name, help, error} = connectionToggle('pt-skip-loading-screen', '', '');
    body.append(row, error);
    var saved = false;
    var language;
    var errorIndex;
    function localize() {
      var next = document.documentElement.lang.split('-')[0];
      if (language === next) return;
      language = next;
      var [label, description] = copy[language] || copy.en;
      name.textContent = label;
      help.textContent = description;
      if (errorIndex) showError(errorIndex);
    }
    function showError(index) {
      errorIndex = index;
      error.textContent = (copy[language] || copy.en)[index];
      error.hidden = false;
    }
    localize();
    (async function () {
      try { await pendingLoadingWrite; } catch (_) { /* После ошибки читаем сохранённое значение. */ }
      try {
        saved = await window.electron.invoke('store', 'get', 'skipLoadingScreen') === true;
        input.checked = saved;
        input.disabled = false;
      } catch (_) { showError(2); }
    })();
    input.addEventListener('change', async function () {
      var desired = input.checked;
      input.disabled = true;
      errorIndex = null;
      error.hidden = true;
      var write = window.electron.invoke('store', 'set', 'skipLoadingScreen', desired);
      pendingLoadingWrite = write;
      try { await write; saved = desired; }
      catch (_) { showError(3); }
      finally {
        if (pendingLoadingWrite === write) pendingLoadingWrite = null;
        input.checked = saved;
        input.disabled = false;
      }
    });
    return localize;
  }

  function configureIdentity(viewport) {
    var localize = identitySettings.get(viewport);
    if (localize) { localize(); return; }
    var section = document.createElement('section');
    section.className = 'st-block';
    var header = document.createElement('h3');
    header.className = 'st-block__head';
    header.textContent = 'Подключение';
    var body = document.createElement('div');
    body.className = 'st-block__body';
    var {row, input, error} = connectionToggle('pt-shinri-identity', 'Идентификатор Shinri Hub',
      'Включает совместимость при выборе серверов Shinri Trial. Подключения Panopticon остаются обычными. Меняется до запуска игры.');
    body.append(row, error);
    localize = configureLoadingScreen(body);
    section.append(header, body);
    viewport.append(section);
    var saved = false;
    var writing = false;
    var active = false;
    function disabled() { input.disabled = writing || active; }
    function refreshActive() {
      if (!viewport.isConnected) return;
      window.electron.invoke('getGmodPid').then(function (pid) { active = !!pid; disabled(); }).catch(function () { input.disabled = true; });
    }
    var onPid = function (pid) { active = !!pid; disabled(); };
    var onLaunch = function (state) { if (state) { active = true; disabled(); } else refreshActive(); };
    window.electron.on('gmodUpdatePid', onPid);
    window.electron.on('gmodLaunchState', onLaunch);
    var cleanup = new MutationObserver(function () {
      if (viewport.isConnected) return;
      window.electron.removeListener('gmodUpdatePid', onPid);
      window.electron.removeListener('gmodLaunchState', onLaunch);
      cleanup.disconnect();
    });
    cleanup.observe(document.body, {childList: true, subtree: true});
    window.electron.invoke('store', 'get', 'shinriIdentity').then(function (value) {
      saved = value === true; input.checked = saved; refreshActive();
    }).catch(function () { error.textContent = 'Не удалось прочитать идентификатор Shinri Hub.'; error.hidden = false; });
    input.addEventListener('change', async function () {
      var desired = input.checked;
      writing = true; disabled(); error.hidden = true;
      try { await window.electron.invoke('store', 'set', 'shinriIdentity', desired); saved = desired; }
      catch (_) { error.textContent = 'Измените идентификатор после выхода из игры. Если игра закрыта, проверьте доступ к настройкам.'; error.hidden = false; }
      finally { input.checked = saved; writing = false; refreshActive(); }
    });
    identitySettings.set(viewport, localize);
  }

  var graffitiCopy = {
    ru: {
      title: 'Граффити',
      entertainment: ['Показывать развлекательные граффити', 'Скрывает развлекательные граффити только у вас. Свои граффити видны всегда.'],
      roleplay: ['Показывать ролевые граффити', 'Скрывает ролевые граффити только у вас. Свои граффити видны всегда.'],
      loadError: 'Не удалось прочитать настройки граффити.',
      saveError: 'Не удалось сохранить настройку граффити.',
      running: 'Измените настройки граффити в игровом меню или после выхода из Garry’s Mod.',
      missing: 'Установите Garry’s Mod, чтобы менять настройки граффити.',
    },
    en: {
      title: 'Graffiti',
      entertainment: ['Show entertainment graffiti', 'Hides entertainment graffiti for you only. Your own graffiti stays visible.'],
      roleplay: ['Show roleplay graffiti', 'Hides roleplay graffiti for you only. Your own graffiti stays visible.'],
      loadError: 'Could not read the graffiti settings.',
      saveError: 'Could not save the graffiti setting.',
      running: 'Change the graffiti settings in the game menu or after Garry’s Mod closes.',
      missing: 'Install Garry’s Mod to change the graffiti settings.',
    },
    fr: {
      title: 'Graffitis',
      entertainment: ['Afficher les graffitis de divertissement', 'Masque les graffitis de divertissement pour vous seul. Vos graffitis restent visibles.'],
      roleplay: ['Afficher les graffitis de rôle', 'Masque les graffitis de rôle pour vous seul. Vos graffitis restent visibles.'],
      loadError: 'Impossible de lire les réglages des graffitis.',
      saveError: 'Impossible d’enregistrer le réglage des graffitis.',
      running: 'Modifiez les réglages des graffitis dans le menu du jeu ou après la fermeture de Garry’s Mod.',
      missing: 'Installez Garry’s Mod pour modifier les réglages des graffitis.',
    },
  };
  var graffitiSettings = new WeakMap();

  function graffitiError(message) {
    if (!message) return 'saveError';
    if (message.indexOf('GRAFFITI_GAME_RUNNING') !== -1) return 'running';
    if (message.indexOf('GRAFFITI_GAME_MISSING') !== -1) return 'missing';
    return 'saveError';
  }

  function configureGraffiti(viewport) {
    var existing = graffitiSettings.get(viewport);
    if (existing) { existing(); return; }
    var section = document.createElement('section');
    section.className = 'st-block';
    var header = document.createElement('h3');
    header.className = 'st-block__head';
    var body = document.createElement('div');
    body.className = 'st-block__body';
    var keys = {
      showEntertainmentGraffiti: connectionToggle('pt-graffiti-entertainment', '', ''),
      showRoleplayGraffiti: connectionToggle('pt-graffiti-roleplay', '', ''),
    };
    var error = document.createElement('p');
    error.className = 'st-set-desc';
    error.setAttribute('role', 'status');
    error.hidden = true;
    for (var key of Object.keys(keys)) body.append(keys[key].row);
    body.append(error);
    section.append(header, body);
    viewport.append(section);

    var language;
    var errorKey;
    var saved = {showEntertainmentGraffiti: true, showRoleplayGraffiti: true};
    function text() { return graffitiCopy[language] || graffitiCopy.en; }
    function showError(name) {
      errorKey = name;
      error.textContent = text()[name];
      error.hidden = false;
    }
    function localize() {
      var next = document.documentElement.lang.split('-')[0];
      if (language === next) return;
      language = next;
      var copy = text();
      header.textContent = copy.title;
      keys.showEntertainmentGraffiti.name.textContent = copy.entertainment[0];
      keys.showEntertainmentGraffiti.help.textContent = copy.entertainment[1];
      keys.showRoleplayGraffiti.name.textContent = copy.roleplay[0];
      keys.showRoleplayGraffiti.help.textContent = copy.roleplay[1];
      if (errorKey) showError(errorKey);
    }
    function render() {
      for (var key of Object.keys(keys)) {
        keys[key].input.checked = saved[key] !== false;
        keys[key].input.disabled = false;
      }
    }
    localize();
    window.electron.invoke('getGraffitiSettings').then(function (values) {
      saved = values || saved;
      render();
    }).catch(function (failure) {
      var name = graffitiError(failure && failure.message);
      showError(name === 'saveError' ? 'loadError' : name);
    });
    for (var key of Object.keys(keys)) {
      (function (name, control) {
        control.input.addEventListener('change', async function () {
          var patch = {};
          patch[name] = control.input.checked;
          for (var other of Object.keys(keys)) keys[other].input.disabled = true;
          errorKey = null;
          error.hidden = true;
          try {
            saved = await window.electron.invoke('setGraffitiSettings', patch) || saved;
          } catch (failure) {
            showError(graffitiError(failure && failure.message));
          } finally {
            render();
          }
        });
      })(key, keys[key]);
    }
    graffitiSettings.set(viewport, localize);
  }

  var animationSettings = new WeakMap();
  var animationCopy = {
    ru: ['Интерфейс', 'Анимации интерфейса', 'Отключает анимированный фон Hub и игрового меню. В игре применяется при следующем запуске.', 'Не удалось сохранить настройку анимации.'],
    en: ['Interface', 'Interface animations', 'Turns off the animated Hub and game menu backgrounds. In Garry’s Mod, it applies on the next launch.', 'Could not save the animation setting.'],
    fr: ['Interface', 'Animations de l’interface', 'Désactive le fond animé du Hub et du menu du jeu. Dans Garry’s Mod, le réglage s’applique au prochain lancement.', 'Impossible d’enregistrer le réglage des animations.'],
  };

  function configureAnimations(viewport) {
    var existing = animationSettings.get(viewport);
    if (existing) { existing(); return; }
    var sound = viewport.querySelector('.st-volume')?.closest('.st-block');
    if (!sound) return;
    var section = document.createElement('section');
    section.className = 'st-block';
    var header = document.createElement('h3');
    header.className = 'st-block__head';
    var gear = document.querySelector('.topbar .icon-btn.settings svg');
    if (gear) header.append(gear.cloneNode(true));
    var title = document.createElement('span');
    header.append(title);
    var body = document.createElement('div');
    body.className = 'st-block__body';
    var control = connectionToggle('pt-ui-animations', '', '');
    var native = window.electron;
    var saved = true;
    var language;
    function copy() { return animationCopy[language] || animationCopy.en; }
    function localize() {
      var next = document.documentElement.lang.split('-')[0];
      if (language === next) return;
      language = next;
      var [group, label, description, failure] = copy();
      title.textContent = group;
      control.name.textContent = label;
      control.help.textContent = description;
      control.error.textContent = failure;
    }
    localize();
    body.append(control.row, control.error);
    section.append(header, body);
    sound.after(section);
    animationSettings.set(viewport, localize);
    native.invoke('store', 'get', 'animatedBackground').then(function (value) {
      saved = value !== false;
      control.input.checked = saved;
      control.input.disabled = false;
    }).catch(function () { control.error.hidden = false; });
    control.input.addEventListener('change', async function () {
      var desired = control.input.checked;
      control.error.hidden = true;
      control.input.disabled = true;
      try {
        await native.invoke('store', 'set', 'animatedBackground', desired);
        saved = desired;
      } catch (_) { control.error.hidden = false; }
      finally {
        control.input.checked = saved;
        control.input.disabled = false;
      }
    });
  }

  function syncDrag(viewport) {
    var host = viewport && viewport.closest('.hub.drag-window');
    if (oldDrag && oldDrag.host === host) return;
    if (oldDrag) {
      for (var item of oldDrag.properties) {
        oldDrag.host.style.setProperty(item.name, item.value, item.priority);
      }
      oldDrag = null;
    }
    if (!host) return;
    oldDrag = {
      host: host,
      properties: dragProperties.map(function (name) {
        return {name: name, value: host.style.getPropertyValue(name), priority: host.style.getPropertyPriority(name)};
      }),
    };
    for (var name of dragProperties) host.style.setProperty(name, 'no-drag', 'important');
  }

  function getDelta(event, viewport) {
    if (event.deltaMode === WheelEvent.DOM_DELTA_LINE) return event.deltaY * 20;
    if (event.deltaMode === WheelEvent.DOM_DELTA_PAGE) return event.deltaY * viewport.clientHeight;
    return event.deltaY;
  }

  function configureScroll(viewport) {
    if (viewports.has(viewport)) return;
    viewport.tabIndex = 0;
    viewport.style.outline = 'none';
    viewport.parentElement.style.maxHeight = 'calc(100vh - 60px)';
    viewport.style.overflowY = 'auto';
    viewport.style.overscrollBehaviorY = 'contain';
    viewport.style.scrollBehavior = 'auto';
    for (var name of dragProperties) viewport.style.setProperty(name, 'no-drag');
    if (!viewport.contains(document.activeElement)) viewport.focus({preventScroll: true});

    var end = 0;
    var position = 0;
    var frame = 0;
    var previous = 0;
    function reset() {
      if (frame) cancelAnimationFrame(frame);
      frame = 0;
    }
    viewport.addEventListener('pointerdown', reset);
    viewport.addEventListener('keydown', reset);
    function step(now) {
      if (!viewport.isConnected) {
        frame = 0;
        return;
      }
      var tick = Math.max(0, Math.min(48, now - previous)) / 16.7;
      previous = now;
      end = Math.min(end, Math.max(0, viewport.scrollHeight - viewport.clientHeight));
      var left = end - position;
      if (reducedMotion.matches || Math.abs(left) < 0.5) {
        viewport.scrollTop = end;
        frame = 0;
        return;
      }
      // scrollTop округляется браузером, поэтому дробная позиция хранится отдельно.
      position += left * (1 - Math.pow(0.8, tick));
      viewport.scrollTop = position;
      frame = requestAnimationFrame(step);
    }
    viewports.set(viewport, function (event) {
      var limit = viewport.scrollHeight - viewport.clientHeight;
      if (event.ctrlKey || event.shiftKey || !event.deltaY || limit <= 0) return;
      event.preventDefault();
      var delta = getDelta(event, viewport);
      var from = viewport.scrollTop;
      if (!frame) end = from;
      else {
        // Смена направления отсчитывается от видимого положения, а запас цели ограничен,
        // чтобы прокрутка не улетала далеко после остановки колеса.
        var reach = viewport.clientHeight * 1.5;
        if (delta * (end - from) < 0) end = position = from;
        else end = from + Math.max(-reach, Math.min(reach, end - from));
      }
      end = Math.max(0, Math.min(limit, end + delta));
      if (reducedMotion.matches || end === from) {
        reset();
        viewport.scrollTop = end;
        return;
      }
      if (!frame) {
        previous = performance.now();
        position = from;
        frame = requestAnimationFrame(step);
      }
    });
  }

  function onWheel(event) {
    var viewport = document.querySelector(viewportSelector);
    if (!viewport) return;
    var rect = viewport.getBoundingClientRect();
    if (event.clientX < rect.left || event.clientX >= rect.right ||
        event.clientY < rect.top || event.clientY >= rect.bottom) return;
    if (event.target instanceof Element && event.target.closest('.st-dialog-dim')) return;
    var scroll = viewports.get(viewport);
    if (scroll) scroll(event);
  }

  async function loadRegion(region) {
    var controller = new AbortController();
    var timer = setTimeout(function () { controller.abort(); }, 4000);
    try {
      var response = await fetch(region ? service + '/' + region : service, {
        method: region ? 'POST' : 'GET',
        cache: 'no-store',
        signal: controller.signal,
      });
      if (!response.ok) throw new Error('Region preference is unavailable.');
      var data = await response.json();
      if (data.region !== 'cis' && data.region !== 'eu') throw new Error('Invalid region preference.');
      return data.region;
    } finally {
      clearTimeout(timer);
    }
  }

  window.PTHubGameRegion = {
    descriptions: descriptions,
    async read() {
      try { await pendingRegionWrite; } catch (_) { /* Read the saved value after a failed write. */ }
      return loadRegion();
    },
    async write(value) {
      var write = loadRegion(value);
      pendingRegionWrite = write;
      try { return await write; }
      finally { if (pendingRegionWrite === write) pendingRegionWrite = null; }
    },
  };

  function refresh() {
    var viewport = document.querySelector(viewportSelector);
    syncDrag(viewport);
    if (!viewport) return;
    configureScroll(viewport);
    configureAnimations(viewport);
    configureIdentity(viewport);
    configureGraffiti(viewport);
  }

  function start() {
    var root = document.getElementById('root');
    if (!root) return;
    document.addEventListener('wheel', onWheel, {capture: true, passive: false});
    var observer = new MutationObserver(refresh);
    observer.observe(root, {childList: true, characterData: true, subtree: true});
    observer.observe(document.documentElement, {attributes: true, attributeFilter: ['lang']});
    refresh();
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start, {once: true});
  else start();
})();
