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
//
// A site's NavBar (`.nav-wrapper.nav-hides`) follows the page's own scroll
// the same way wherever its hamburger shows: the whole bar fades, and once
// the page rests partway with no finger down it eases to the nearer end.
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

    // == the page's own scroll ==

    const bars = () => document.querySelectorAll(".nav-wrapper.nav-hides");
    const folded = (bar) => {
        const toggle = bar.querySelector(".nav-toggle");
        return toggle !== null && getComputedStyle(toggle).display !== "none";
    };
    // How far the page can scroll, and where it is without the bounce past either end.
    const pageBottom = () => Math.max(0, document.documentElement.scrollHeight - window.innerHeight);
    const pageTop = () => Math.min(pageBottom(), Math.max(0, window.scrollY));

    let lastPageTop = pageTop();
    let width = window.innerWidth;
    let turnedAt = -Infinity;
    let touching = false;
    let rest = 0;

    const push = (bar, pushed) => {
        const height = bar.offsetHeight;
        offset.set(bar, pushed);
        bar.style.transform = pushed ? `translateY(${-pushed}px)` : "";
        if (pushed) bar.style.setProperty("--header-fade", String(1 - pushed / height));
        else bar.style.removeProperty("--header-fade");
        bar.classList.toggle("nav-away", pushed > height / 2);
    };
    // Stops a bar's ease where it is drawn, and returns how far it is pushed. Under reduced
    // motion the bar has no transform, so its fade tells.
    const hold = (bar) => {
        if (!bar.classList.contains("nav-settling")) return offset.get(bar) || 0;
        const drawn = getComputedStyle(bar);
        const up = -new DOMMatrixReadOnly(drawn.transform).m42;
        const pushed = up || (1 - parseFloat(drawn.opacity)) * bar.offsetHeight;
        bar.classList.remove("nav-settling");
        return pushed;
    };

    const settle = () => {
        if (touching) return;
        for (const bar of bars()) {
            const pushed = offset.get(bar) || 0;
            const height = bar.offsetHeight;
            if (pushed <= 0 || pushed >= height) continue;
            const away = pushed > height / 2 && lastPageTop >= height && !document.querySelector(open);
            bar.classList.add("nav-settling");
            push(bar, away ? height : 0);
        }
    };
    const settleSoon = () => {
        clearTimeout(rest);
        rest = setTimeout(settle, 140);
    };

    // A new width shows every bar whole at once. A phone's toolbars change only the height.
    const turned = () => {
        if (window.innerWidth === width) return;
        width = window.innerWidth;
        turnedAt = performance.now();
        lastPageTop = pageTop();
        for (const bar of bars()) {
            bar.classList.remove("nav-settling");
            push(bar, 0);
        }
    };
    window.addEventListener("resize", turned);

    document.addEventListener(
        "scroll",
        (event) => {
            if (event.target !== document) return;
            turned();
            const top = pageTop();
            // A page that got shorter moved its own end, which is not scrolling up.
            const moved = top - Math.min(lastPageTop, pageBottom());
            lastPageTop = top;
            // The page finds its place again just after a turn.
            if (performance.now() - turnedAt < 300) return;
            settleSoon();
            if (document.querySelector(open)) return;
            for (const bar of bars()) {
                if (!folded(bar)) continue;
                const height = bar.offsetHeight;
                const stays = pageBottom() < height || bar.querySelector(":focus-visible");
                push(bar, stays ? 0 : Math.min(top, height, Math.max(0, hold(bar) + moved)));
            }
        },
        { passive: true },
    );

    document.addEventListener("touchstart", () => (touching = true), { passive: true });
    for (const lifted of ["touchend", "touchcancel"]) {
        document.addEventListener(
            lifted,
            (event) => {
                touching = event.touches.length > 0;
                settleSoon();
            },
            { passive: true },
        );
    }

    // The keyboard's focus brings a bar back at once: a browser scrolls the page to a focused
    // element that is still out of view.
    document.addEventListener("focusin", (event) => {
        const bar = event.target.closest(".nav-wrapper.nav-hides");
        if (!bar || !offset.get(bar) || !event.target.matches(":focus-visible")) return;
        bar.classList.remove("nav-settling");
        push(bar, 0);
    });

    document.addEventListener("transitionend", (event) => {
        if (event.target instanceof Element) event.target.classList.remove("nav-settling");
    });
})();
