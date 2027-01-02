//! An unofficial Rust port of [doctrine/lexer](https://github.com/doctrine/lexer)
//! 3.0.3: the base of a lexer that splits an input with one regular expression,
//! and its tokens.
//!
//! ```
//! use php2rs_doctrine_lexer::{AbstractLexer, LexerState};
//! use php2rs_compatibility_tools::value::{PhpString, Value};
//!
//! #[derive(Default)]
//! struct Lexer {
//!     state: LexerState<&'static str>,
//! }
//!
//! impl AbstractLexer for Lexer {
//!     type Type = &'static str;
//!     type Value = Value;
//!     const CLASS: &'static str = "App\\Lexer";
//!
//!     fn lexer(&self) -> &LexerState<&'static str> {
//!         &self.state
//!     }
//!     fn lexer_mut(&mut self) -> &mut LexerState<&'static str> {
//!         &mut self.state
//!     }
//!     fn get_catchable_patterns(&self) -> Vec<PhpString> {
//!         vec!["[a-z]+".into(), r"\d+".into()]
//!     }
//!     fn get_non_catchable_patterns(&self) -> Vec<PhpString> {
//!         vec![r"\s+".into(), "(.)".into()]
//!     }
//!     fn get_type(&self, value: &mut Value) -> Option<&'static str> {
//!         let digits = value.as_string().is_some_and(|s| s.as_bytes()[0].is_ascii_digit());
//!         Some(if digits { "int" } else { "word" })
//!     }
//! }
//!
//! let mut lexer = Lexer::default();
//! lexer.set_input("price = 10").unwrap();
//! assert!(lexer.move_next());
//! assert_eq!(Value::from("price"), lexer.lookahead().unwrap().value);
//! assert_eq!(6, lexer.peek().unwrap().position); // "="
//! ```
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/doctrine--lexer-rs/blob/main/docs/differences.md
//!
//! Doctrine source copyright (c) Doctrine Project; distributed under MIT.
//!
//! Upstream: none

#![forbid(unsafe_code)]

#[cfg(doctest)]
#[doc = include_str!("../docs/port.md")]
struct ReadmeExample;

mod abstract_lexer;
mod preg_split;
mod token;

pub use abstract_lexer::{AbstractLexer, LexerState};
pub use php2rs_compatibility_tools::regex::PcreError;
pub use token::{Literal, Token, TokenType};
