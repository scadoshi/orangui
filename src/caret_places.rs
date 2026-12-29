//! Where the caret goes when a filter changes the text it stands in.

use std::iter;

/// The most pairs of characters compared, a thousand typed against a thousand kept. Past it the
/// caret goes to the end.
const MOST_PAIRS: usize = 1_000_000;

/// How much two texts have in common: their letters and digits, then their marks (every other
/// character), then the marks one has for another of the other's.
type Common = (usize, usize, usize);

/// For each place the caret can have in `typed`, its place in `kept`, which a filter made of it:
/// right after the last character before the caret that the filter kept. The end stays the end.
/// Places count UTF-16 units, as a text box does.
///
/// The characters kept are the most the two texts have in common, in order. Letters and digits,
/// in either case, count ahead of any mark, so a comma the filter moved never stands for the one
/// that was typed over. A mark the filter swapped for another, a space for a dash, is kept too.
pub(crate) fn caret_places(typed: &str, kept: &str) -> Vec<usize> {
    let from: Vec<char> = typed.chars().collect();
    let to: Vec<char> = kept.chars().collect();
    let end = kept.encode_utf16().count();
    if from.len().saturating_mul(to.len()) > MOST_PAIRS {
        return vec![end; typed.encode_utf16().count().saturating_add(1)];
    }

    let common = common_tails(&from, &to);
    let mut places = vec![0];
    let mut place = 0_usize;
    // The kept characters not passed yet, each with what it and the rest share with `typed`.
    let mut ahead = 0_usize;
    let mut units = 0_usize;
    for (char, rows) in from.iter().zip(common.windows(2)) {
        let [with, without] = rows else { break };
        while let (Some(other), Some(best), Some(dropped)) =
            (to.get(ahead), with.get(ahead), without.get(ahead))
        {
            let next = ahead.saturating_add(1);
            let after = units.saturating_add(other.len_utf16());
            let matched = without
                .get(next)
                .and_then(|rest| matching(*char, *other, *rest));
            if matched == Some(*best) {
                (ahead, units, place) = (next, after, after);
                break;
            }
            if dropped == best {
                break;
            }
            (ahead, units) = (next, after);
        }
        places.extend(iter::repeat_n(place, char.len_utf16()));
    }
    if let Some(last) = places.last_mut() {
        *last = end;
    }
    places
}

/// What the end of `from` from each character on has in common with the end of `to` from each of
/// its own on. One row and one column more than there are characters, for the empty ends.
fn common_tails(from: &[char], to: &[char]) -> Vec<Vec<Common>> {
    let empty = vec![(0, 0, 0); to.len().saturating_add(1)];
    let mut rows = vec![empty];
    for char in from.iter().rev() {
        let mut row = vec![(0, 0, 0)];
        if let Some(below) = rows.last() {
            for (other, pair) in to.iter().zip(below.windows(2)).rev() {
                let [dropped, rest] = pair else { continue };
                let passed = row.last().copied().unwrap_or_default();
                let matched = matching(*char, *other, *rest).unwrap_or_default();
                row.push(passed.max(*dropped).max(matched));
            }
        }
        row.reverse();
        rows.push(row);
    }
    rows.reverse();
    rows
}

/// `rest` with the match of `char` and `other` added, or `None` when they have none.
fn matching(char: char, other: char, rest: Common) -> Option<Common> {
    let (letters, marks, swapped) = rest;
    let is_same = char == other || char.to_lowercase().eq(other.to_lowercase());
    match (is_same, char.is_alphanumeric() || other.is_alphanumeric()) {
        (true, true) => Some((letters.saturating_add(1), marks, swapped)),
        (true, false) => Some((letters, marks.saturating_add(1), swapped)),
        (false, false) => Some((letters, marks, swapped.saturating_add(1))),
        (false, true) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Filter = fn(&str) -> String;

    /// An amount grouped by thousands.
    fn grouped(typed: &str) -> String {
        let digits: Vec<char> = typed.chars().filter(char::is_ascii_digit).collect();
        let groups: Vec<String> = digits
            .rchunks(3)
            .rev()
            .map(|g| g.iter().collect())
            .collect();
        groups.join(",")
    }

    fn capitals(typed: &str) -> String {
        typed.to_uppercase()
    }

    /// Words joined by single dashes.
    fn dashed(typed: &str) -> String {
        let words: Vec<&str> = typed.split([' ', '-']).filter(|w| !w.is_empty()).collect();
        words.join("-")
    }

    /// The first four characters.
    fn four(typed: &str) -> String {
        typed.chars().take(4).collect()
    }

    /// `field`, whose caret is its `|`, after `keys` one by one: `<` deletes, the rest types.
    fn after(filter: Filter, field: &str, keys: &str) -> String {
        let (before, rest) = field.split_once('|').unwrap();
        let (mut before, mut rest) = (before.to_owned(), rest.to_owned());
        for key in keys.chars() {
            if key == '<' {
                before.pop();
            } else {
                before.push(key);
            }
            let typed = format!("{before}{rest}");
            let kept = filter(&typed);
            if kept != typed {
                let place = caret_places(&typed, &kept)[before.encode_utf16().count()];
                let units: Vec<u16> = kept.encode_utf16().collect();
                before = String::from_utf16(&units[..place]).unwrap();
                rest = String::from_utf16(&units[place..]).unwrap();
            }
        }
        format!("{before}|{rest}")
    }

    #[test]
    fn an_amounts_caret_keeps_its_digits() {
        for (field, keys, want) in [
            ("|", "1234", "1,234|"),
            ("1,2|34", "9", "12,9|34"),
            ("1,2|34", "98", "129,8|34"),
            ("|1,234", "98", "98|1,234"),
            ("12,3|45", "<", "1,2|45"),
            ("129,8|34", "<<", "1,2|34"),
            // A comma deleted comes back, and the caret has passed it.
            ("12,|934", "<", "12|,934"),
        ] {
            assert_eq!(after(grouped, field, keys), want, "{field} then {keys}");
        }
    }

    #[test]
    fn a_letter_an_amount_drops_leaves_the_caret() {
        for field in [
            "|12,934", "1|2,934", "12|,934", "12,|934", "12,9|34", "12,934|",
        ] {
            assert_eq!(after(grouped, field, "xyz"), field);
        }
    }

    #[test]
    fn any_filter_keeps_the_caret() {
        let cases: [(Filter, &str, &str, &str); 6] = [
            (capitals, "A|D", "bc", "ABC|D"),
            (capitals, "\u{1F525}|B", "a", "\u{1F525}A|B"),
            (dashed, "fire|ball", " x", "fire-x|ball"),
            (dashed, "fire|-ball", "x ", "firex|-ball"),
            // A dash typed at a dash passes it.
            (dashed, "fire|-ball", "-x", "fire-x|ball"),
            (four, "ab|cd", "x", "abx|c"),
        ];
        for (filter, field, keys, want) in cases {
            assert_eq!(after(filter, field, keys), want, "{field} then {keys}");
        }
    }

    #[test]
    fn a_change_too_long_to_compare_goes_to_the_end() {
        let typed = "a".repeat(1_001);
        let places = caret_places(&typed, &typed.to_uppercase());
        assert_eq!(places, vec![1_001; 1_002]);
    }
}
