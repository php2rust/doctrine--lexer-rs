//! TokenTest.php at doctrine/lexer 71d305eaa6480d3d3460c7d053d1da7749fa9cca.
//!
//! Upstream: doctrine/lexer tests/TokenTest.php

use php2rs_compatibility_tools::value::Value;
use php2rs_doctrine_lexer::Token;

#[test]
fn testIsA() {
    let token: Token<&'static str, Value> = Token::new("foo", Some("string"), 1);

    assert!(token.is_a(&["string"]));
    assert!(token.is_a(&["int", "string"]));
    assert!(!token.is_a(&["int"]));
}
