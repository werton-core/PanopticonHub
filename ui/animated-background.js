(function () {
    'use strict';

    const native = window.electron;
    if (!native) return;

    let enabled = true;
    let loaded = false;
    let preferenceReceived = false;
    let visibilityReceived = false;
    let windowVisible = false;
    const pausedByPreference = new WeakSet();

    function applyBackground() {
        if (!loaded) return;
        const art = document.querySelector('.hub .art');
        if (!art) return;
        const selector = art.classList.contains('pt-design-replaced')
            ? '.pt-design-actual-background > video'
            : 'video.art-hero';
        const video = art.querySelector(selector);
        if (!video) return;
        if (!enabled) {
            pausedByPreference.add(video);
            if (!video.paused) video.pause();
        } else if (windowVisible && !document.hidden && pausedByPreference.delete(video) && video.paused) {
            video.play().catch(() => {});
        }
    }

    native.on('animatedBackgroundChanged', value => {
        preferenceReceived = true;
        enabled = value !== false;
        loaded = true;
        applyBackground();
    });

    native.invoke('store', 'get', 'animatedBackground').then(value => {
        if (preferenceReceived) return;
        enabled = value !== false;
        loaded = true;
        applyBackground();
    }).catch(() => { /* Без ответа хоста фон остаётся штатным. */ });

    native.on('hubWindowVisible', value => {
        visibilityReceived = true;
        windowVisible = value === true;
        applyBackground();
    });
    native.invoke('isHubWindowVisible').then(value => {
        if (visibilityReceived) return;
        windowVisible = value === true;
        applyBackground();
    }).catch(() => {});

    // Штатный фон и редактор пресетов сами вызывают play при восстановлении окна.
    document.addEventListener('play', event => {
        const video = event.target;
        if (loaded && !enabled && video.matches?.('.hub .art > video.art-hero, .hub .art .pt-design-actual-background > video')) {
            pausedByPreference.add(video);
            video.pause();
        }
    }, true);
    document.addEventListener('visibilitychange', applyBackground);

    function start() {
        const root = document.getElementById('root');
        if (root) new MutationObserver(applyBackground).observe(root, {childList: true, subtree: true});
        applyBackground();
    }

    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', start, {once: true});
    else start();
})();
