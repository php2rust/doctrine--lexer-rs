//! The tokens PHP 8.4.27 makes of 434 inputs with twenty lexers
//! (tests/data/lexer.json, oracle/recorders/lexer.php): `scan()`'s
//! `preg_split()` with the upstream tests' patterns, the ORM's DQL
//! patterns, without `/u`, under `/x`, with empty and lazy matches, groups
//! in the non-catchable patterns, a backreference, an escaped slash, a NUL
//! byte and no patterns of one kind, and invalid patterns
//! (one token, PHP's warning not reproduced); `ConcreteLexer::getType()`.
//!
//! Upstream: none

use std::{assert_matches, str};

use php2rs_compatibility_tools::value::{PhpString, Value};
use php2rs_doctrine_lexer::{AbstractLexer, LexerState, Token};
use serde_json::Value as Json;
use support::ConcreteLexer;

use crate::support;

/// The recorder's `RawLexer`: the given patterns, no type, values left alone.
struct RawLexer {
    state: LexerState<&'static str>,
    catchable: Vec<PhpString>,
    non_catchable: Vec<PhpString>,
    modifiers: PhpString,
}

impl AbstractLexer for RawLexer {
    type Type = &'static str;
    type Value = Value;

    const CLASS: &'static str = "RawLexer";

    fn lexer(&self) -> &LexerState<&'static str> {
        &self.state
    }

    fn lexer_mut(&mut self) -> &mut LexerState<&'static str> {
        &mut self.state
    }

    fn get_catchable_patterns(&self) -> Vec<PhpString> {
        self.catchable.clone()
    }

    fn get_non_catchable_patterns(&self) -> Vec<PhpString> {
        self.non_catchable.clone()
    }

    fn get_modifiers(&self) -> PhpString {
        self.modifiers.clone()
    }

    fn get_type(&self, _value: &mut Value) -> Option<&'static str> {
        None
    }
}

fn hex(json: &Json) -> Vec<u8> {
    let text = json.as_str().unwrap().as_bytes();
    text.chunks(2)
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

fn patterns(json: &Json) -> Vec<PhpString> {
    json.as_array()
        .unwrap()
        .iter()
        .map(|p| PhpString::from(hex(p)))
        .collect()
}

fn expected(json: &Json) -> Vec<Token<&'static str>> {
    json.as_array()
        .unwrap()
        .iter()
        .map(|token| {
            let value = token[0].get("s").map_or_else(
                || Value::Int(token[0]["i"].as_i64().unwrap()),
                |s| Value::from(PhpString::from(hex(s))),
            );
            let type_ = token[1].as_str().map(|t| match t {
                "int" => "int",
                "operator" => "operator",
                "string" => "string",
                other => panic!("unknown type {other}"),
            });
            Token {
                value,
                type_,
                position: usize::try_from(token[2].as_u64().unwrap()).unwrap(),
            }
        })
        .collect()
}

fn all_tokens(
    lexer: &mut impl AbstractLexer<Type = &'static str, Value = Value>,
) -> Vec<Token<&'static str>> {
    let mut tokens = Vec::new();
    while let Some(token) = lexer.peek() {
        tokens.push(token);
    }
    tokens
}

#[test]
fn lexers_split_as_php() {
    let data: Json = serde_json::from_str(include_str!("data/lexer.json")).unwrap();
    let mut checked = 0;
    for lexer_data in data["lexers"].as_array().unwrap() {
        let name = lexer_data["name"].as_str().unwrap();
        let mut concrete = ConcreteLexer::new();
        let mut raw = RawLexer {
            state: LexerState::new(),
            catchable: patterns(&lexer_data["catchable"]),
            non_catchable: patterns(&lexer_data["non_catchable"]),
            modifiers: PhpString::from(lexer_data["modifiers"].as_str().unwrap()),
        };
        for case in lexer_data["cases"].as_array().unwrap() {
            let input = hex(&case["input"]);
            let tokens = if name == "concrete" {
                concrete.set_input(input.as_slice()).unwrap();
                all_tokens(&mut concrete)
            } else {
                raw.set_input(input.as_slice()).unwrap();
                all_tokens(&mut raw)
            };
            assert_eq!(
                expected(&case["tokens"]),
                tokens,
                "lexer {name}, input {:?}",
                String::from_utf8_lossy(&input)
            );
            checked += 1;
        }
    }
    assert_eq!(20 * 434, checked);
}

/// After an empty match PCRE retries for a non-empty one at the same place;
/// with a backreference in the patterns this port cannot, and says so.
#[test]
fn empty_match_retry_with_backreference_is_refused() {
    let mut lexer = RawLexer {
        state: LexerState::new(),
        catchable: vec!["x*".into()],
        non_catchable: vec![r"(y)\1".into()],
        modifiers: "iu".into(),
    };
    assert_matches!(
        lexer.set_input("a"),
        Err(php2rs_doctrine_lexer::PcreError::Unsupported(_))
    );
}

/// The tokens a lexer hands out are copies: a change to one is not seen by
/// the lexer. In PHP they are the lexer's own objects.
#[test]
fn a_changed_token_does_not_change_the_lexer() {
    let mut lexer = ConcreteLexer::new();
    lexer.set_input("one two").unwrap();
    lexer.move_next();
    lexer.lexer_mut().lookahead.as_mut().unwrap().value = Value::from("changed");

    lexer.reset();
    lexer.move_next();
    assert_eq!(Value::from("one"), lexer.lookahead().unwrap().value);
}

/// Before the first input PHP throws an `Error` for the uninitialized
/// properties; here the lexer is empty.
#[test]
fn a_lexer_without_input_is_empty() {
    let mut lexer = ConcreteLexer::new();
    assert!(lexer.lookahead().is_none());
    assert!(lexer.token().is_none());
    assert_eq!(PhpString::default(), lexer.get_input_until_position(1));
    assert!(!lexer.move_next());
}

/// A pattern PHP accepts and `php_regex` does not translate is an error,
/// not a wrong list of tokens.
#[test]
fn an_untranslated_pattern_is_refused() {
    let mut lexer = RawLexer {
        state: LexerState::new(),
        catchable: vec![r"\((?:[^()]|(?R))*\)".into()],
        non_catchable: vec![r"\s+".into()],
        modifiers: "iu".into(),
    };
    assert_matches!(
        lexer.set_input("(a)"),
        Err(php2rs_doctrine_lexer::PcreError::Unsupported(_))
    );
}
