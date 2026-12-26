(function () {
    'use strict';

    var directory = {
        project: 'panopticon', region: 'cis', category: 'lobby',
        categories: ['lobby', 'fast_game', 'game', 'recent', 'favorite'], status: 'ready'
    };
    window.PTHubProjectState = function (next) {
        directory = next;
        window.dispatchEvent(new Event('pt-directory-change'));
    };
    window.PTHubScanTimedOut = function () {
        if (directory.status === 'loading') {
            window.PTHubProjectState({...directory, status: 'unavailable'});
        }
    };

    window.PTHubUseDirectory = function (React) {
        var state = React.useState(directory);
        React.useEffect(function () {
            function update() { state[1](directory); }
            window.addEventListener('pt-directory-change', update);
            update();
            var refresh = setInterval(function () {
                if (!document.hidden && directory.project === 'shinri' && directory.status !== 'loading'
                    && directory.category !== 'favorite' && directory.category !== 'recent'
                    && window.PTHubRefresh) window.PTHubRefresh(true);
            }, 30000);
            return function () {
                clearInterval(refresh);
                window.removeEventListener('pt-directory-change', update);
                if (window.PTHubCancelScan) window.PTHubCancelScan();
            };
        }, []);
        return state[0];
    };

    function select(project, region, category) {
        var categoryMap = { fast_game: 'game', game: 'story' };
        if (project === 'shinri') category = categoryMap[category] || category;
        if (window.lua) window.lua.Run('stMenu.SelectDirectory(%s, %s, %s)', project, region, category);
    }

    window.PTHubSelectCategory = function (category) {
        select(directory.project, directory.region, category);
    };

    window.PTHubServerFilters = function (props) {
        var React = props.react;
        var state = props.directory;
        function group(label, field, options) {
            return React.createElement('div', { className: 'pt-directory__group', role: 'group', 'aria-label': label },
                options.map(function ([value, text]) {
                    return React.createElement('button', {
                        key: value, type: 'button', 'aria-pressed': state[field] === value,
                        onClick: function () {
                            select(field === 'project' ? value : state.project,
                                field === 'region' ? value : state.region, state.category);
                        }
                    }, text);
                }));
        }
        return React.createElement('div', { className: 'pt-directory' },
            group('Проект', 'project', [['panopticon', 'Panopticon Trial'], ['shinri', 'Shinri Trial']]),
            group('Регион', 'region', [['cis', 'СНГ'], ['global', 'Global']]));
    };

    function attach(remaining) {
        var bridge = window.lua;
        if (!bridge || typeof bridge.Run !== 'function') {
            if (remaining > 0) setTimeout(function () { attach(remaining - 1); }, 50);
            return;
        }
        var run = bridge.Run;
        bridge.Run = function (command, ...args) {
            if (command === 'gui.OpenURL(%s)') return run.call(bridge, 'stMenu.OpenURL(%s)', ...args);
            if (command === 'RunGameUICommand(%s)' && String(args[0]).toLowerCase() === 'quit') {
                return run.call(bridge, 'stMenu.Quit()');
            }
            return run.call(bridge, command, ...args);
        };
        run.call(bridge, 'include("menu/panopticon_public.lua")');
        if (document.readyState === 'loading') {
            document.addEventListener('DOMContentLoaded', function () { run.call(bridge, 'stMenu.Ready()'); }, { once: true });
        } else run.call(bridge, 'stMenu.Ready()');
    }
    attach(100);

    function keepVoiceSliderKeys(event) {
        if (event.target && event.target.id === 'pt-voice-monitor'
            && /^(Arrow(?:Up|Down|Left|Right)|Home|End|PageUp|PageDown)$/.test(event.key)) {
            event.stopImmediatePropagation();
        }
    }
    window.addEventListener('keydown', keepVoiceSliderKeys, true);
    window.addEventListener('keyup', keepVoiceSliderKeys, true);

    var settingsHoverTimer = 0, settingsHoverSelect = null, settingsHoverId = null;
    window.PTHubSettingsHover = function (select, id) {
        settingsHoverSelect = select;
        settingsHoverId = id;
        if (settingsHoverTimer) window.clearTimeout(settingsHoverTimer);
        settingsHoverTimer = window.setTimeout(function () {
            settingsHoverTimer = 0;
            if (settingsHoverSelect) settingsHoverSelect(settingsHoverId);
        }, 140);
    };

    var smoothScrollSelectors = '.settings-page__list, .settings-page__details, .server-browser__list';
    var smoothScrollState = typeof WeakMap === 'function' ? new WeakMap() : null;
    function smoothScrollContainer(target) {
        var node = target && target.nodeType === 1 ? target : target && target.parentElement;
        while (node && node !== document.body && node !== document.documentElement) {
            if (node.matches && node.matches(smoothScrollSelectors)) return node;
            node = node.parentElement;
        }
        return null;
    }
    function nowMilliseconds() {
        return window.performance && typeof window.performance.now === 'function' ? window.performance.now() : Date.now();
    }
    function smoothScrollNodeState(node) {
        var state = smoothScrollState && smoothScrollState.get(node);
        if (!state) {
            state = { target: node.scrollTop, current: node.scrollTop, written: node.scrollTop,
                running: false, raf: 0, timer: 0, last: 0 };
            if (smoothScrollState) smoothScrollState.set(node, state);
        }
        return state;
    }
    function clampScroll(value, max) {
        return Math.max(0, Math.min(max, value));
    }
    function cancelSmoothFrame(state) {
        if (state.raf) { window.cancelAnimationFrame(state.raf); state.raf = 0; }
        if (state.timer) { window.clearTimeout(state.timer); state.timer = 0; }
    }
    function stopSmoothScroll(node, state) {
        state.running = false;
        cancelSmoothFrame(state);
        state.current = node.scrollTop;
        state.target = node.scrollTop;
        state.written = node.scrollTop;
    }
    function scheduleSmoothFrame(node, state) {
        if (!state.running) return;
        var fired = false;
        function run() {
            if (fired) return;
            fired = true;
            cancelSmoothFrame(state);
            smoothScrollStep(node, state);
        }
        state.raf = window.requestAnimationFrame(run);
        state.timer = window.setTimeout(run, 48);
    }
    function smoothScrollStep(node, state) {
        if (!state.running) return;
        if (!document.documentElement.contains(node)) { state.running = false; cancelSmoothFrame(state); return; }
        var now = nowMilliseconds();
        var elapsed = Math.max(1, Math.min(64, now - state.last));
        state.last = now;
        if (Math.abs(node.scrollTop - state.written) > 4) {
            stopSmoothScroll(node, state);
            return;
        }
        var max = node.scrollHeight - node.clientHeight;
        if (max <= 0) { stopSmoothScroll(node, state); return; }
        state.target = clampScroll(state.target, max);
        var remaining = state.target - state.current;
        if (Math.abs(remaining) < 0.5) {
            state.current = state.target;
            node.scrollTop = state.current;
            state.written = node.scrollTop;
            state.running = false;
            cancelSmoothFrame(state);
            return;
        }
        var factor = 1 - Math.exp(-elapsed / 110);
        state.current += remaining * factor;
        if (Math.abs(state.target - state.current) < 0.3) state.current = state.target;
        node.scrollTop = state.current;
        state.written = node.scrollTop;
        scheduleSmoothFrame(node, state);
    }
    window.addEventListener('wheel', function (event) {
        if (event.defaultPrevented || event.ctrlKey || event.altKey) return;
        if (document.querySelector && document.querySelector('.setting-bind--capturing')) return;
        var node = smoothScrollContainer(event.target);
        if (!node) return;
        var max = node.scrollHeight - node.clientHeight;
        if (max <= 0) return;
        var delta = event.deltaY;
        if (!delta && event.wheelDelta) delta = -event.wheelDelta;
        if (!delta) return;
        if (event.deltaMode === 1) delta *= 38;
        else if (event.deltaMode === 2) delta *= node.clientHeight * 0.85;
        event.preventDefault();
        var state = smoothScrollNodeState(node);
        if (!state.running && Math.abs(node.scrollTop - state.written) > 4) {
            state.current = node.scrollTop;
            state.target = node.scrollTop;
            state.written = node.scrollTop;
        }
        var next = clampScroll(state.target + delta, max);
        if (next === state.target && !state.running && Math.abs(node.scrollTop - next) < 1) return;
        state.target = next;
        if (!state.running) {
            state.running = true;
            state.current = node.scrollTop;
            state.written = node.scrollTop;
            state.last = nowMilliseconds();
            scheduleSmoothFrame(node, state);
        }
    }, { passive: false, capture: true });
    function resetSmoothScroll(target) {
        var bar = target && target.closest ? target.closest('.settings-scrollbar, .server-scrollbar') : null;
        if (!bar || !bar.parentElement) return;
        var list = bar.parentElement.querySelector(smoothScrollSelectors);
        if (!list || !smoothScrollState) return;
        var state = smoothScrollState.get(list);
        if (state) stopSmoothScroll(list, state);
    }
    document.addEventListener('pointerdown', function (event) { resetSmoothScroll(event.target); }, true);

    var settingsListSelector = '.settings-page__list';
    var preparation;
    var preparationPanel;
    var connectionInGame = false, connectionLoading = false;
    function identityLock() { window.PTHubIdentityLocked = connectionInGame || connectionLoading || !!preparation; }
    window.PTHubConnectionPreparation = function (value) {
        preparation = value;
        identityLock();
        if (!preparationPanel && value) {
            preparationPanel = document.createElement('section');
            preparationPanel.id = 'pt-connection-preparation';
            preparationPanel.setAttribute('role', 'status');
            preparationPanel.style.cssText = 'position:fixed;z-index:10000;bottom:48px;left:50%;transform:translateX(-50%);padding:18px 24px;background:#141414;color:#fff;border:1px solid #6c6c6c;font:16px sans-serif;display:flex;align-items:center;gap:24px';
            var label = document.createElement('span');
            label.textContent = 'Подготовка подключения Shinri…';
            var cancel = document.createElement('button');
            cancel.type = 'button';
            cancel.textContent = 'Отменить (Esc)';
            cancel.style.cssText = 'color:inherit;background:transparent;border:1px solid #888;padding:8px 14px;cursor:pointer';
            cancel.addEventListener('click', function () { window.lua.Run('stMenu.CancelConnection()'); });
            preparationPanel.append(label, cancel);
            document.body.append(preparationPanel);
        }
        if (preparationPanel) preparationPanel.style.display = value ? 'flex' : 'none';
    };
    window.addEventListener('keydown', function (event) {
        if (preparation && event.code === 'Escape') {
            event.preventDefault(); event.stopImmediatePropagation();
            window.lua.Run('stMenu.CancelConnection()');
        }
    }, true);
    var unavailableSettings = '[data-setting-id="discord-enabled"], [data-setting-id="admin-monowallhack"]';

    function hideUnavailableSettings(list) {
        list.querySelectorAll(unavailableSettings).forEach(function (row) {
            row.closest('.settings-section').hidden = true;
        });
    }

    window.addEventListener('keydown', function (event) {
        if (event.code !== 'ArrowDown' && event.code !== 'KeyS') return;
        // Closed renderer navigation includes the unavailable final two sections.
        var list = document.querySelector(settingsListSelector);
        if (!list || !list.querySelector('.settings-section[hidden]')
            || !list.querySelector('[data-setting-id="ui-graffiti-roleplay"].setting-row--selected')) return;
        event.preventDefault();
        event.stopImmediatePropagation();
    }, true);

    window.addEventListener('keydown', function (event) {
        if (event.defaultPrevented || event.ctrlKey || event.altKey || event.metaKey) return;
        if (['ArrowDown', 'ArrowUp', 'Home', 'End', 'PageDown', 'PageUp'].indexOf(event.key) < 0) return;
        var list = document.querySelector('.server-browser__list');
        if (!list) return;
        var rows = Array.prototype.slice.call(list.querySelectorAll('.server-row[tabindex="0"]'));
        if (!rows.length) return;
        var current = document.activeElement && document.activeElement.closest
            ? document.activeElement.closest('.server-row') : null;
        var index = rows.indexOf(current);
        var next = index;
        if (event.key === 'ArrowDown') next = index < 0 ? 0 : Math.min(rows.length - 1, index + 1);
        else if (event.key === 'ArrowUp') next = index < 0 ? rows.length - 1 : Math.max(0, index - 1);
        else if (event.key === 'Home') next = 0;
        else if (event.key === 'End') next = rows.length - 1;
        else if (event.key === 'PageDown') next = index < 0 ? 0 : Math.min(rows.length - 1, index + 4);
        else if (event.key === 'PageUp') next = index < 0 ? rows.length - 1 : Math.max(0, index - 4);
        event.preventDefault();
        event.stopImmediatePropagation();
        rows[next].focus();
        rows[next].scrollIntoView({ block: 'nearest' });
    }, true);

    var voiceTestScript = document.createElement('script');
    voiceTestScript.src = './panopticon/voice-test.js';
    document.head.appendChild(voiceTestScript);

    window.addEventListener('DOMContentLoaded', function () {
        var root = document.getElementById('root');
        if (root) {
            new MutationObserver(function (records) {
                for (var record of records) {
                    // Settings children are mounted together; hover/slider mutations are ignored.
                    if (record.target instanceof Element && record.target.matches(settingsListSelector)) {
                        hideUnavailableSettings(record.target);
                        continue;
                    }
                    for (var node of record.addedNodes) {
                        if (!(node instanceof Element)) continue;
                        if (node.matches(settingsListSelector)) hideUnavailableSettings(node);
                        else if (node.matches('.settings-page, .settings-page__content')) {
                            var list = node.querySelector(settingsListSelector);
                            if (list) hideUnavailableSettings(list);
                        }
                    }
                }
            }).observe(root, { childList: true, subtree: true });
        }
        var setLoading = window.SetLoading;
        window.SetLoading = function (loading) {
            connectionLoading = !!loading; identityLock();
            document.body.classList.toggle('pt-loading', !!loading);
            if (setLoading) setLoading(loading);
            if (loading && window.STOpenMenuPage) window.STOpenMenuPage('home');
        };
        var setInGame = window.SetInGame;
        window.SetInGame = function (inGame) {
            connectionInGame = !!inGame; identityLock();
            if (setInGame) setInGame(inGame);
        };
    });

    function startMenuSnow() {
        if (!document.body || window.PTHubMenuSnow) return;
        if (window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches) return;
        var canvas = document.createElement('canvas');
        canvas.className = 'pt-snow';
        canvas.setAttribute('aria-hidden', 'true');
        document.body.appendChild(canvas);
        var ctx = canvas.getContext('2d');
        if (!ctx) { canvas.remove(); return; }
        var STEP = 6, MAX_GROUND = 28, MAX_CAP = 14;
        var width = 0, height = 0, dpr = 1, columns = 0;
        var ground = new Float32Array(0);
        var surfaces = [];
        var flakes = [];
        var raf = 0, last = 0, measureAt = 0, resizeTimer = 0, frameAt = 0;
        var sparkles = [];
        var ripples = [];

        function collectSurfaces() {
            var next = [];
            var previous = new Map();
            for (var i = 0; i < surfaces.length; i++) previous.set(surfaces[i].key, surfaces[i]);
            function add(node, inset) {
                if (!node || !node.isConnected) return;
                var rect = node.getBoundingClientRect();
                if (rect.width < 28 || rect.height < 8 || rect.bottom < 0 || rect.top > height) return;
                var left = Math.max(2, rect.left + inset);
                var right = Math.min(width - 2, rect.right - inset);
                if (right - left < 16) return;
                var key = Math.round(left) + ':' + Math.round(right) + ':' + Math.round(rect.top);
                var old = previous.get(key);
                var taper = Math.min(22, (right - left) * 0.2);
                next.push({key: key, left: left, right: right, top: rect.top, taper: taper,
                    piles: old ? old.piles : new Float32Array(Math.ceil((right - left) / STEP) + 1)});
            }
            var overlay = document.querySelector('.overlay-page, .settings-page');
            if (overlay) {
                add(overlay.querySelector('.server-browser__panel'), 0);
            } else {
                var buttons = document.querySelectorAll('.server-select__button, .play-prompt, .glass-button');
                for (var b = 0; b < buttons.length; b++) add(buttons[b], 4);
            }
            surfaces = next;
        }

        function spawn(flake) {
            flake.x = Math.random() * width;
            flake.y = -6 - Math.random() * 26;
            flake.prevY = flake.y;
            flake.r = 0.7 + Math.random() * 1.4;
            flake.vy = 15 + Math.random() * 24;
            flake.wind = 2 + Math.random() * 6;
            flake.sway = 6 + Math.random() * 14;
            flake.freq = 0.5 + Math.random() * 1.2;
            flake.phase = Math.random() * Math.PI * 2;
            flake.alpha = 0.3 + Math.random() * 0.42;
            return flake;
        }

        function resize() {
            dpr = Math.min(window.devicePixelRatio || 1, 1.25);
            width = Math.max(1, window.innerWidth);
            height = Math.max(1, window.innerHeight);
            canvas.width = Math.round(width * dpr);
            canvas.height = Math.round(height * dpr);
            canvas.style.width = width + 'px';
            canvas.style.height = height + 'px';
            ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
            var nextColumns = Math.max(1, Math.ceil(width / STEP));
            var scaled = new Float32Array(nextColumns);
            for (var i = 0; i < nextColumns; i++) {
                scaled[i] = ground.length ? ground[Math.min(ground.length - 1, Math.floor(i * ground.length / nextColumns))] : 0;
            }
            ground = scaled;
            columns = nextColumns;
            surfaces = [];
            collectSurfaces();
            var target = Math.max(18, Math.min(56, Math.round(width / 28)));
            while (flakes.length < target) flakes.push(spawn({}));
            flakes.length = target;
            measureAt = 0;
        }

        function settleGround(x, mass) {
            var idx = Math.floor(x / STEP);
            if (idx < 0) idx = 0; else if (idx >= columns) idx = columns - 1;
            ground[idx] = Math.min(MAX_GROUND, ground[idx] + mass);
            if (idx > 0) ground[idx - 1] = Math.min(MAX_GROUND, ground[idx - 1] + mass * 0.3);
            if (idx + 1 < columns) ground[idx + 1] = Math.min(MAX_GROUND, ground[idx + 1] + mass * 0.3);
        }

        function settleSurface(surface, x, mass) {
            var edge = Math.min(1, (x - surface.left) / surface.taper, (surface.right - x) / surface.taper);
            if (edge <= 0) return;
            mass *= edge;
            var idx = Math.floor((x - surface.left) / STEP);
            if (idx < 0) idx = 0; else if (idx >= surface.piles.length) idx = surface.piles.length - 1;
            surface.piles[idx] = Math.min(MAX_CAP, surface.piles[idx] + mass);
            if (idx > 0) surface.piles[idx - 1] = Math.min(MAX_CAP, surface.piles[idx - 1] + mass * 0.25);
            if (idx + 1 < surface.piles.length) surface.piles[idx + 1] = Math.min(MAX_CAP, surface.piles[idx + 1] + mass * 0.25);
        }

        function drawGround() {
            ctx.beginPath();
            ctx.moveTo(0, height);
            ctx.lineTo(0, height - ground[0]);
            var px = 0, py = height - ground[0];
            for (var i = 1; i < columns; i++) {
                var x = i * STEP, y = height - ground[i];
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
            var piles = surface.piles;
            var any = false;
            for (var i = 0; i < piles.length; i++) if (piles[i] > 0.15) { any = true; break; }
            if (!any) return;
            var taper = surface.taper;
            function heightAt(x, value) {
                return value * Math.max(0, Math.min(1, (x - surface.left) / taper, (surface.right - x) / taper));
            }
            ctx.beginPath();
            ctx.moveTo(surface.left, surface.top + 1);
            var px = surface.left, py = surface.top - heightAt(surface.left + STEP / 2, piles[0]);
            ctx.lineTo(px, py);
            for (var j = 1; j < piles.length; j++) {
                var x2 = surface.left + j * STEP, y2 = surface.top - heightAt(x2 + STEP / 2, piles[j]);
                ctx.quadraticCurveTo(px, py, (px + x2) / 2, (py + y2) / 2);
                px = x2; py = y2;
            }
            ctx.lineTo(px, py);
            ctx.lineTo(surface.right, surface.top + 1);
            ctx.closePath();
            ctx.fillStyle = 'rgba(240, 246, 255, 0.9)';
            ctx.fill();
        }

        function spawnSparkles(x, y, count, power) {
            for (var i = 0; i < count; i++) {
                var angle = Math.random() * Math.PI * 2;
                var speed = (26 + Math.random() * 85) * (power || 1);
                sparkles.push({
                    x: x, y: y,
                    vx: Math.cos(angle) * speed,
                    vy: Math.sin(angle) * speed - 16,
                    age: 0,
                    life: 0.32 + Math.random() * 36 / 100,
                    size: 1.1 + Math.random() * 1.9
                });
            }
            if (sparkles.length > 320) sparkles.splice(0, sparkles.length - 320);
        }
        function meltSnowAt(x, y, amount, radius) {
            var melted = 0, meltedX = 0, meltedY = 0;
            var reach = radius || 58;
            if (y > height - 230) {
                var from = Math.max(0, Math.floor((x - reach) / STEP));
                var to = Math.min(columns - 1, Math.ceil((x + reach) / STEP));
                for (var i = from; i <= to; i++) {
                    var distance = Math.abs(i * STEP - x);
                    if (distance >= reach) continue;
                    var falloff = 1 - distance / reach;
                    var loss = Math.min(ground[i], amount * falloff * falloff);
                    if (loss > 0) {
                        ground[i] -= loss;
                        melted += loss;
                        meltedX = i * STEP;
                        meltedY = height - ground[i];
                    }
                }
            }
            for (var s = 0; s < surfaces.length; s++) {
                var surface = surfaces[s];
                if (Math.abs(y - surface.top) > 95 || x < surface.left - reach || x > surface.right + reach) continue;
                var fromPile = Math.max(0, Math.floor((x - reach - surface.left) / STEP));
                var toPile = Math.min(surface.piles.length - 1, Math.ceil((x + reach - surface.left) / STEP));
                for (var j = fromPile; j <= toPile; j++) {
                    var px = surface.left + j * STEP;
                    var dx = Math.abs(px - x);
                    if (dx >= reach) continue;
                    var edge = Math.min(1, (px - surface.left) / surface.taper, (surface.right - px) / surface.taper);
                    if (edge <= 0) continue;
                    var fall = 1 - dx / reach;
                    var lost = Math.min(surface.piles[j], amount * fall * fall * edge);
                    if (lost > 0) {
                        surface.piles[j] -= lost;
                        melted += lost;
                        meltedX = px;
                        meltedY = surface.top - surface.piles[j];
                    }
                }
            }
            return melted > 0 ? { x: meltedX, y: meltedY } : null;
        }
        function addRipple(x, y) {
            ripples.push({ x: x, y: y, age: 0, life: 0.62, start: 8, maxRadius: 112 });
            if (ripples.length > 12) ripples.shift();
            spawnSparkles(x, y, 10, 1.35);
            for (var i = 0; i < flakes.length; i++) {
                var flake = flakes[i];
                var dx = flake.x - x, dy = flake.y - y;
                if (dx * dx + dy * dy < 11025) {
                    spawnSparkles(flake.x, flake.y, 4, 1.1);
                    spawn(flake);
                }
            }
            meltSnowAt(x, y, 9, 78);
        }
        function onSnowClick(event) {
            if (event.button !== undefined && event.button !== 0) return;
            addRipple(event.clientX, event.clientY);
        }
        var pointerDownEvent = window.PointerEvent ? 'pointerdown' : 'mousedown';
        window.addEventListener(pointerDownEvent, onSnowClick, { capture: true, passive: true });

        function drawSparkles() {
            for (var i = 0; i < sparkles.length; i++) {
                var sparkle = sparkles[i];
                var k = 1 - sparkle.age / sparkle.life;
                if (k <= 0) continue;
                var radius = sparkle.size * (0.35 + 0.65 * k);
                ctx.globalAlpha = Math.min(1, k * 1.15);
                ctx.fillStyle = '#ffffff';
                ctx.beginPath();
                ctx.arc(sparkle.x, sparkle.y, radius, 0, Math.PI * 2);
                ctx.fill();
                ctx.strokeStyle = 'rgba(222, 240, 255, ' + (k * 0.8) + ')';
                ctx.lineWidth = Math.max(0.5, radius * 0.42);
                var arm = radius * 2.4;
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
            for (var i = 0; i < ripples.length; i++) {
                var ripple = ripples[i];
                var k = Math.min(1, ripple.age / ripple.life);
                var radius = ripple.start + (ripple.maxRadius - ripple.start) * (1 - Math.pow(1 - k, 2));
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
            for (var s = 0; s < surfaces.length; s++) drawSurface(surfaces[s]);
            ctx.fillStyle = '#ffffff';
            for (var f = 0; f < flakes.length; f++) {
                var flake = flakes[f];
                ctx.globalAlpha = flake.alpha;
                ctx.beginPath();
                ctx.arc(flake.x, flake.y, flake.r, 0, Math.PI * 2);
                ctx.fill();
            }
            ctx.globalAlpha = 1;
            drawSparkles();
            drawRipples();
        }

        function snowVisible() {
            var design = window.PTHubGameDesign;
            if (design && typeof design.mediaVisible === 'function') {
                try { return !!design.mediaVisible(); } catch (_) {}
            }
            return !document.hidden;
        }

        function tick(now) {
            raf = 0;
            if (!snowVisible()) return;
            raf = requestAnimationFrame(tick);
            if (now - frameAt < 33) return;
            frameAt = now;
            if (!last) last = now - 33;
            var dt = Math.min(0.08, Math.max(0.001, (now - last) / 1000));
            last = now;
            if (now >= measureAt) { collectSurfaces(); measureAt = now + 400; }
            var t = now / 1000;
            for (var i = 0; i < flakes.length; i++) {
                var flake = flakes[i];
                flake.prevY = flake.y;
                flake.y += flake.vy * dt;
                flake.x += (flake.wind + Math.sin(t * flake.freq + flake.phase) * flake.sway) * dt;
                if (flake.x < -6) flake.x = width + 6;
                else if (flake.x > width + 6) flake.x = -6;
                var landed = false;
                for (var s = 0; s < surfaces.length; s++) {
                    var surface = surfaces[s];
                    if (flake.x < surface.left || flake.x > surface.right) continue;
                    var idx = Math.floor((flake.x - surface.left) / STEP);
                    if (idx < 0) idx = 0; else if (idx >= surface.piles.length) idx = surface.piles.length - 1;
                    var level = surface.top - surface.piles[idx];
                    if (flake.y >= level && flake.prevY < level) {
                        settleSurface(surface, flake.x, 1.3);
                        landed = true;
                        break;
                    }
                }
                if (!landed) {
                    var gidx = Math.floor(flake.x / STEP);
                    if (gidx < 0) gidx = 0; else if (gidx >= columns) gidx = columns - 1;
                    if (flake.y >= height - ground[gidx]) {
                        settleGround(flake.x, 2.2);
                        landed = true;
                    }
                }
                if (landed || flake.y > height + 8) spawn(flake);
            }
            for (var sp = sparkles.length - 1; sp >= 0; sp--) {
                var sparkle = sparkles[sp];
                sparkle.age += dt;
                if (sparkle.age >= sparkle.life) { sparkles.splice(sp, 1); continue; }
                sparkle.vy += 95 * dt;
                sparkle.x += sparkle.vx * dt;
                sparkle.y += sparkle.vy * dt;
                var sparkleDrag = Math.pow(0.22, dt);
                sparkle.vx *= sparkleDrag;
                sparkle.vy *= sparkleDrag;
            }
            for (var rp = ripples.length - 1; rp >= 0; rp--) {
                ripples[rp].age += dt;
                if (ripples[rp].age >= ripples[rp].life) ripples.splice(rp, 1);
            }
            render();
        }

        function start() {
            if (raf || !snowVisible()) return;
            last = 0;
            frameAt = 0;
            raf = requestAnimationFrame(tick);
        }
        function stop() {
            if (raf) cancelAnimationFrame(raf);
            raf = 0;
            last = 0;
            frameAt = 0;
        }

        function onVisibilityChange() {
            if (snowVisible()) start(); else stop();
        }
        document.addEventListener('visibilitychange', onVisibilityChange);
        document.addEventListener('pt-game-media-visibility', onVisibilityChange);
        window.addEventListener('focus', onVisibilityChange);
        window.addEventListener('pageshow', onVisibilityChange);
        window.addEventListener('resize', function () {
            window.clearTimeout(resizeTimer);
            resizeTimer = window.setTimeout(resize, 120);
        });
        resize();
        render();
        start();
        window.PTHubMenuSnow = {refresh: function () { measureAt = 0; }};
    }
    if (document.readyState === 'loading') window.addEventListener('DOMContentLoaded', startMenuSnow, {once: true});
    else startMenuSnow();
})();
