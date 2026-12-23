// Scroll fade for browsers without scroll timelines (Firefox, older Safari):
// sets the --fade-left/--fade-right widths that components.css otherwise
// animates on every .scroll-fade-x and .diagram-scroll, and
// --fade-top/--fade-bottom on every .scroll-fade-y, menu's rows and drawer or
// popout body, following the same keyframes. No fade at the start edge at the
// start, none at the end edge at the end, and none on a box that does not
// overflow. Sideways, the full 1.5rem once the box is 8% in from either end;
// up and down, once it is 1.5rem in. Browsers with scroll timelines return at
// once.
//
// The MutationObserver picks up boxes the SPA router mounts after load.
//
// Inlined in the head, it waits for the document to finish parsing, the
// moment a deferred script would run. It guards itself so a second load does
// nothing.
(() => {
    if (CSS.supports("animation-timeline: scroll()") || window.__oranguiScrollFade) return;
    window.__oranguiScrollFade = true;

    const SIDEWAYS = ".scroll-fade-x, .diagram-scroll";
    const BOXES = `${SIDEWAYS}, .scroll-fade-y, .menu-rows, .bottom-sheet > .sheet-content, :is(.bottom-sheet, .popout) .panel-body`;
    const RAMP = 0.08;

    const update = (el) => {
        const vertical = !el.matches(SIDEWAYS);
        const range = vertical
            ? el.scrollHeight - el.clientHeight
            : el.scrollWidth - el.clientWidth;
        let start = 0;
        let end = 0;
        if (range > 0 && vertical) {
            const edge = 1.5 * parseFloat(getComputedStyle(document.documentElement).fontSize);
            start = Math.min(el.scrollTop / edge, 1);
            end = Math.min((range - el.scrollTop) / edge, 1);
        } else if (range > 0) {
            const progress = el.scrollLeft / range;
            start = Math.min(progress / RAMP, 1);
            end = Math.min((1 - progress) / RAMP, 1);
        }
        el.style.setProperty(vertical ? "--fade-top" : "--fade-left", `${start * 1.5}rem`);
        el.style.setProperty(vertical ? "--fade-bottom" : "--fade-right", `${end * 1.5}rem`);
    };

    const start = () => {
        // Watched element to its box: a box, or the content inside one.
        const boxOf = new WeakMap();
        const resize = new ResizeObserver((entries) => {
            for (const entry of entries) update(boxOf.get(entry.target));
        });

        const seen = new WeakSet();
        const scan = () => {
            for (const el of document.querySelectorAll(BOXES)) {
                if (seen.has(el)) continue;
                seen.add(el);
                el.addEventListener("scroll", () => update(el), { passive: true });
                boxOf.set(el, el);
                resize.observe(el);
                // The box's content can widen it without resizing the box.
                const content = el.firstElementChild;
                if (content) {
                    boxOf.set(content, el);
                    resize.observe(content);
                }
                update(el);
            }
        };

        scan();
        new MutationObserver(scan).observe(document.body, {
            childList: true,
            subtree: true,
        });
    };

    if (document.readyState === "loading") {
        addEventListener("DOMContentLoaded", start, { once: true });
    } else {
        start();
    }
})();
