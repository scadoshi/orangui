//! Where a bar that hides on scroll is, in CSS pixels. "Pushed" is how far up it has moved:
//! nothing while it is whole, its height once it is gone.

/// How far a page `content` tall can scroll in a window `window` tall.
pub(super) fn page_end(content: f64, window: f64) -> f64 {
    (content - window).max(0.0)
}

/// The scroll position without the bounce past either end of the page.
pub(super) fn position(scrolled: f64, end: f64) -> f64 {
    scrolled.min(end).max(0.0)
}

/// How far the page scrolled down from `last` to `top`. A page that got shorter moved its own
/// end, which is not a scroll up.
pub(super) fn travel(last: f64, top: f64, end: f64) -> f64 {
    top - last.min(end)
}

/// How far a bar `height` tall is pushed after the page scrolled by `travel` to `top`. It never
/// leaves more room than the page has scrolled, so it is whole at the top.
pub(super) fn pushed(from: f64, travel: f64, top: f64, height: f64) -> f64 {
    (from + travel).min(height).min(top).max(0.0)
}

/// How much of the bar's color is left.
pub(super) fn fade(pushed: f64, height: f64) -> f64 {
    if height > 0.0 {
        (1.0 - pushed / height).clamp(0.0, 1.0)
    } else {
        1.0
    }
}

/// How far a bar drawn at `fade` is pushed.
pub(super) fn pushed_at(fade: f64, height: f64) -> f64 {
    (1.0 - fade) * height
}

/// Whether the bar is neither whole nor gone.
pub(super) fn is_partway(pushed: f64, height: f64) -> bool {
    pushed > 0.0 && pushed < height
}

/// Whether more than half of the bar is gone.
pub(super) fn is_mostly_gone(pushed: f64, height: f64) -> bool {
    pushed > height / 2.0
}

/// Where a bar left partway comes to rest: the nearer end, or whole while the page is scrolled
/// by less than the bar's height.
pub(super) fn rest(pushed: f64, top: f64, height: f64) -> f64 {
    if is_mostly_gone(pushed, height) && top >= height {
        height
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEIGHT: f64 = 65.0;

    /// Scrolls a whole bar through `tops` on a page that ends at `end`.
    fn scroll(tops: &[f64], end: f64) -> Vec<f64> {
        let mut last = 0.0;
        let mut up = 0.0;
        let mut seen = Vec::new();
        for top in tops {
            let top = position(*top, end);
            up = pushed(up, travel(last, top, end), top, HEIGHT);
            last = top;
            seen.push(up);
        }
        seen
    }

    fn assert_near(got: &[f64], want: &[f64]) {
        assert_eq!(got.len(), want.len());
        for (got_one, want_one) in got.iter().zip(want) {
            assert!((got_one - want_one).abs() < 1e-9, "{got:?} for {want:?}");
        }
    }

    #[test]
    fn the_bar_moves_by_exactly_the_scroll_both_ways() {
        let tops = [10.0, 40.0, 300.0, 290.0, 260.0, 200.0];
        assert_near(&scroll(&tops, 2000.0), &[10.0, 40.0, 65.0, 55.0, 25.0, 0.0]);
    }

    #[test]
    fn the_bar_is_whole_at_the_top() {
        assert_near(&scroll(&[500.0, 0.0], 2000.0), &[65.0, 0.0]);
        assert_near(&[pushed(HEIGHT, -1.0, 20.0, HEIGHT)], &[20.0]);
    }

    #[test]
    fn a_bounce_past_either_end_is_no_scroll() {
        let held = [position(-40.0, 2000.0), position(2050.0, 2000.0)];
        assert_near(&held, &[0.0, 2000.0]);
        assert_near(&scroll(&[-40.0, -90.0, -30.0, 0.0], 2000.0), &[0.0; 4]);
        let past_the_end = [2000.0, 2050.0, 2090.0, 2030.0, 2000.0];
        assert_near(&scroll(&past_the_end, 2000.0), &[HEIGHT; 5]);
    }

    #[test]
    fn a_page_that_gets_shorter_is_no_scroll_up() {
        assert_near(&[travel(2000.0, 1500.0, 1500.0)], &[0.0]);
        assert_near(&[travel(2000.0, 1490.0, 1500.0)], &[-10.0]);
    }

    #[test]
    fn a_page_shorter_than_the_window_does_not_scroll() {
        assert_near(
            &[page_end(500.0, 844.0), page_end(1000.0, 844.0)],
            &[0.0, 156.0],
        );
    }

    #[test]
    fn the_fade_is_what_is_left_of_the_bar() {
        assert_near(
            &[
                fade(0.0, HEIGHT),
                fade(26.0, HEIGHT),
                fade(HEIGHT, HEIGHT),
                fade(0.0, 0.0),
            ],
            &[1.0, 0.6, 0.0, 1.0],
        );
        assert_near(&[pushed_at(fade(26.0, HEIGHT), HEIGHT)], &[26.0]);
    }

    #[test]
    fn a_bar_left_partway_rests_at_the_nearer_end() {
        assert_near(&[rest(40.0, 500.0, HEIGHT)], &[HEIGHT]);
        assert_near(&[rest(25.0, 500.0, HEIGHT)], &[0.0]);
        // Gone, it would leave a gap over a page that has scrolled less than its height.
        assert_near(&[rest(40.0, 40.0, HEIGHT)], &[0.0]);
    }

    #[test]
    fn only_a_bar_between_its_ends_is_partway() {
        assert!(!is_partway(0.0, HEIGHT));
        assert!(is_partway(1.0, HEIGHT));
        assert!(!is_partway(HEIGHT, HEIGHT));
    }
}
