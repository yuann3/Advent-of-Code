//! Parsing helpers available as methods on `&str`.

use std::fmt::Debug;
use std::str::FromStr;

pub trait ParseExt {
    /// Every integer in the text, in order: `"x=-3, y=12"` gives `[-3, 12]`.
    ///
    /// A `-` right after a digit is a separator, not a sign, so `"3-5"` gives `[3, 5]`.
    /// Unsigned types read `"-3"` as `3`. Panics when a number does not fit in `T`.
    fn ints<T>(&self) -> Vec<T>
    where
        T: FromStr,
        T::Err: Debug;

    /// The paragraphs of the text, split on blank lines.
    fn blocks(&self) -> impl Iterator<Item = &str>;
}

impl ParseExt for str {
    fn ints<T>(&self) -> Vec<T>
    where
        T: FromStr,
        T::Err: Debug,
    {
        let bytes = self.as_bytes();
        let mut ints = Vec::new();
        let mut i = 0;
        while i < bytes.len() {
            if !bytes[i].is_ascii_digit() {
                i += 1;
                continue;
            }
            let signed = i > 0 && bytes[i - 1] == b'-' && (i < 2 || !bytes[i - 2].is_ascii_digit());
            let start = if signed { i - 1 } else { i };
            while i < bytes.len() && bytes[i].is_ascii_digit() {
                i += 1;
            }
            let text = &self[start..i];
            let int = text
                .parse()
                .or_else(|_| text.trim_start_matches('-').parse())
                .unwrap_or_else(|e| panic!("cannot parse {text:?} as an integer: {e:?}"));
            ints.push(int);
        }
        ints
    }

    fn blocks(&self) -> impl Iterator<Item = &str> {
        self.split("\n\n")
            .map(|block| block.trim_matches('\n'))
            .filter(|block| !block.is_empty())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_reads_signs_but_not_ranges() {
        assert_eq!("x=-3, y=12".ints::<i64>(), [-3, 12]);
        assert_eq!("3-5 and 10--2".ints::<i64>(), [3, 5, 10, -2]);
        assert_eq!("p=-3,4".ints::<u32>(), [3, 4]);
        assert!("no numbers".ints::<i32>().is_empty());
    }

    #[test]
    #[should_panic(expected = "cannot parse \"300\"")]
    fn ints_panics_on_overflow() {
        "300".ints::<u8>();
    }

    #[test]
    fn blocks_split_on_blank_lines() {
        let input = "a\nb\n\nc\n\n\nd\n";
        assert_eq!(input.blocks().collect::<Vec<_>>(), ["a\nb", "c", "d"]);
    }
}
