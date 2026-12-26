(function () {
    'use strict';

    var profile = window.PanopticonDesign;
    if (!profile || profile.version !== 1) profile = {};
    var root = document.documentElement;
    var isBrowserToolbar = root.hasAttribute('data-pt-browser');
    var mediaDir = './panopticon/design-media/';
    var imageExtensions = ['png', 'jpg', 'jpeg', 'webp', 'gif'];
    var backgroundExtensions = imageExtensions.concat('webm');
    var audioExtensions = ['mp3', 'wav', 'ogg'];
    var menuParts = {
        logo: '.st-menu__logo',
        server: '.server-select',
        reconnect: '.pt-reconnect',
        language: '.pt-language',
        settings: '.side-actions > :first-child',
        support: '.side-actions > :nth-child(2)',
        quit: '.side-actions > :last-child'
    };
    var loadingParts = {
        logo: '.enter-screen__logo',
        tip: '.tip',
        status: '.progress-panel__labels',
        progress: '.progress-panel__track'
    };
    var assets = profile.assets || {};
    var gameName = typeof profile.gameName === 'string' ? profile.gameName.trim() : '';
    var websiteStyle = profile.builtinStyle === 'panopticon';
    var iconColors;

    function fileUrl(file, extensions) {
        var match = typeof file === 'string' && /^[0-9a-f]{64}\.([a-z0-9]+)$/.exec(file);
        return match && extensions.indexOf(match[1]) !== -1 ? mediaDir + file : '';
    }

    function mediaUrl(key, extensions) {
        return fileUrl(assets[key], extensions);
    }

    function luminance(rgb) {
        return rgb.reduce(function (sum, value, channel) {
            var normalized = value / 255;
            var linear = normalized <= 0.04045 ? normalized / 12.92 : Math.pow((normalized + 0.055) / 1.055, 2.4);
            return sum + linear * [0.2126, 0.7152, 0.0722][channel];
        }, 0);
    }

    function readableAccent(rgb, minimum) {
        // Keep the chosen hue and saturation while raising brightness first.
        var peak = Math.max.apply(Math, rgb);
        var vivid = peak ? rgb.map(function (value) { return Math.round(value * 255 / peak); }) : [0, 0, 0];
        function at(amount) {
            return amount <= 1
                ? rgb.map(function (value, index) { return Math.round(value + (vivid[index] - value) * amount); })
                : vivid.map(function (value) { return Math.round(value + (255 - value) * (amount - 1)); });
        }
        if (luminance(rgb) >= minimum) return rgb;
        var low = 0, high = 1;
        if (luminance(vivid) < minimum) { low = 1; high = 2; }
        for (var step = 0; step < 12; step++) {
            var middle = (low + high) / 2;
            if (luminance(at(middle)) < minimum) low = middle;
            else high = middle;
        }
        return at(high);
    }

    if (typeof profile.accent === 'string' && /^#[0-9a-f]{6}$/i.test(profile.accent)) {
        var rgb = profile.accent.slice(1).match(/../g).map(function (pair) { return parseInt(pair, 16); });
        var websiteColors = websiteStyle && profile.accent.toLowerCase() === '#f0504f';
        var text = websiteColors ? [255, 102, 86] : websiteStyle ? readableAccent(rgb, .24) : rgb;
        while (!websiteStyle && luminance(text) < 0.24) {
            text = text.map(function (value) { return Math.round(value + (255 - value) * 0.12); });
        }
        root.style.setProperty('--pt-accent', profile.accent);
        if (websiteColors) root.style.setProperty('--pt-accent-fill', '#d93a41');
        root.style.setProperty('--pt-accent-rgb', rgb.join(', '));
        root.style.setProperty('--pt-accent-text-rgb', text.join(', '));
        root.style.setProperty('--pt-accent-text', 'rgb(' + text.join(', ') + ')');
        var pale = websiteStyle ? readableAccent(text, .3) : text.map(function (value) { return Math.round(value + (255 - value) * 0.29); });
        root.style.setProperty('--pt-accent-pale-rgb', pale.join(', '));
        function shade(level) {
            return 'rgb(' + text.map(function (value) { return Math.round(value * level / 100); }).join(', ') + ')';
        }
        [22, 38, 53, 55].forEach(function (level) {
            root.style.setProperty('--pt-accent-depth-' + level, shade(level));
        });
        iconColors = {
            f2d9a6: shade(100),
            ffeac0: 'rgb(' + pale.join(', ') + ')',
            fff1d5: 'rgb(' + pale.join(', ') + ')',
            ffe4ae: shade(100),
            dcc57b: shade(100),
            '5e441e': shade(38),
            '6f5021': shade(53),
            '120e02': shade(7),
            '201904': shade(13),
            '241b05': shade(15)
        };
        root.style.setProperty('--pt-accent-ink', !websiteColors && luminance(rgb) > 0.179 ? '#000' : '#fff');
        root.classList.add('pt-design-accent');
        if (websiteStyle) root.classList.add('pt-design-panopticon');
    }

    var logoUrl = !isBrowserToolbar && mediaUrl('gameLogo', imageExtensions);
    if (logoUrl) {
        var logo = new Image();
        logo.addEventListener('load', function () {
            root.style.setProperty('--pt-game-logo', 'url("' + logo.src + '")');
            root.classList.add('pt-design-logo');
        }, { once: true });
        logo.src = logoUrl;
    }

    var iconUrl = mediaUrl('gameIcon', imageExtensions.concat('ico'));
    if (iconUrl) {
        var icon = document.createElement('link');
        icon.rel = 'icon';
        icon.href = iconUrl;
        document.head.appendChild(icon);
    }

    function backgroundUrl(key) {
        return mediaUrl(key, backgroundExtensions);
    }

    function backgroundFilter(key) {
        var settings = profile.backgroundFilters && profile.backgroundFilters[key];
        if (!settings) return '';
        function value(value, min, max, fallback) {
            return Number.isFinite(value) && value >= min && value <= max ? value : fallback;
        }
        var hue = value(settings.hue, -180, 180, 0);
        var saturation = value(settings.saturation, 0, 200, 100);
        var brightness = value(settings.brightness, 0, 200, 100);
        if (hue === 0 && saturation === 100 && brightness === 100) return '';
        return 'hue-rotate(' + hue + 'deg) saturate(' + saturation + '%) brightness(' + brightness + '%)';
    }

    var menuFilter = backgroundFilter('gameMenuBackground');
    if (menuFilter) {
        root.classList.add('pt-design-filter-menu');
        root.style.setProperty('--pt-design-menu-filter', menuFilter);
    }
    var loadingFilter = backgroundFilter('gameLoadingBackground');
    if (loadingFilter && document.querySelector('.enter-screen')) {
        root.classList.add('pt-design-filter-loading');
        root.style.setProperty('--pt-design-loading-filter', loadingFilter);
    }
    var vignette = Number(profile.vignette);
    if (Number.isFinite(vignette) && vignette >= 0 && vignette <= 100) {
        root.style.setProperty('--pt-vignette-opacity', String(vignette / 100));
    }
    var chooserFilter = backgroundFilter('gameBrowserBackground');

    function stockChooser(container) {
        var carousel = document.createElement('div');
        carousel.className = 'pt-design-stock-chooser';
        carousel.style.filter = chooserFilter;
        [1, 2, 3].forEach(function (number) {
            var img = document.createElement('img');
            img.alt = '';
            img.src = './panopticon/backdrops/academy-0' + number + '.jpg';
            carousel.appendChild(img);
        });
        container.classList.add('pt-design-backdrop--stock');
        container.appendChild(carousel);
        return carousel;
    }

    function hasBackground(key) {
        return !!backgroundUrl(key) || (key === 'gameBrowserBackground' && !!chooserFilter);
    }

    var gameWindowVisible;

    function mediaVisible() {
        return gameWindowVisible === undefined ? !document.hidden : gameWindowVisible;
    }

    function updateStockCarousel() {
        root.classList.toggle('pt-game-media-paused', !mediaVisible() || profile.animatedBackground === false);
    }
    updateStockCarousel();
    document.addEventListener('visibilitychange', updateStockCarousel);

    window.PTHubGameMediaWake = function (visible, forceWake) {
        if (typeof visible !== 'boolean' || (gameWindowVisible === visible && !(visible && forceWake))) return;
        gameWindowVisible = visible;
        updateStockCarousel();
        document.dispatchEvent(new CustomEvent('pt-game-media-visibility', { detail: visible && !!forceWake }));
    };

    function watchMediaVisibility(onChange) {
        var visible = mediaVisible();
        function visibilityChanged(event) {
            var next = mediaVisible();
            var forcedWake = next && event.type === 'pt-game-media-visibility' && event.detail;
            if (next === visible && !forcedWake) return;
            visible = next;
            onChange(visible, true);
        }
        function wake() {
            if (visible) onChange(true, false);
        }
        document.addEventListener('visibilitychange', visibilityChanged);
        document.addEventListener('pt-game-media-visibility', visibilityChanged);
        window.addEventListener('focus', wake);
        window.addEventListener('pageshow', wake);
        return function () {
            document.removeEventListener('visibilitychange', visibilityChanged);
            document.removeEventListener('pt-game-media-visibility', visibilityChanged);
            window.removeEventListener('focus', wake);
            window.removeEventListener('pageshow', wake);
        };
    }

    function watchLoopVideo(video, canPlay, onFailure) {
        var stopped = false;
        var suspended = false;
        var pending;

        function updatePlayback(refreshFrame) {
            if (stopped) return;
            var visible = mediaVisible();
            if (!visible || !canPlay()) {
                pending = undefined;
                suspended = suspended || refreshFrame || !visible;
                if (!video.paused) video.pause();
                return;
            }
            if (refreshFrame || suspended) {
                suspended = false;
                // CEF can retain the last texture when its window stops presenting frames.
                if (video.readyState >= HTMLMediaElement.HAVE_METADATA && video.currentTime > 0 && !video.seeking) {
                    video.currentTime = video.currentTime;
                }
            }
            if (!video.paused || pending) return;
            var attempt = video.play();
            pending = attempt;
            attempt.then(function () {
                if (pending === attempt) pending = undefined;
            }, function (error) {
                if (pending !== attempt) return;
                pending = undefined;
                if (error.name === 'NotSupportedError') onFailure();
            });
        }

        function retry() { updatePlayback(false); }
        function failed() {
            if (video.error && video.error.code !== MediaError.MEDIA_ERR_ABORTED) onFailure();
        }
        var unwatch = watchMediaVisibility(function (visible, transitioned) {
            if (visible && transitioned && pending) {
                pending = undefined;
                video.pause();
            }
            updatePlayback(visible);
        });
        window.addEventListener('pointerdown', retry);
        video.addEventListener('error', failed);
        retry();
        var stop = function () {
            stopped = true;
            pending = undefined;
            unwatch();
            window.removeEventListener('pointerdown', retry);
            video.removeEventListener('error', failed);
            video.pause();
        };
        stop.updatePlayback = retry;
        return stop;
    }

    function validNumber(value, min, max) {
        return Number.isFinite(value) && value >= min && value <= max;
    }

    function mountLayout(stage, layout, selectors, trackChildren) {
        if (!stage || !layout) return;
        var parts = Object.keys(selectors).flatMap(function (key) {
            var change = layout[key];
            if (!change) return [];
            var x = validNumber(change.x, 0, 100) ? change.x : undefined;
            var y = validNumber(change.y, 0, 100) ? change.y : undefined;
            var sx = validNumber(change.scaleX, .25, 3) ? change.scaleX : 1;
            var sy = validNumber(change.scaleY, .25, 3) ? change.scaleY : 1;
            return x === undefined && y === undefined && sx === 1 && sy === 1
                ? [] : [{ node: null, selector: selectors[key], x: x, y: y, sx: sx, sy: sy }];
        });
        if (!parts.length) return;
        var frame = 0;
        function resetPart(node) {
            node.classList.remove('pt-game-layout-part');
            node.style.removeProperty('--pt-game-layout-transform');
        }
        function reset() {
            parts.forEach(function (part) { if (part.node) resetPart(part.node); });
        }
        function update() {
            frame = 0;
            reset();
            var frameRect = stage.getBoundingClientRect();
            if (!frameRect.width || !frameRect.height || !stage.clientWidth || !stage.clientHeight) return;
            // CEF reports screen pixels here, whereas transform uses the menu's zoomed design units.
            var zoomX = frameRect.width / stage.clientWidth;
            var zoomY = frameRect.height / stage.clientHeight;
            var transforms = parts.map(function (part) {
                if (!part.node) return;
                var rect = part.node.getBoundingClientRect();
                var x = part.x === undefined ? 0
                    : (frameRect.left + frameRect.width * part.x / 100 - rect.left - rect.width / 2) / zoomX;
                var y = part.y === undefined ? 0
                    : (frameRect.top + frameRect.height * part.y / 100 - rect.top - rect.height / 2) / zoomY;
                var original = getComputedStyle(part.node).transform;
                var transform = 'translate(' + x + 'px, ' + y + 'px) ';
                if (original !== 'none') transform += original + ' ';
                return transform + 'scale(' + part.sx + ', ' + part.sy + ')';
            });
            parts.forEach(function (part, index) {
                if (!part.node) return;
                part.node.style.setProperty('--pt-game-layout-transform', transforms[index]);
                part.node.classList.add('pt-game-layout-part');
            });
        }
        var observer = new ResizeObserver(function () {
            if (!frame) frame = requestAnimationFrame(update);
        });
        function bindNodes() {
            var changed = false;
            parts.forEach(function (part) {
                var node = stage.querySelector(part.selector);
                if (node === part.node) return;
                if (part.node) {
                    observer.unobserve(part.node);
                    resetPart(part.node);
                }
                part.node = node;
                if (node) observer.observe(node);
                changed = true;
            });
            if (changed) {
                if (frame) cancelAnimationFrame(frame);
                update();
            }
        }
        bindNodes();
        observer.observe(stage);
        var children;
        if (trackChildren) {
            // Language choices arrive asynchronously, after the menu's main React tree mounts.
            children = new MutationObserver(bindNodes);
            children.observe(stage, { childList: true });
        }
        return function () {
            if (children) children.disconnect();
            observer.disconnect();
            if (frame) cancelAnimationFrame(frame);
            reset();
        };
    }

    function mountDecorations(layer, decorations, canPlay) {
        if (!layer || !Array.isArray(decorations)) return;
        var cleanup = [];
        var videos = [];
        decorations.slice(0, 8).forEach(function (item) {
            if (!item || !validNumber(item.x, 0, 100) || !validNumber(item.y, 0, 100)
                || !validNumber(item.width, 5, 90)) return;
            var url = fileUrl(item.asset, backgroundExtensions);
            if (!url) return;
            var tile = document.createElement('div');
            var isVideo = url.endsWith('.webm');
            var media = document.createElement(isVideo ? 'video' : 'img');
            var playback;
            tile.className = 'pt-game-decoration';
            tile.style.left = item.x + '%';
            tile.style.top = item.y + '%';
            tile.style.width = item.width + '%';
            if (validNumber(item.height, 5, 90)) {
                tile.style.height = item.height + '%';
                tile.classList.add('pt-game-decoration--stretch');
            }
            function remove() {
                if (playback) {
                    playback();
                    playback = undefined;
                    media.removeAttribute('src');
                    media.load();
                }
                tile.remove();
            }
            if (isVideo) {
                media.loop = true;
                media.muted = true;
                media.defaultMuted = true;
                media.playsInline = true;
                media.disablePictureInPicture = true;
            } else {
                media.alt = '';
                media.addEventListener('error', remove, { once: true });
            }
            tile.appendChild(media);
            layer.appendChild(tile);
            media.src = url;
            if (isVideo) {
                playback = watchLoopVideo(media, function () {
                    return profile.animatedBackground !== false && layer.isConnected && !layer.hidden
                        && (!canPlay || canPlay());
                }, remove);
                videos.push(playback.updatePlayback);
            }
            cleanup.push(remove);
        });
        var unmount = function () { cleanup.forEach(function (remove) { remove(); }); };
        unmount.updatePlayback = function () { videos.forEach(function (update) { update(); }); };
        return unmount;
    }

    function mountBackground(container, key, onReady, canPlay) {
        var url = backgroundUrl(key);
        var carousel = key === 'gameBrowserBackground' && chooserFilter && stockChooser(container);

        function removeStock() {
            if (carousel) {
                carousel.remove();
                container.classList.remove('pt-design-backdrop--stock');
            }
        }

        if (!url) return removeStock;

        var isVideo = url.endsWith('.webm');
        var media = document.createElement(isVideo ? 'video' : 'img');
        var disposed = false;
        var ready = false;
        var playback;
        media.className = 'pt-design-backdrop__media';
        var filter = backgroundFilter(key);
        if (filter) media.style.setProperty('--pt-design-media-filter', filter);

        function show() {
            if (disposed || ready) return;
            ready = true;
            container.classList.add('pt-design-backdrop--ready');
            if (onReady) onReady(true);
        }

        function removeCustom() {
            if (disposed) return;
            disposed = true;
            if (isVideo) {
                if (playback) playback();
                media.removeAttribute('src');
                media.load();
            }
            media.remove();
            container.classList.remove('pt-design-backdrop--ready');
        }

        function fallback() {
            if (disposed) return;
            removeCustom();
            if (onReady) onReady(false);
        }

        if (isVideo) {
            media.loop = true;
            media.muted = true;
            media.defaultMuted = true;
            media.playsInline = true;
            media.disablePictureInPicture = true;
            function showDecodedFrame() { if (media.videoWidth) show(); }
            media.addEventListener('loadeddata', showDecodedFrame, { once: true });
            media.addEventListener('playing', showDecodedFrame, { once: true });
        } else {
            media.alt = '';
            media.addEventListener('load', show, { once: true });
            media.addEventListener('error', fallback, { once: true });
        }
        container.appendChild(media);
        media.src = url;
        if (isVideo) playback = watchLoopVideo(media, function () {
            return profile.animatedBackground !== false && (!canPlay || canPlay());
        }, fallback);
        var animatedImage = !isVideo && /\.gif(\?|$)/i.test(url);
        var frozen = false;
        function updatePlayback() {
            if (disposed || !animatedImage || !canPlay) return;
            var playing = canPlay();
            if (!playing && !frozen) {
                if (!media.complete || !media.naturalWidth) return;
                try {
                    var canvas = document.createElement('canvas');
                    canvas.width = media.naturalWidth;
                    canvas.height = media.naturalHeight;
                    canvas.getContext('2d').drawImage(media, 0, 0);
                    frozen = true;
                    media.src = canvas.toDataURL('image/jpeg', 0.86);
                } catch (_) {}
            } else if (playing && frozen) {
                frozen = false;
                media.src = url;
            }
        }
        var unmount = function () {
            removeCustom();
            removeStock();
        };
        if (playback) unmount.updatePlayback = playback.updatePlayback;
        else if (animatedImage) unmount.updatePlayback = updatePlayback;
        return unmount;
    }

    function accentIcon(url) {
        if (!iconColors) return url;
        // Preserve the geometry and opacity of each packaged menu glyph.
        return url.replace(/%23([0-9a-f]{6})\b/gi, function (match, color) {
            var themed = iconColors[color.toLowerCase()];
            return themed ? encodeURIComponent(themed) : match;
        });
    }

    var loadingVolume = profile.gameLoadingVolume;
    if (!Number.isInteger(loadingVolume) || loadingVolume < 0 || loadingVolume > 100) loadingVolume = 30;

    window.PTHubGameDesign = {
        gameName: gameName,
        websiteStyle: websiteStyle,
        animatedBackground: profile.animatedBackground !== false,
        menuMusicUrl: mediaUrl('gameMenuMusic', audioExtensions),
        loadingMusicUrl: mediaUrl('gameLoadingMusic', audioExtensions),
        loadingMusicVolume: loadingVolume / 100,
        hasBackground: hasBackground,
        mountBackground: mountBackground,
        mediaVisible: mediaVisible,
        watchMediaVisibility: watchMediaVisibility,
        watchLoopVideo: watchLoopVideo,
        mountMenuLayout: function (stage) { return mountLayout(stage, profile.gameMenuLayout, menuParts, true); },
        hasMenuDecorations: Array.isArray(profile.gameMenuDecorations) && profile.gameMenuDecorations.length > 0,
        mountMenuDecorations: function (layer) {
            return mountDecorations(layer, profile.gameMenuDecorations, function () {
                return layer.dataset.playing !== 'false';
            });
        },
        accentIcon: accentIcon
    };

    if (gameName) {
        document.title = isBrowserToolbar ? gameName + ' · Browser' : gameName;
    }
    document.addEventListener('DOMContentLoaded', function () {
        document.querySelectorAll('[data-pt-background]').forEach(function (container) {
            mountBackground(container, container.dataset.ptBackground);
        });
        var loadingLogo = document.querySelector('.enter-screen__logo');
        if (gameName && loadingLogo) loadingLogo.alt = gameName;
        var loading = document.querySelector('.enter-screen');
        if (!loading) return;
        mountLayout(loading, profile.gameLoadingLayout, loadingParts);
        if (Array.isArray(profile.gameLoadingDecorations) && profile.gameLoadingDecorations.length) {
            var layer = document.createElement('div');
            layer.className = 'pt-game-decorations';
            layer.setAttribute('aria-hidden', 'true');
            loading.appendChild(layer);
            mountDecorations(layer, profile.gameLoadingDecorations);
        }
    });
}());
