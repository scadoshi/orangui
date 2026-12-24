//! The half of a press hold that outlasts a frozen page. A hold's clear layer leaves by the clock, so when the page freezes past its 430ms the layer can be gone before a press sent during them is delivered. The press still says when it was sent, and this script drops it by that.

/// Installs, once a page, `window.__oranguiHoldSent(layer, from)`, which every hold calls as its
/// `layer` goes up: a pointer, mouse or click event sent under 430ms after `from` (page time, in
/// ms) reaches nothing, however late the page delivers it, and neither does the rest of a press
/// begun then. What lands on `layer` is left to it. A press on a toast goes through, and so does a
/// key's, whose click has no `detail`.
///
/// The listeners go 430ms after the hold ends. A page that thaws runs its late timers at once,
/// so the second wait is what gives the queued presses time to arrive.
pub(crate) const HOLD_SENT_JS: &str = r"window.__oranguiHoldSent ||= (layer, from) => {
  const until = from + 430;
  const kinds = ['pointerdown', 'mousedown', 'pointerup', 'mouseup', 'click'];
  let held = false;
  const drop = (e) => {
    if (e.type === 'click' && !e.detail) return;
    const sent = e.timeStamp < until;
    if (e.type === 'pointerdown') held = sent;
    if (!sent && !held) return;
    if (e.target === layer || e.target.closest?.('.toast-container')) return;
    e.preventDefault();
    e.stopImmediatePropagation();
  };
  for (const kind of kinds) window.addEventListener(kind, drop, true);
  const rest = () => { for (const kind of kinds) window.removeEventListener(kind, drop, true); };
  setTimeout(() => setTimeout(rest, 430), until - performance.now());
};";
