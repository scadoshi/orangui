// The toast stack sits in the bottom-left corner, and rises only when a dock really sits under
// it: a shown .action-dock that the stack's column crosses, at the width and in the spot the
// page puts it now. The stack then clears that dock by the dock's height and one gap, the gap
// between toasts, and keeps clearing any dock above until none is under it. A dock elsewhere on
// the page (the bottom right, the middle, a side column) leaves the stack in its corner.
//
// The lift lands in --toast-dock-clear on the root, which .toast-container adds to its bottom.
// It is worked out before the first frame a toast shows (a mutation is handled before paint),
// then every frame while any toast is up, so a dock that slides, rides the keyboard or comes
// with a sheet is followed.
(() => {
    if (window.__oranguiToastClear) return;
    window.__oranguiToastClear = true;
    const root = document.documentElement;
    let lift = 0;
    let frame = 0;
    const stacks = () => [...document.querySelectorAll('.toast-container:not(.toast-ghost)')];
    // Whether `el` is on top at its middle, looking through the toasts, which sit over everything.
    const onTop = (el) => {
        const box = el.getBoundingClientRect();
        if (box.width <= 0 || box.height <= 0) return false;
        const top = document
            .elementsFromPoint(box.left + box.width / 2, box.top + box.height / 2)
            .find((hit) => !hit.closest('.toast-container'));
        return !top || el.contains(top);
    };
    // A dock's box while it can be seen: laid out, not hidden, and one of its buttons on top, so
    // a dock under an open sheet or dialog counts for nothing.
    const shown = (el) => {
        const box = el.getBoundingClientRect();
        if (box.width <= 0 || box.height <= 0) return null;
        const style = getComputedStyle(el);
        if (style.visibility === 'hidden' || style.opacity === '0') return null;
        const parts = el.children.length ? [...el.children] : [el];
        return parts.some(onTop) ? box : null;
    };
    // How far the stack must rise from its corner so no shown dock sits under it.
    const clearance = (stack) => {
        const box = stack.getBoundingClientRect();
        if (box.width <= 0 || box.height <= 0) return 0;
        const list = stack.querySelector('ol');
        const gap = list ? parseFloat(getComputedStyle(list).rowGap) || 0 : 0;
        // Where the stack's bottom sits with no lift: the corner gap and the keyboard.
        const corner = box.bottom + lift;
        const docks = [...document.querySelectorAll('.action-dock')]
            .map(shown)
            .filter((dock) => dock && dock.left < box.right && dock.right > box.left);
        let rise = 0;
        for (let pass = 0; pass <= docks.length; pass++) {
            const bottom = corner - rise;
            const top = bottom - box.height;
            const under = docks.filter((dock) => dock.top < bottom && dock.bottom > top);
            if (!under.length) break;
            rise = Math.max(...under.map((dock) => corner - dock.top + gap));
        }
        return rise;
    };
    const update = () => {
        const items = stacks().filter((stack) => stack.querySelector('li [role="alertdialog"]'));
        const next = items.length ? Math.max(...items.map(clearance)) : 0;
        if (Math.abs(next - lift) > 0.5) {
            lift = next;
            root.style.setProperty('--toast-dock-clear', `${Math.round(lift)}px`);
        }
        return items.length > 0;
    };
    const tick = () => {
        frame = update() ? requestAnimationFrame(tick) : 0;
    };
    const watch = () => {
        update();
        if (!frame) frame = requestAnimationFrame(tick);
    };
    new MutationObserver((records) => {
        if (records.some((r) => r.addedNodes.length && r.target.closest?.('.toast-container'))) watch();
    }).observe(document.body, { childList: true, subtree: true });
    watch();
})();
