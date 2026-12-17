(function () {
    'use strict';

    const native = window.electron;
    if (!native) return;
    let fullscreen = false;
    let endResize;

    function setWindowMode(isFullscreen, isMaximized) {
        fullscreen = isFullscreen === true;
        const fixed = fullscreen || isMaximized === true;
        if (fixed) endResize?.();
        document.documentElement.classList.toggle('pt-window-fixed-mode', fixed);
    }

    window.__ptSetWindowMode = setWindowMode;
    setWindowMode(...(window.__ptInitialWindowMode || []));

    // Безрамочное окно перекрыто WebView2, поэтому края обслуживают собственные полосы.
    const edges = [
        ['n', 'top: 0; left: 6px; right: 6px; height: 6px; cursor: ns-resize'],
        ['s', 'bottom: 0; left: 6px; right: 6px; height: 6px; cursor: ns-resize'],
        ['w', 'left: 0; top: 6px; bottom: 6px; width: 6px; cursor: ew-resize'],
        ['e', 'right: 0; top: 6px; bottom: 6px; width: 6px; cursor: ew-resize'],
        ['nw', 'top: 3px; left: 3px; width: 12px; height: 12px; cursor: nwse-resize'],
        ['ne', 'top: 3px; right: 3px; width: 12px; height: 12px; cursor: nesw-resize'],
        ['sw', 'bottom: 3px; left: 3px; width: 12px; height: 12px; cursor: nesw-resize'],
        ['se', 'bottom: 3px; right: 3px; width: 12px; height: 12px; cursor: nwse-resize'],
    ];

    function mount() {
        if (document.getElementById('pt-window-edges')) return;
        const host = document.createElement('div');
        host.id = 'pt-window-edges';
        host.setAttribute('aria-hidden', 'true');
        for (const [edge, style] of edges) {
            const handle = document.createElement('div');
            handle.className = 'pt-window-edge no-drag-window';
            handle.dataset.edge = edge;
            handle.style.cssText = 'position: fixed; z-index: 2147483000; ' + style;
            handle.addEventListener('pointerdown', event => {
                if (!event.isPrimary || event.button !== 0 || endResize) return;
                event.preventDefault();
                const pointerId = event.pointerId;
                handle.setPointerCapture(pointerId);
                const startX = event.screenX;
                const startY = event.screenY;
                const horizontal = edge.includes('e') || edge.includes('w');
                const vertical = edge.includes('n') || edge.includes('s');
                let frame = 0;
                let x = 0;
                let y = 0;
                let sentX = 0;
                let sentY = 0;
                function flush() {
                    frame = 0;
                    if (x === sentX && y === sentY) return;
                    sentX = x;
                    sentY = y;
                    native.send('window-control', 'resize-move', x, y);
                }
                function read(pointer) {
                    x = horizontal ? Math.round(pointer.screenX - startX) : 0;
                    y = vertical ? Math.round(pointer.screenY - startY) : 0;
                }
                function update(pointer) {
                    if (pointer.pointerId !== pointerId) return;
                    read(pointer);
                    if (!frame && (x !== sentX || y !== sentY)) frame = requestAnimationFrame(flush);
                }
                const finishEvents = ['pointerup', 'pointercancel', 'lostpointercapture'];
                const blur = () => finish();
                function finish(pointer) {
                    if (pointer && pointer.pointerId !== pointerId) return;
                    endResize = undefined;
                    handle.removeEventListener('pointermove', update);
                    for (const name of finishEvents) handle.removeEventListener(name, finish);
                    window.removeEventListener('blur', blur);
                    if (frame) cancelAnimationFrame(frame);
                    if (pointer?.type === 'pointerup') read(pointer);
                    flush();
                    native.send('window-control', 'resize-end');
                    if (handle.hasPointerCapture(pointerId)) handle.releasePointerCapture(pointerId);
                }
                endResize = finish;
                native.send('window-control', 'resize-start', edge);
                handle.addEventListener('pointermove', update);
                for (const name of finishEvents) handle.addEventListener(name, finish);
                window.addEventListener('blur', blur, {once: true});
            });
            host.append(handle);
        }
        document.body.append(host);
    }

    function modalOpen() {
        return !!document.querySelector('dialog[open], .modal-dim.open, .st-dialog-dim');
    }

    window.addEventListener('keyup', event => {
        if (event.key !== 'F11' || event.defaultPrevented || event.shiftKey || event.altKey || event.ctrlKey || event.metaKey) return;
        event.preventDefault();
        native.send('window-control', 'toggle-fullscreen');
    }, true);

    window.addEventListener('keydown', event => {
        if (event.defaultPrevented || event.altKey || event.ctrlKey || event.metaKey) return;
        if (event.key === 'F11' && !event.shiftKey) event.preventDefault();
        // Esc закрывает полноэкранный режим только когда он не нужен открытому диалогу.
        if (event.key === 'Escape' && fullscreen && !modalOpen()) {
            event.preventDefault();
            if (!event.repeat) native.send('window-control', 'exit-fullscreen');
        }
    }, true);

    if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', mount, {once: true});
    else mount();
})();
