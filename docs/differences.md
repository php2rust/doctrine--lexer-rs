# Differences from PHP

This is the complete list of the known differences between `php2rs-doctrine-lexer` and
`doctrine/lexer` 3.0.3. Each one has its reason, and the test that fixes the behaviour
of the port. "Types" in the last column means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-24
(`parity/ported-test-audit.tsv`). Approved by the owner: not yet.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | `AbstractLexer` is an abstract class with private properties. | It is a trait. The lexer keeps a `LexerState` and returns it from `lexer()` and `lexer_mut()`. | Rust has no class inheritance. | `abstract_lexer_test.rs` |
| 2 | `setInput()` accepts every pattern that PCRE accepts. | `set_input()` returns `PcreError::Unsupported` for a pattern that the regex crate cannot translate, such as recursion. It never returns wrong tokens. | The Rust regex engine does not have every PCRE feature. | `vectors.rs::an_untranslated_pattern_is_refused` |
| 3 | An empty match is followed by a search for a non-empty match at the same place. | The same, but patterns that also contain a backreference return `PcreError::Unsupported`. | The second search needs a changed pattern, in which the group numbers move. | `vectors.rs::empty_match_retry_with_backreference_is_refused` |
| 4 | An invalid pattern gives a warning, and the whole input becomes one token. | The whole input becomes one token, without a warning. | The port has no PHP warnings. | `vectors.rs::lexers_split_as_php` (`invalid`, `slash`, `unknown_modifier`) |
| 5 | `$lookahead`, `$token` and the results of `peek()` and `glimpse()` are the lexer's own `Token` objects. A change to one stays after `reset()`, and a cloned lexer shares them. | They are copies. A change to one does not change the lexer. | Rust ownership. Doctrine does not change these tokens. | `vectors.rs::a_changed_token_does_not_change_the_lexer` |
| 6 | Before the first `setInput()` or `reset()`, a read of `$lookahead`, `$token` or the input throws an `Error`. | The lexer is empty: `None` and `""`. | Rust has no uninitialized properties. | `vectors.rs::a_lexer_without_input_is_empty` |
| 7 | `getType()` can change the lexer itself, and one lexer can mix token types, such as int and string. | `get_type()` can change only the value, and a lexer has one token type. A lexer that mixes types uses an enum. | Rust borrowing and types. | Types |
| 8 | `Token::isA(null)` is true for a token without a type. | `is_a()` does not accept "no type". Read `type_.is_none()` instead. | `T` is the token type, not an option. | Types |
| 9 | `getLiteral()` finds the class constants by reflection. | It uses the constants that the lexer lists in `constants()`. A lexer that lists none gets the token back. | Rust has no reflection. | `abstract_lexer_test.rs::testGetLiteral` |
| 10 | `setlocale()` can be called before a scan. | There is no locale. The Turkish locale test gives PHP's result without it. | The port has no process-wide locale. | `abstract_lexer_test.rs::testMarkerAnnotationLocaleTr` |
