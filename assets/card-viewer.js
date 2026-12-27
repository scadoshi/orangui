// Card viewer: a card grows from its source on the page to the middle of the window, over the
// dimmed page. A mouse over it leans it, a drag carries and turns it, letting go springs it home,
// letting go mid-flick throws it off the screen, and Escape or a press on the dim sets it back
// where it came from.
//
// `CardViewer` in src/card_viewer.rs draws the layer, then calls `open` with its id. Where the
// card sits on the page is read from the source's own transforms, so it starts and ends on the
// source however that is turned, scaled or leaned.
(() => {
    if (window.__oranguiCardViewer) return;

    const GROW_MS = 400, FLY_MS = 420, FADE_MS = 200, RETURN_MS = 240;
    const EASE = "cubic-bezier(0.22, 0.61, 0.36, 1)";
    // With a source that stays on the page, how far into the grow the card is fully shown, and
    // how far into the way home it starts to fade.
    const SHOW = 0.15, HIDE = 0.8;
    // The longest wait for the source to come clear, and for the picture to be ready to draw.
    const CLEAR_MS = 1500, PICTURE_MS = 300;
    // How far a press on the dim may move, in px, and still close, and how long the click a
    // touch screen sends after it is swallowed.
    const TAP_PX = 10, SWALLOW_MS = 700;
    // A drag turns the card by how far it goes against the card's width: a quarter turn for each
    // QUARTER_WIDTHS at first, quickening to half a turn at FLIP_WIDTHS.
    const QUARTER_WIDTHS = 0.875, FLIP_WIDTHS = 1.125;
    const START = 90 / QUARTER_WIDTHS, QUICKEN = 180 / FLIP_WIDTHS / FLIP_WIDTHS - START / FLIP_WIDTHS;
    // At phone widths the card nearly fills the window, so a sideways drag turns it over in
    // PHONE_SHARE of that way, and the card moves at most half the room beside it.
    const PHONE = "(max-width: 599px)", PHONE_SHARE = 0.4;
    // The spring home, and the most a mouse leans the card, in degrees.
    const STIFF = 120, DAMP = 14, HOVER_DEG = 4;
    // How far the eye is from the page, in px: the `perspective` of .card-viewer-place.
    const EYE = 1400;
    // A flick: at least FLICK px a second over FLICK_PX, nearly straight, in the last WINDOW_MS.
    const FLICK = 800, FLICK_PX = 36, WINDOW_MS = 80, STRAIGHT = 0.85, GRAVITY = 3000;
    const HELD_KEYS = [
        "Escape", "Tab", " ", "Enter", "PageUp", "PageDown", "Home", "End",
        "ArrowUp", "ArrowDown", "ArrowLeft", "ArrowRight",
    ];

    // The one open viewer: its elements, its state ("waiting", "open", "closing" or "flying") and
    // the card's place and turn.
    let view = null;

    const still = () => matchMedia("(prefers-reduced-motion: reduce)").matches;
    const find = (selector) => (selector ? document.querySelector(selector) : null);
    const onScreen = (el) => {
        if (!el || !el.isConnected) return false;
        const r = el.getBoundingClientRect();
        return r.width > 0 && r.height > 0 && r.bottom > 0 && r.top < innerHeight && r.right > 0 && r.left < innerWidth;
    };

    // == the card's place and turn ==

    const turn = (v, d) => {
        const u = Math.abs(d) / v.width;
        return Math.sign(d) * (START * u + QUICKEN * u * u);
    };
    const rate = (v, d) => (START + 2 * QUICKEN * Math.abs(d) / v.width) / v.width;

    // Whether the eye is behind the card's front, where it is and as it is turned.
    const turnedAway = ({ x, y, rx, ry }) => {
        const rad = Math.PI / 180;
        const across = Math.sin(ry * rad), up = Math.sin(rx * rad) * Math.cos(ry * rad);
        const out = Math.cos(rx * rad) * Math.cos(ry * rad);
        return EYE * out + y * up - x * across < 0;
    };
    const draw = (v) => {
        // The sheen follows the tilt of whichever face is toward the viewer.
        const facing = ((v.ry % 180) + 270) % 180 - 90;
        const set = (name, value) => v.card.style.setProperty(name, value);
        set("--viewer-x", `${v.x.toFixed(1)}px`);
        set("--viewer-y", `${v.y.toFixed(1)}px`);
        set("--viewer-rx", `${v.rx.toFixed(2)}deg`);
        set("--viewer-ry", `${v.ry.toFixed(2)}deg`);
        set("--viewer-shine", (facing - v.rx).toFixed(2));
        v.card.toggleAttribute("data-turned", turnedAway(v));
    };
    const homes = (v) => [["rx", v.homeX + v.leanX], ["ry", v.homeY + v.leanY], ["x", 0], ["y", 0]];
    const settle = (v) => {
        for (const [k, to] of homes(v)) {
            v[k] = to;
            v.speed[k] = 0;
        }
        draw(v);
    };
    const tick = (v, t) => {
        v.raf = 0;
        if (view !== v || v.state === "flying") return;
        if (v.drag) {
            Object.assign(v, v.drag.at);
            draw(v);
            return;
        }
        const dt = v.last ? Math.min(0.032, (t - v.last) / 1000) : 1 / 60;
        v.last = t;
        let off = 0;
        for (const [k, to] of homes(v)) {
            v.speed[k] += (-STIFF * (v[k] - to) - DAMP * v.speed[k]) * dt;
            v[k] += v.speed[k] * dt;
            off += Math.abs(v[k] - to) + Math.abs(v.speed[k]);
        }
        if (off < 0.1) {
            settle(v);
            v.last = 0;
            return;
        }
        draw(v);
        kick(v);
    };
    const kick = (v) => {
        if (!v.raf) v.raf = requestAnimationFrame((t) => tick(v, t));
    };
    const rest = (v) => {
        if (still()) {
            settle(v);
            return;
        }
        v.last = 0;
        kick(v);
    };

    // == the flick ==

    const note = (d, e) => {
        d.trail.push([e.timeStamp, e.clientX, e.clientY]);
        while (d.trail.length > 2 && e.timeStamp - d.trail[0][0] > WINDOW_MS * 2) d.trail.shift();
    };
    // The velocity a drag was let go at, or null when it was not a flick.
    const flickOf = (d, e) => {
        const [, lastX, lastY] = d.trail[d.trail.length - 1];
        if (e.clientX !== lastX || e.clientY !== lastY) note(d, e);
        const [t1, x1, y1] = d.trail[d.trail.length - 1];
        if (e.timeStamp - t1 > WINDOW_MS / 2) return null;
        let from = d.trail.length - 1;
        while (from > 0 && t1 - d.trail[from][0] < WINDOW_MS) from--;
        const s = d.trail.slice(from), [t0, x0, y0] = s[0], dt = (t1 - t0) / 1000;
        if (dt < 0.012) return null;
        const dx = x1 - x0, dy = y1 - y0, dist = Math.hypot(dx, dy);
        let path = 0;
        for (let i = 1; i < s.length; i++) path += Math.hypot(s[i][1] - s[i - 1][1], s[i][2] - s[i - 1][2]);
        const speed = dist / dt;
        if (speed < FLICK || dist < FLICK_PX || dist < STRAIGHT * path) return null;
        return { vx: dx / dt, vy: dy / dt, speed };
    };
    // The arc from `from` at the flick's velocity under gravity, pushed along the throw just hard
    // enough to be past the window's edge after `T` seconds.
    const throwPath = ({ cx, cy, half }, from, f, T) => {
        const ux = f.vx / f.speed, uy = f.vy / f.speed;
        const out = (at, u, size) => (u > 0 ? (size + half - at) / u : u < 0 ? (-half - at) / u : Infinity);
        const across = out(cx + from.x, ux, innerWidth) <= out(cy + from.y, uy, innerHeight);
        const past = ([x, y]) =>
            across
                ? ux > 0 ? cx + x > innerWidth + half : cx + x < -half
                : uy > 0 ? cy + y > innerHeight + half : cy + y < -half;
        const at = (push, s) => [
            from.x + f.vx * s + push * ux * s * s / 2,
            from.y + f.vy * s + (GRAVITY + push * uy) * s * s / 2,
        ];
        let push = 0;
        for (let i = 0; i < 16 && !past(at(push, T)); i++) push = push * 1.5 + 1000;
        return (s) => at(push, s);
    };

    // == the way out and home ==

    // Where the source is drawn: its center against the window's, its width against the viewer's,
    // its turn, and its lean in degrees. The turn, scale and lean come from the `transform` of the
    // source and everything it sits in.
    const seat = (v) => {
        const el = v.source, r = el.getBoundingClientRect(), layer = v.stage.getBoundingClientRect();
        let m = new DOMMatrix();
        for (let at = el; at; at = at.parentElement) {
            const t = getComputedStyle(at).transform;
            if (t && t !== "none") m = new DOMMatrix(t).multiply(m);
        }
        const unit = (...c) => {
            const size = Math.hypot(...c) || 1;
            return c.map((n) => n / size);
        };
        const across = unit(m.m11, m.m12, m.m13), down = unit(m.m21, m.m22, m.m23), out = unit(m.m31, m.m32, m.m33);
        const deg = (rad) => rad * 180 / Math.PI;
        return {
            x: r.left + r.width / 2 - layer.left - layer.width / 2,
            y: r.top + r.height / 2 - layer.top - layer.height / 2,
            turn: deg(Math.atan2(-down[0], down[1])),
            scale: (el.offsetWidth || r.width) * Math.hypot(m.m11, m.m12, m.m13) / v.place.offsetWidth,
            rx: deg(Math.asin(Math.max(-1, Math.min(1, down[2])))),
            ry: deg(Math.atan2(-across[2], out[2])),
        };
    };
    const seatTransform = (s) => `translate(${s.x}px, ${s.y}px) rotate(${s.turn}deg) scale(${s.scale})`;
    // With no source to grow from, the card rises into place and sinks away.
    const NOWHERE = "translateY(24px) scale(0.96)";

    // Moves the card between its source at `small` and its full size, the shadow and the shine
    // easing with it.
    const morph = (v, opening, small) => {
        const now = (el) => Number(getComputedStyle(el).opacity);
        const solid = v.gap && small !== NOWHERE;
        const start = opening ? small : getComputedStyle(v.place).transform;
        const shown = opening ? 1 : now(v.place);
        const parts = [[v.up, 1, 0], [v.low, 0, 1], [v.shine, 1, 0]]
            .filter(([el]) => el)
            .map(([el, large, home]) => [el, opening ? [home, large] : [now(el), home]]);
        for (const m of v.moves.splice(0)) m.cancel();
        const go = (el, frames, more) => {
            const move = el.animate(frames, { duration: GROW_MS, fill: "forwards", ...more });
            move.finished.catch(() => {});
            v.moves.push(move);
            return move;
        };
        const main = go(v.place, { transform: opening ? [start, "none"] : [start, small] }, { easing: EASE });
        for (const [el, opacity] of parts) go(el, { opacity });
        if (!solid) {
            go(v.place, opening
                ? { opacity: [0, 1, 1], offset: [0, SHOW, 1] }
                : { opacity: [shown, shown, 0], offset: [0, HIDE, 1] });
        }
        main.finished.then(() => {
            if (view !== v) return;
            // At full size nothing scales the card, so it is drawn sharp.
            if (opening) main.cancel();
            else land(v);
        }, () => {});
    };

    const grow = (v) => {
        v.state = "open";
        // A field on the page behind would go on taking letters. WebKit gives an editable element
        // the focus back at the next letter for as long as the caret is in it.
        const field = document.activeElement;
        if (field?.matches("input, textarea, select, [contenteditable]")) {
            field.blur();
            getSelection()?.removeAllRanges();
        }
        v.source = find(v.from);
        const seated = onScreen(v.source) ? seat(v) : null;
        // The source's own shadow at the viewer's size, so the shadow holds at both ends.
        if (seated && v.gap) {
            const shadow = getComputedStyle(v.source).boxShadow;
            v.low.style.boxShadow = shadow.replace(/(-?[\d.]+)px/g, (_, n) => `${n / seated.scale}px`);
        }
        if (seated && !still()) {
            v.rx = seated.rx;
            v.ry = seated.ry;
        }
        draw(v);
        if (v.source && v.gap) v.source.dataset.cardAway = "";
        v.root.dataset.open = "";
        if (still()) {
            v.moves = [v.stage.animate({ opacity: [0, 1] }, FADE_MS)];
            return;
        }
        morph(v, true, seated ? seatTransform(seated) : NOWHERE);
        rest(v);
    };

    const close = (v) => {
        if (v.state === "waiting") {
            finish(v);
            return;
        }
        if (v.state !== "open") return;
        v.state = "closing";
        v.drag = null;
        v.root.dataset.leaving = "";
        if (still()) {
            const fade = v.stage.animate({ opacity: [1, 0] }, { duration: FADE_MS, fill: "forwards" });
            fade.finished.then(() => view === v && land(v, true), () => {});
            return;
        }
        // Home faces front, by the shorter way round.
        v.homeX = Math.round(v.rx / 360) * 360;
        v.homeY = Math.round(v.ry / 360) * 360;
        v.leanX = 0;
        v.leanY = 0;
        rest(v);
        morph(v, false, onScreen(v.source) ? seatTransform(seat(v)) : NOWHERE);
    };

    const fly = (v, f) => {
        if (still()) {
            close(v);
            return;
        }
        const base = getComputedStyle(v.place).transform;
        v.state = "flying";
        v.root.dataset.leaving = "flying";
        // The fades stay as they end; only the grow is taken over.
        const [main, ...fades] = v.moves;
        for (const m of fades) m.finish();
        main?.cancel();
        if (base !== "none") v.place.style.transform = base;
        const r = v.place.getBoundingClientRect();
        const box = { cx: r.left + r.width / 2, cy: r.top + r.height / 2, half: Math.hypot(r.width, r.height) / 2 + 8 };
        const from = { x: v.x, y: v.y, rx: v.rx, ry: v.ry }, T = FLY_MS / 1000;
        const at = throwPath(box, from, f, T), began = performance.now();
        const step = (t) => {
            if (view !== v) return;
            const s = Math.max(0, Math.min(T, (t - began) / 1000));
            [v.x, v.y] = at(s);
            v.rx = from.rx - (v.y - from.y) * v.per.y;
            v.ry = from.ry + (v.x - from.x) * v.per.x;
            draw(v);
            if (s < T) requestAnimationFrame(step);
            else land(v, true);
        };
        step(began);
    };

    // The source has its card back. After a flight or a fade nothing came home, so the card
    // appears in its gap again first.
    const land = (v, away) => {
        v.state = "landed";
        delete v.root.dataset.open;
        const source = v.gap && away ? v.source : null;
        giveBack(v);
        if (!source || !source.isConnected) {
            finish(v);
            return;
        }
        const frames = still() ? { opacity: [0, 1] } : { opacity: [0, 1], translate: ["0 -24px", "0 0"] };
        const back = source.animate(frames, { duration: still() ? FADE_MS : RETURN_MS, easing: EASE });
        back.finished.then(() => finish(v), () => finish(v));
    };
    const giveBack = (v) => {
        if (v.source) delete v.source.dataset.cardAway;
    };
    const finish = (v) => {
        if (view !== v) return;
        view = null;
        v.done();
    };
    // Lets go of a viewer the page has already dropped, telling no one.
    const drop = (v) => {
        giveBack(v);
        if (view === v) view = null;
    };

    // Waits for the source to come clear, then for the picture to be ready to draw, so the frame
    // that empties the source is the one that shows the card.
    const wait = (v, began) => {
        if (view !== v) return;
        if (v.clear && !find(v.clear) && performance.now() - began < CLEAR_MS) {
            requestAnimationFrame(() => wait(v, began));
            return;
        }
        const picture = v.root.querySelector(".card-viewer-front img");
        const late = new Promise((ready) => setTimeout(ready, PICTURE_MS));
        Promise.race([picture.decode().catch(() => {}), late]).then(() => {
            if (view === v && v.state === "waiting") grow(v);
        });
    };

    // == input ==

    const inside = (el, target) => target instanceof Node && el.contains(target);
    const showing = () => view && view.state !== "waiting" && view.state !== "landed";
    const onDim = (e) => view && view.state === "open" && inside(view.root, e.target) && !inside(view.card, e.target);
    let dimAt = null, swallowUntil = 0;

    addEventListener("pointerdown", (e) => {
        swallowUntil = 0;
        dimAt = null;
        if (e.button !== 0 || !view || view.state !== "open" || view.drag) return;
        if (onDim(e)) {
            dimAt = [e.clientX, e.clientY];
            e.preventDefault();
            return;
        }
        const v = view;
        if (!inside(v.card, e.target)) return;
        e.preventDefault();
        v.card.setPointerCapture(e.pointerId);
        v.width = Math.max(1, v.place.offsetWidth);
        // How far a sideways drag may move the card at phone widths, in px; null moves it freely.
        v.room = matchMedia(PHONE).matches ? Math.max(0, innerWidth - v.width) / 4 : null;
        v.per = { x: rate(v, 0), y: rate(v, 0) };
        v.leanX = 0;
        v.leanY = 0;
        v.speed = { rx: 0, ry: 0, x: 0, y: 0 };
        const from = { x: v.x, y: v.y, rx: v.rx, ry: v.ry };
        v.drag = { id: e.pointerId, px: e.clientX, py: e.clientY, from, at: from, trail: [[e.timeStamp, e.clientX, e.clientY]] };
    }, true);

    addEventListener("pointermove", (e) => {
        const v = view;
        if (!v || v.state !== "open") return;
        const d = v.drag;
        if (d) {
            if (e.pointerId !== d.id) return;
            const dx = e.clientX - d.px, dy = e.clientY - d.py;
            const x = v.room === null ? d.from.x + dx
                : Math.max(-v.room, Math.min(v.room, d.from.x + dx * v.room / (FLIP_WIDTHS * PHONE_SHARE * v.width)));
            const ry = d.from.ry + turn(v, v.room === null ? dx : dx / PHONE_SHARE);
            d.at = { x, y: d.from.y + dy, rx: d.from.rx - turn(v, dy), ry };
            v.per = { x: rate(v, dx), y: rate(v, dy) };
            note(d, e);
            kick(v);
            return;
        }
        let leanX = 0, leanY = 0;
        if (e.pointerType === "mouse" && !e.buttons && !still() && inside(v.card, e.target)) {
            const r = v.place.getBoundingClientRect();
            const share = (at, size) => Math.max(-0.5, Math.min(0.5, at / Math.max(1, size) - 0.5));
            leanX = share(e.clientY - r.top, r.height) * 2 * HOVER_DEG;
            leanY = -share(e.clientX - r.left, r.width) * 2 * HOVER_DEG;
        }
        if (leanX === v.leanX && leanY === v.leanY) return;
        v.leanX = leanX;
        v.leanY = leanY;
        rest(v);
    }, { capture: true, passive: true });

    const release = (e) => {
        const v = view, d = v?.drag;
        if (d && d.id === e.pointerId) {
            Object.assign(v, d.at);
            const f = e.type === "pointerup" ? flickOf(d, e) : null;
            v.drag = null;
            if (f) {
                fly(v, f);
                return;
            }
            v.homeX = Math.round(v.rx / 360) * 360;
            v.homeY = Math.round(v.ry / 360) * 360;
            rest(v);
            return;
        }
        const pressed = dimAt && e.type === "pointerup" && onDim(e)
            && Math.hypot(e.clientX - dimAt[0], e.clientY - dimAt[1]) <= TAP_PX;
        dimAt = null;
        if (!pressed) return;
        swallowUntil = performance.now() + SWALLOW_MS;
        close(v);
    };
    addEventListener("pointerup", release, true);
    addEventListener("pointercancel", release, true);
    for (const type of ["mousedown", "mouseup", "click"]) {
        addEventListener(type, (e) => {
            if (performance.now() < swallowUntil) {
                e.preventDefault();
                e.stopPropagation();
            }
            if (type === "click") swallowUntil = 0;
        }, true);
    }

    // The page behind holds still with its scrollbar left in place, so it keeps its width.
    for (const type of ["wheel", "touchmove"]) {
        addEventListener(type, (e) => {
            if (showing() && e.cancelable) e.preventDefault();
        }, { capture: true, passive: false });
    }
    addEventListener("keydown", (e) => {
        if (!view || view.state === "landed" || e.ctrlKey || e.metaKey || e.altKey) return;
        if (view.state === "waiting" ? e.key !== "Escape" : !HELD_KEYS.includes(e.key)) return;
        e.preventDefault();
        e.stopImmediatePropagation();
        if (e.key === "Escape") close(view);
    }, true);

    window.__oranguiCardViewer = {
        // Opens the layer drawn with `data-viewer="<id>"`. `from` finds the source, `clear`
        // matches once it is free to leave, `gap` empties it while the card is up, and `done`
        // runs once the card is home.
        open({ id, from, clear, gap, done }) {
            if (view) drop(view);
            const root = find(`.card-viewer[data-viewer="${id}"]`);
            if (!root) return;
            const part = (name) => root.querySelector(`.card-viewer-${name}`);
            view = {
                id, root, from, clear, gap, done, state: "waiting", source: null, moves: [],
                stage: part("stage"), place: part("place"), card: part("card"),
                up: part("shadow-up"), low: part("shadow-low"), shine: part("shine"),
                width: 1, room: null, per: { x: 0, y: 0 }, drag: null, raf: 0, last: 0,
                x: 0, y: 0, rx: 0, ry: 0, homeX: 0, homeY: 0, leanX: 0, leanY: 0,
                speed: { rx: 0, ry: 0, x: 0, y: 0 },
            };
            wait(view, performance.now());
        },
        close(id) {
            if (view?.id === id) close(view);
        },
        drop(id) {
            if (view?.id === id) drop(view);
        },
    };
})();
