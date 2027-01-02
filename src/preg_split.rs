//! `preg_split($regex, $input, -1, PREG_SPLIT_NO_EMPTY |
//! PREG_SPLIT_DELIM_CAPTURE | PREG_SPLIT_OFFSET_CAPTURE)`, the one call
//! `AbstractLexer::scan()` makes, on top of the module `regex` of
//! php2rs-compatibility-tools (which has no
//! `preg_split()` yet). Written from PHP's manual and checked against PHP
//! 8.4.27 (`tests/data/lexer.json`, oracle/recorders/lexer.php).
//!
//! The pieces between matches and the captured groups of each match are
//! returned in subject order, empty ones left out, with their byte offsets.
//! The matches are those of `preg_match_all()`: after an empty match PCRE
//! tries again at the same place for a non-empty match, and only then moves
//! one character on.
//!
//! Upstream: none

use php2rs_compatibility_tools::regex::{MatchError, Pcre, PcreError};

/// A compiled split pattern.
#[derive(Debug, Clone)]
pub struct Splitter(Pcre);

impl Splitter {
    /// Compiles `/BODY/MODIFIERS`.
    pub(crate) fn new(body: &[u8], modifiers: &[u8]) -> Result<Self, PcreError> {
        let mut pattern = b"/".to_vec();
        pattern.extend_from_slice(body);
        pattern.push(b'/');
        pattern.extend_from_slice(modifiers);
        Pcre::new(&pattern).map(Self)
    }

    /// The byte ranges of the pieces. An error is PHP's `false`: the subject
    /// is not UTF-8 under `/u`, or the backtracking limit was hit.
    pub(crate) fn split(&self, subject: &[u8]) -> Result<Vec<(usize, usize)>, MatchError> {
        let mut pieces = Vec::new();
        let mut last = 0;
        for groups in self.0.captures_all(subject)? {
            let mut groups = groups.into_iter();
            let Some((start, end)) = groups.next().flatten() else {
                continue;
            };
            if start > last {
                pieces.push((last, start));
            }
            pieces.extend(groups.flatten().filter(|(start, end)| end > start));
            last = end;
        }
        if last < subject.len() {
            pieces.push((last, subject.len()));
        }
        Ok(pieces)
    }
}
