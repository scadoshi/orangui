//! The chip that names a chart's point, hung just above it. Styled by
//! `assets/components.css`.

use dioxus::prelude::*;

/// Keeps each label on the page inside the part of its chart that shows when the chart scrolls
/// sideways in a `.chart-scroll`. It sets `--tip-shift` on the label's room: how far the label
/// moves from the place the stylesheet gives it, zero when that place shows whole.
///
/// It also sets `--tip-shows`, the width of that part, and a label wider than it wraps inside it.
///
/// The label keeps clear of the scroller's faded sides while it fits between them. One that can't
/// wrap small enough starts at that part's start, or ends at the chart's end if that comes first,
/// so it never makes the chart scroll further. `--tip-glide` is 0s on arrival and while
/// the chart scrolls, so the label holds to the edge, and unset when the label changes point, so
/// it glides there. A scroll finishes a glide already under way: `--tip-glide` can't, since a new
/// duration leaves a running transition alone, and the shift would land ahead of the point.
const TIP_SHOWS_JS: &str = r"for (const room of document.querySelectorAll('.chart-tip-room')) {
  const scroller = room.closest('.chart-scroll');
  const tip = room.firstElementChild;
  if (!scroller || !tip || room.oranguiTip) continue;
  room.oranguiTip = true;
  const hold = (x, from, to) => Math.max(from, Math.min(x, to));
  const place = (glides) => {
    const box = room.getBoundingClientRect();
    const view = scroller.getBoundingClientRect();
    const fades = getComputedStyle(scroller);
    const fade = (side) => parseFloat(fades.getPropertyValue(side)) || 0;
    const from = Math.max(0, view.left - box.left);
    const until = Math.min(box.width, view.right - box.left);
    room.style.setProperty('--tip-shows', `${Math.max(0, until - from)}px`);
    const wide = tip.getBoundingClientRect().width;
    const to = until - wide;
    const at = parseFloat(tip.style.getPropertyValue('--tip-at')) / 100;
    const end = box.width - wide;
    const rest = hold(at * box.width - wide / 2, 0, end);
    const clear = hold(rest, from + fade('--fade-left'), to - fade('--fade-right'));
    if (glides) room.style.removeProperty('--tip-glide');
    else {
      room.style.setProperty('--tip-glide', '0s');
      for (const glide of tip.getAnimations()) if (glide.transitionProperty) glide.finish();
    }
    room.style.setProperty('--tip-shift', `${hold(hold(clear, from, to), 0, end) - rest}px`);
  };
  const follow = () => {
    if (room.isConnected) return place(false);
    scroller.removeEventListener('scroll', follow);
    sizes.disconnect();
  };
  const sizes = new ResizeObserver(follow);
  place(false);
  scroller.addEventListener('scroll', follow, { passive: true });
  sizes.observe(scroller);
  sizes.observe(room);
  new MutationObserver(() => place(true))
    .observe(tip, { attributes: true, attributeFilter: ['style'], characterData: true, childList: true, subtree: true });
}";

/// A chip at `left`% and `top`% of the nearest positioned ancestor (the
/// chart's plot wrapper, which the host makes `position: relative`), hanging
/// centered above the point. Where its text would run past either end of the
/// chart it stops at that end instead, so it never leaves the chart whatever
/// its length, and a label wider than the chart wraps. In a `.chart-scroll` it
/// stops at the ends of the part that shows, scrolled or not, and wraps when it is
/// wider than that part. It fades in on arrival and glides between points, and
/// takes no pointer events, so it never steals the hover from the point under
/// it.
///
/// `class` is the chip's look, a `.tag` by default; pass a tone such as
/// `"tag tag-p1"` or `"stat-chip"`.
#[component]
pub fn ChartTip(
    text: String,
    left: f64,
    top: f64,
    #[props(default = "tag".to_string())] class: String,
) -> Element {
    use_effect(|| {
        document::eval(TIP_SHOWS_JS);
    });
    rsx! {
        span { class: "chart-tip-room",
            span {
                class: "chart-tip {class}",
                style: "--tip-at: {left}; top: {top}%;",
                "{text}"
            }
        }
    }
}
