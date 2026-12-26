// The app header follows the scroll: scrolling a screen's content down
// slides its header up, point for point, its contents fading into the bar's
// background as it goes until it is gone, and any scroll up brings it back
// the same way. At the top of the content it is always fully shown, and it
// stays shown on content too short to scroll it all the way away. The
// header is a `.header-hides` child of a `.screen`, over the screen's
// `.screen-content`; the part of it that pads the status bar's inset stays
// over the strip. While a drawer or a dialog is open the header holds where it
// is. One listener, in the capture phase since scroll events do not bubble,
// serves every screen. It guards itself so a second load does nothing.
(() => {
    if (window.__oranguiHeaderHide) return;
    window.__oranguiHeaderHide = true;

    // The last scroll position seen per scroll area, and how far each header is
    // pushed up, in pixels.
    const lastTop = new WeakMap();
    const offset = new WeakMap();
    const open = ".bottom-sheet.show, .alert-dialog[data-state='open']";

    document.addEventListener(
        "scroll",
        (event) => {
            const area = event.target;
            if (!(area instanceof Element) || !area.classList.contains("screen-content")) return;
            const header = area.parentElement && area.parentElement.querySelector(":scope > .header-hides");
            if (!header) return;
            const top = Math.max(0, area.scrollTop);
            const previous = lastTop.has(area) ? lastTop.get(area) : top;
            lastTop.set(area, top);
            if (document.querySelector(open)) return;

            const bottom = area.scrollHeight - area.clientHeight;
            // The bounce past the bottom edge, and its spring back, are not
            // scrolling: at the bottom the header may only go, never come back.
            if (top > bottom || previous > bottom) return;
            if (top < previous && top >= bottom - 2) return;

            const height = header.offsetHeight - (parseFloat(getComputedStyle(header).paddingTop) || 0);
            let pushed = (offset.get(header) || 0) + (top - previous);
            // Content too short to scroll the whole header away keeps it
            // shown, so its end never parks the header half under the
            // status bar.
            pushed = top <= 0 || bottom < height ? 0 : Math.min(height, Math.max(0, pushed));
            offset.set(header, pushed);
            header.style.transform = pushed ? `translateY(${-pushed}px)` : "";
            header.style.setProperty("--header-fade", String(1 - pushed / height));
            header.parentElement.classList.toggle("header-collapsed", pushed >= height);
        },
        { capture: true, passive: true },
    );

    // A header whose content sits at the top is fully shown: a header kept
    // across screens that slid away on a scrolled one would otherwise arrive
    // on the next already gone. A header at rest is left alone, so a change to
    // the page writes no style.
    new MutationObserver(() => {
        for (const header of document.querySelectorAll(".screen > .header-hides")) {
            const area = header.parentElement.querySelector(":scope > .screen-content");
            if (area && area.scrollTop > 0) continue;
            if (!offset.has(header) && !header.style.transform) continue;
            if (area) lastTop.delete(area);
            offset.delete(header);
            header.style.transform = "";
            header.style.removeProperty("--header-fade");
            header.parentElement.classList.remove("header-collapsed");
        }
    }).observe(document.documentElement, { childList: true, subtree: true });
})();
