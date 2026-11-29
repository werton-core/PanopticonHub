(function () {
  'use strict';
  var copy = {
    ru: {
      menuTitle: 'Меню запуска',
      launchBlock: 'Запуск',
      launchName: 'Способ запуска',
      launchDesc: 'Через Steam — стабильнее. Напрямую — быстрее, но нужна ветка x86-64.',
      steam: 'Через Steam',
      direct: 'Напрямую (gmod.exe x64)',
      shortcut: 'Добавить ярлык на рабочий стол',
      updates: 'Проверить наличие обновлений',
      settings: 'Настройка запуска',
      close: 'Закрыть',
      closeTitle: 'Закрыть Garry’s Mod?',
      closeText: 'Игра будет закрыта, настройки и оформление сохранятся.',
      cancel: 'Отмена',
      save: 'Сохранить',
      recommended: 'Рекомендовано',
      betaTitle: 'Если бета-версия не установлена',
      betaText: 'Steam → Библиотека → Garry’s Mod → Свойства → Версии и бета-версии → выбрать x86-64. Затем дождитесь окончания загрузки и проверьте каталог bin/win64.',
      betaOpen: 'Открыть бета-версии в Steam',
      timeoutTitle: 'Игра не запустилась',
      timeoutText: 'Garry’s Mod не открыл окно в течение 60 секунд. Попробуйте изменить способ запуска.',
      timeoutAction: 'Открыть настройки запуска',
      later: 'Позже',
      phaseCheckingSteam: 'Проверяем Steam',
      phaseCheckingContent: 'Проверяем Workshop',
      phasePreparingFiles: 'Готовим файлы',
      phaseStartingSteam: 'Передаём запуск в Steam',
      phaseWaitingGame: 'Ждём окно игры'
    },
    en: {
      menuTitle: 'Launch menu',
      launchBlock: 'Launch',
      launchName: 'Launch mode',
      launchDesc: 'Through Steam is more reliable. Direct is faster but needs the x86-64 beta.',
      steam: 'Through Steam',
      direct: 'Direct (gmod.exe x64)',
      shortcut: 'Add desktop shortcut',
      updates: 'Check for updates',
      settings: 'Launch settings',
      close: 'Close',
      closeTitle: 'Close Garry’s Mod?',
      closeText: 'The game will be closed, settings and appearance are preserved.',
      cancel: 'Cancel',
      save: 'Save',
      recommended: 'Recommended',
      betaTitle: 'If the beta is not installed',
      betaText: 'Steam → Library → Garry’s Mod → Properties → Betas → select x86-64. Wait for the download to finish and check the bin/win64 folder.',
      betaOpen: 'Open betas in Steam',
      timeoutTitle: 'The game did not start',
      timeoutText: 'Garry’s Mod did not open a window within 60 seconds. Try changing the launch mode.',
      timeoutAction: 'Open launch settings',
      later: 'Later',
      phaseCheckingSteam: 'Checking Steam',
      phaseCheckingContent: 'Checking Workshop',
      phasePreparingFiles: 'Preparing files',
      phaseStartingSteam: 'Handing off to Steam',
      phaseWaitingGame: 'Waiting for the game window'
    },
    fr: {
      menuTitle: 'Menu de lancement',
      launchBlock: 'Lancement',
      launchName: 'Mode de lancement',
      launchDesc: 'Via Steam est plus fiable. Direct est plus rapide mais nécessite la bêta x86-64.',
      steam: 'Via Steam',
      direct: 'Direct (gmod.exe x64)',
      shortcut: 'Ajouter un raccourci sur le bureau',
      updates: 'Vérifier les mises à jour',
      settings: 'Paramètres de lancement',
      close: 'Fermer',
      closeTitle: 'Fermer Garry’s Mod ?',
      closeText: 'Le jeu sera fermé, les paramètres et l’apparence seront conservés.',
      cancel: 'Annuler',
      save: 'Enregistrer',
      recommended: 'Recommandé',
      betaTitle: 'Si la bêta n’est pas installée',
      betaText: 'Steam → Bibliothèque → Garry’s Mod → Propriétés → Bêtas → choisissez x86-64. Attendez la fin du téléchargement et vérifiez le dossier bin/win64.',
      betaOpen: 'Ouvrir les bêtas dans Steam',
      timeoutTitle: 'Le jeu ne démarre pas',
      timeoutText: 'Garry’s Mod n’a pas ouvert de fenêtre en 60 secondes. Essayez de changer le mode de lancement.',
      timeoutAction: 'Ouvrir les paramètres de lancement',
      later: 'Plus tard',
      phaseCheckingSteam: 'Vérification de Steam',
      phaseCheckingContent: 'Vérification du Workshop',
      phasePreparingFiles: 'Préparation des fichiers',
      phaseStartingSteam: 'Transfert à Steam',
      phaseWaitingGame: 'Attente de la fenêtre du jeu'
    }
  };
  var icons = {
    menu: '<svg viewBox="0 0 24 24" width="26" height="26" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true"><path d="M4 7h16M4 12h16M4 17h16"/></svg>',
    x: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18M6 6l12 12"/></svg>',
    shortcut: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><rect x="3" y="5" width="18" height="14" rx="2"/><path d="M12 12v4M10 14h4"/></svg>',
    updates: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M21 12a9 9 0 1 1-2.64-6.36"/><path d="M21 3v6h-6"/></svg>',
    settings: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4 7h10M18 7h2M4 12h2M10 12h10M4 17h10M18 17h2"/><circle cx="16" cy="7" r="2"/><circle cx="8" cy="12" r="2"/><circle cx="16" cy="17" r="2"/></svg>',
    arrow: '<svg class="ico pt-mi-arrow" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m9 6 6 6-6 6"/></svg>',
    info: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/></svg>',
    rocket: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M4.5 16.5c-1.5 1.26-2 5-2 5s3.74-.5 5-2c.71-.84.7-2.13-.09-2.91a2.18 2.18 0 0 0-2.91-.09z"/><path d="m12 15-3-3a22 22 0 0 1 2-3.95A12.88 12.88 0 0 1 22 2c0 2.72-.78 7.5-6 11a22.35 22.35 0 0 1-4 2z"/><path d="M9 12H4s.55-3.03 2-4c1.62-1.08 5 0 5 0"/><path d="M12 15v5s3.03-.55 4-2c1.08-1.62 0-5 0-5"/></svg>',
    plus: '<svg class="ico" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14M12 5v14"/></svg>'
  };
  var lang = 'ru';
  var mode = 'steam';
  var wrap = null;
  var menuButton = null;
  var overlay = null;
  var running = false;
  var closing = null;
  var currentPhase = null;

  function t(key) {
    return (copy[lang] || copy.en)[key] || copy.en[key] || key;
  }

  function make(tag, className, text) {
    var node = document.createElement(tag);
    if (className) node.className = className;
    if (text !== undefined) node.textContent = text;
    return node;
  }

  function button(label, primary) {
    var node = make('button', primary ? 'st-btn st-btn--gold' : 'st-btn st-btn--secondary', label);
    node.type = 'button';
    return node;
  }

  function closeDialog() {
    var dim = document.querySelector('.pt-dim');
    if (!dim) return;
    if (dim === closing) return;
    closing = dim;
    dim.classList.add('pt-closing');
    var box = dim.querySelector('.pt-dialog');
    var done = function () {
      if (dim.parentNode) dim.parentNode.removeChild(dim);
      if (closing === dim) closing = null;
    };
    if (box) {
      box.addEventListener('animationend', done, { once: true });
      setTimeout(done, 220);
    } else done();
  }

  function dialog(title, body, actions, wide) {
    closeDialog();
    var dim = make('div', 'pt-dim');
    var box = make('div', wide ? 'pt-dialog pt-dialog--wide' : 'pt-dialog');
    box.setAttribute('role', 'dialog');
    box.setAttribute('aria-modal', 'true');
    box.setAttribute('aria-label', title);
    var head = make('div', 'pt-dialog__head');
    head.appendChild(make('div', 'pt-dialog__title', title));
    var x = make('button', 'pt-dialog__x');
    x.type = 'button';
    x.title = t('close');
    x.setAttribute('aria-label', t('close'));
    x.innerHTML = icons.x;
    x.addEventListener('click', closeDialog);
    head.appendChild(x);
    box.appendChild(head);
    var content = make('div', 'pt-dialog__body');
    if (typeof body === 'string') content.textContent = body;
    else content.appendChild(body);
    var footer = make('div', 'pt-dialog__actions');
    var primaryNode = null;
    actions.forEach(function (action) {
      var node = button(action.label, action.primary);
      if (action.primary) primaryNode = node;
      node.addEventListener('click', function () {
        var run = action.onClick;
        closeDialog();
        if (run) setTimeout(run, 140);
      });
      footer.appendChild(node);
    });
    content.appendChild(footer);
    box.appendChild(content);
    dim.appendChild(box);
    dim.addEventListener('click', function (event) {
      if (event.target === dim) closeDialog();
    });
    document.body.appendChild(dim);
    box.tabIndex = -1;
    box.focus({ preventScroll: true });
  }

  function invoke(channel, args) {
    var promise = window.electron.invoke(channel, args);
    promise.catch(function () {});
    return promise;
  }

  function saveMode(value) {
    mode = value === 'direct' ? 'direct' : 'steam';
    window.electron.invoke('setLaunchMode', mode).catch(function () {});
  }

  function block(headIcon, title) {
    var node = make('div', 'pt-block');
    var head = make('div', 'pt-block__head');
    head.innerHTML = headIcon;
    head.appendChild(make('span', null, title));
    node.appendChild(head);
    var body = make('div', 'pt-block__body');
    node.appendChild(body);
    return body;
  }

  function launchSettings() {
    var body = make('div');
    var launch = block(icons.rocket, t('launchBlock'));
    [['steam', true], ['direct', false]].forEach(function (item) {
      var row = make('label', 'pt-row pt-row--choice' + (mode === item[0] ? ' pt-on' : ''));
      var radio = make('input');
      radio.type = 'radio';
      radio.name = 'pt-launch-mode';
      radio.value = item[0];
      radio.checked = mode === item[0];
      var text = make('div', 'pt-row__text');
      var name = make('div', 'pt-row__name', t(item[0]));
      if (item[1]) name.appendChild(make('em', null, t('recommended')));
      text.appendChild(name);
      text.appendChild(make('div', 'pt-row__desc', item[0] === 'steam'
        ? (lang === 'ru' ? 'Запуск через Steam. Если Steam предлагает выбор версии, выберите 64-bit.' : (lang === 'fr' ? 'Lancement via Steam. Si Steam propose un choix de version, sélectionnez 64 bits.' : 'Launch through Steam. If Steam asks which version to run, choose 64-bit.'))
        : (lang === 'ru' ? 'Прямой запуск bin/win64/gmod.exe. Steam должен быть запущен, а ветка x86-64 установлена.' : (lang === 'fr' ? 'Lancement direct de bin/win64/gmod.exe. Steam doit être ouvert et la bêta x86-64 installée.' : 'Direct launch of bin/win64/gmod.exe. Steam must be running and the x86-64 beta installed.'))));
      var dot = make('span', 'pt-radio');
      row.appendChild(radio);
      row.appendChild(text);
      row.appendChild(dot);
      row.addEventListener('click', function () {
        radio.checked = true;
        Array.prototype.forEach.call(launch.querySelectorAll('.pt-row--choice'), function (r) {
          r.classList.toggle('pt-on', r.querySelector('input').checked);
        });
      });
      launch.appendChild(row);
    });
    body.appendChild(launch.parentNode);
    var guide = block(icons.info, t('betaTitle'));
    var g = make('div', 'pt-guide');
    g.appendChild(make('p', null, t('betaText')));
    var open = button(t('betaOpen'));
    open.innerHTML = icons.plus + '<span>' + t('betaOpen') + '</span>';
    open.addEventListener('click', function () {
      invoke('openBetaSettings');
    });
    g.appendChild(open);
    guide.appendChild(g);
    body.appendChild(guide.parentNode);
    dialog(t('settings'), body, [
      { label: t('cancel') },
      {
        label: t('save'),
        primary: true,
        onClick: function () {
          var chosen = body.querySelector('input:checked');
          saveMode(chosen ? chosen.value : 'steam');
        }
      }
    ], true);
  }

  function launchMenu() {
    var body = make('div', 'pt-dialog__menu');
    [
      ['shortcut', function () { invoke('createShortcut', 'Desktop'); }],
      ['updates', function () { invoke('updateCheck'); }],
      ['settings', launchSettings]
    ].forEach(function (item) {
      var node = button('');
      node.innerHTML = icons[item[0]] + '<span>' + t(item[0]) + '</span>' + icons.arrow;
      node.addEventListener('click', function () {
        closeDialog();
        setTimeout(item[1], 140);
      });
      body.appendChild(node);
    });
    dialog(t('menuTitle'), body, [], false);
  }

  function timeoutDialog(message) {
    var body = make('div');
    var detail = message ? String(message).replace(/^LAUNCH_TIMEOUT:\s*/, '') : '';
    body.appendChild(make('p', null, detail || t('timeoutText')));
    dialog(t('timeoutTitle'), body, [
      { label: t('later') },
      { label: t('timeoutAction'), primary: true, onClick: launchSettings }
    ]);
  }

  function closeDialogConfirm() {
    dialog(t('closeTitle'), t('closeText'), [
      { label: t('cancel') },
      {
        label: t('close'),
        primary: true,
        onClick: function () {
          invoke('closeGame', { force: false });
        }
      }
    ]);
  }

  // Хост шлёт служебные фазы как {phase:"launching", detail:<фаза>}: бандл рисует родную
  // панель «Запуск…», а точный этап показываем через data-атрибут на .dlp (переживает ре-рендер React).
  var phaseKey = {
    checkingSteam: 'phaseCheckingSteam',
    checkingContent: 'phaseCheckingContent',
    preparingFiles: 'phasePreparingFiles',
    startingSteam: 'phaseStartingSteam',
    waitingGame: 'phaseWaitingGame'
  };
  function phaseLabel(detail) {
    var key = phaseKey[detail];
    return key ? t(key) : '';
  }
  function applyPhase(detail) {
    document.querySelectorAll('.dlp').forEach(function (panel) {
      var label = phaseLabel(detail);
      if (label) panel.setAttribute('data-pt-phase', label);
      else panel.removeAttribute('data-pt-phase');
    });
  }

  function setRunning(value) {
    running = !!value;
    applyRunning();
  }

  function applyRunning() {
    if (!wrap) return;
    var main = wrap.querySelector('.btn-main');
    wrap.classList.toggle('pt-running', running);
    if (main) {
      if (running) main.setAttribute('data-running', 'true');
      else main.removeAttribute('data-running');
      if (!main.querySelector('.pt-close-hint')) {
        overlay = make('span', 'pt-close-hint', t('close'));
        main.appendChild(overlay);
      }
    }
  }

  function inject(action, holder) {
    wrap = holder;
    menuButton = make('button', 'pt-menu-button');
    menuButton.type = 'button';
    menuButton.title = t('menuTitle');
    menuButton.setAttribute('aria-label', t('menuTitle'));
    menuButton.setAttribute('aria-haspopup', 'dialog');
    menuButton.innerHTML = icons.menu;
    menuButton.addEventListener('click', launchMenu);
    action.appendChild(menuButton);

    wrap.addEventListener('click', function (event) {
      if (!running) return;
      var button = event.target.closest && event.target.closest('.btn-main');
      if (!button || !wrap.contains(button)) return;
      event.preventDefault();
      event.stopImmediatePropagation();
      closeDialogConfirm();
    }, true);
    wrap.addEventListener('mouseover', function (event) {
      var button = event.target.closest && event.target.closest('.btn-main');
      if (!button || !wrap.contains(button) || !running) return;
      if (!button.querySelector('.pt-close-hint')) {
        var hint = make('span', 'pt-close-hint', t('close'));
        button.appendChild(hint);
      }
    });
    applyRunning();
    var observe = new MutationObserver(function () {
      applyRunning();
      if (currentPhase) applyPhase(currentPhase);
    });
    observe.observe(wrap, { childList: true, subtree: true, attributes: true, attributeFilter: ['disabled', 'class'] });
  }

  function watch() {
    var holder = document.querySelector('.action .bm-wrap');
    if (holder && holder.parentNode && !holder.querySelector('.pt-close-hint')) {
      inject(holder.parentNode, holder);
      return true;
    }
    return false;
  }

  function ready() {
    document.addEventListener('keydown', function (event) {
      if (event.key === 'Escape') closeDialog();
    });
    window.electron.on('gmodUpdatePid', function (pid) { setRunning(pid !== null && pid !== undefined); });
    window.electron.on('launchTimeout', function (data) { timeoutDialog(data && data.message); });
    window.electron.on('gmodLaunchState', function (state) {
      currentPhase = state && state.detail ? state.detail : null;
      applyPhase(currentPhase);
    });
    window.electron.invoke('getGmodPid').then(function (pid) { setRunning(pid !== null && pid !== undefined); }).catch(function () {});
    window.electron.invoke('getLaunchMode').then(function (value) { mode = value === 'direct' ? 'direct' : 'steam'; }).catch(function () {});
    window.electron.invoke('store', ['get', 'language']).then(function (value) {
      if (value === 'en' || value === 'fr') lang = value;
      if (menuButton) {
        menuButton.title = t('menuTitle');
        menuButton.setAttribute('aria-label', t('menuTitle'));
      }
      if (overlay) overlay.textContent = t('close');
    }).catch(function () {});
    if (watch()) return;
    var observer = new MutationObserver(function () {
      if (watch()) observer.disconnect();
    });
    observer.observe(document.body, { childList: true, subtree: true });
  }

  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', ready);
  else ready();
}());
