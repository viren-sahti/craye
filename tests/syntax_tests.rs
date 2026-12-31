use craye::syntax::{self, Language, TokenKind};

#[test]
fn rust_language_detected() {
    assert_eq!(Language::from_filename("main.rs"), Language::Rust);
    assert_eq!(Language::from_filename("src/lib.rs"), Language::Rust);
}

#[test]
fn python_language_detected() {
    assert_eq!(Language::from_filename("test.py"), Language::Python);
}

#[test]
fn c_language_detected() {
    assert_eq!(Language::from_filename("main.c"), Language::C);
    assert_eq!(Language::from_filename("main.h"), Language::C);
}

#[test]
fn cpp_language_detected() {
    assert_eq!(Language::from_filename("main.cpp"), Language::Cpp);
    assert_eq!(Language::from_filename("main.hpp"), Language::Cpp);
}

#[test]
fn javascript_language_detected() {
    assert_eq!(Language::from_filename("app.js"), Language::JavaScript);
    assert_eq!(Language::from_filename("app.jsx"), Language::JavaScript);
}

#[test]
fn typescript_language_detected() {
    assert_eq!(Language::from_filename("app.ts"), Language::TypeScript);
}

#[test]
fn go_language_detected() {
    assert_eq!(Language::from_filename("main.go"), Language::Go);
}

#[test]
fn lua_language_detected() {
    assert_eq!(Language::from_filename("init.lua"), Language::Lua);
}

#[test]
fn shell_language_detected() {
    assert_eq!(Language::from_filename("run.sh"), Language::Shell);
}

#[test]
fn makefile_detected_by_name() {
    assert_eq!(Language::from_filename("Makefile"), Language::Makefile);
}

#[test]
fn dockerfile_detected_by_name() {
    assert_eq!(Language::from_filename("Dockerfile"), Language::Dockerfile);
}

#[test]
fn unknown_extension_is_plain() {
    assert_eq!(Language::from_filename("data.xyz"), Language::Plain);
    assert_eq!(Language::from_filename("noext"), Language::Plain);
}

#[test]
fn tokenize_rust_keyword() {
    let spans = syntax::tokenize_line_standalone("fn main() {}", Language::Rust);
    assert!(spans
        .iter()
        .any(|s| s.kind == TokenKind::Keyword && s.start == 0));
}

#[test]
fn tokenize_rust_comment() {
    let spans = syntax::tokenize_line_standalone("// comment", Language::Rust);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].kind, TokenKind::Comment);
    assert_eq!(spans[0].start, 0);
    assert_eq!(spans[0].end, 10);
}

#[test]
fn tokenize_rust_string() {
    let spans = syntax::tokenize_line_standalone(r#"let s = "hello";"#, Language::Rust);
    let string_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::String)
        .collect();
    assert_eq!(string_spans.len(), 1);
    assert_eq!(string_spans[0].start, 8);
    assert_eq!(string_spans[0].end, 15);
}

#[test]
fn tokenize_rust_number() {
    let spans = syntax::tokenize_line_standalone("let x = 42;", Language::Rust);
    let num_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::Number)
        .collect();
    assert_eq!(num_spans.len(), 1);
    assert_eq!(num_spans[0].start, 8);
    assert_eq!(num_spans[0].end, 10);
}

#[test]
fn tokenize_rust_type() {
    let spans = syntax::tokenize_line_standalone("let x: i32 = 0;", Language::Rust);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Type));
}

#[test]
fn rust_lifetime_not_treated_as_string() {
    let spans = syntax::tokenize_line_standalone("fn foo<'a>(x: &'a str) {}", Language::Rust);
    let string_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::String)
        .collect();
    assert_eq!(string_spans, Vec::<&syntax::Span>::new());
    let type_spans: Vec<_> = spans.iter().filter(|s| s.kind == TokenKind::Type).collect();
    assert!(type_spans.len() >= 2);
}

#[test]
fn rust_char_literal_still_string() {
    let spans = syntax::tokenize_line_standalone("let c = 'x';", Language::Rust);
    let string_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::String)
        .collect();
    assert_eq!(string_spans.len(), 1);
}

#[test]
fn tokenize_python_keyword() {
    let spans = syntax::tokenize_line_standalone("def foo():", Language::Python);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Keyword));
}

#[test]
fn tokenize_python_comment() {
    let spans = syntax::tokenize_line_standalone("# comment", Language::Python);
    assert_eq!(spans.len(), 1);
    assert_eq!(spans[0].kind, TokenKind::Comment);
}

#[test]
fn tokenize_javascript_template_string() {
    let spans = syntax::tokenize_line_standalone("const x = `hello`;", Language::JavaScript);
    assert!(spans.iter().any(|s| s.kind == TokenKind::String));
}

#[test]
fn block_comment_rust_spanning_lines() {
    let lines = vec![
        "let x = 1;".to_string(),
        "/* comment start".to_string(),
        "still comment".to_string(),
        "comment end */".to_string(),
        "let y = 2;".to_string(),
    ];
    let result = syntax::tokenize_all(&lines, Language::Rust);
    assert!(result[0].iter().any(|s| s.kind == TokenKind::Keyword));
    assert_eq!(result[1].len(), 1);
    assert_eq!(result[1][0].kind, TokenKind::Comment);
    assert_eq!(result[2].len(), 1);
    assert_eq!(result[2][0].kind, TokenKind::Comment);
    assert_eq!(result[3][0].kind, TokenKind::Comment);
    assert!(result[4].iter().any(|s| s.kind == TokenKind::Keyword));
}

#[test]
fn block_comment_single_line() {
    let spans = syntax::tokenize_line_standalone("let x = /* mid */ 42;", Language::Rust);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Comment));
    assert!(spans.iter().any(|s| s.kind == TokenKind::Number));
}

#[test]
fn python_triple_string_across_lines() {
    let lines = vec![
        "x = 1".to_string(),
        "\"\"\"".to_string(),
        "multi".to_string(),
        "line".to_string(),
        "\"\"\"".to_string(),
        "y = 2".to_string(),
    ];
    let result = syntax::tokenize_all(&lines, Language::Python);
    assert!(result[1].iter().any(|s| s.kind == TokenKind::String));
    assert!(result[2].iter().any(|s| s.kind == TokenKind::String));
    assert!(result[3].iter().any(|s| s.kind == TokenKind::String));
    assert!(result[4].iter().any(|s| s.kind == TokenKind::String));
    assert!(result[5].iter().any(|s| s.kind == TokenKind::Number));
}

#[test]
fn number_hex() {
    let spans = syntax::tokenize_line_standalone("let x = 0xFF;", Language::Rust);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Number));
}

#[test]
fn number_hex_oct_bin() {
    let spans = syntax::tokenize_line_standalone("0xFF 0b10 0o77", Language::Rust);
    let num_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::Number)
        .collect();
    assert_eq!(num_spans.len(), 3);
}

#[test]
fn number_float() {
    let spans = syntax::tokenize_line_standalone("let x = 3.14;", Language::Rust);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Number));
}

#[test]
fn number_float_with_exponent() {
    let spans = syntax::tokenize_line_standalone("let x = 3.14e-2;", Language::Rust);
    let num_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::Number)
        .collect();
    assert_eq!(num_spans.len(), 1);
    assert_eq!(num_spans[0].start, 8);
    assert_eq!(num_spans[0].end, 15);
}

#[test]
fn number_does_not_eat_trailing_letters() {
    let spans = syntax::tokenize_line_standalone("let x = 123abc;", Language::Rust);
    let num_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::Number)
        .collect();
    assert_eq!(num_spans.len(), 1);
    assert_eq!(num_spans[0].start, 8);
    assert_eq!(num_spans[0].end, 11);
}

#[test]
fn string_with_escaped_quote() {
    let spans = syntax::tokenize_line_standalone(r#"let s = "he\"llo";"#, Language::Rust);
    let string_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::String)
        .collect();
    assert_eq!(string_spans.len(), 1);
}

#[test]
fn constant_not_keyword() {
    let spans = syntax::tokenize_line_standalone("let x = true;", Language::Rust);
    let constant_spans: Vec<_> = spans
        .iter()
        .filter(|s| s.kind == TokenKind::Constant)
        .collect();
    assert_eq!(constant_spans.len(), 1);
}

#[test]
fn function_call_detected() {
    let spans = syntax::tokenize_line_standalone("foo()", Language::Rust);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Function));
}

#[test]
fn operator_detected() {
    let spans = syntax::tokenize_line_standalone("a + b", Language::Rust);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Operator));
}

#[test]
fn plain_language_produces_no_spans() {
    let spans = syntax::tokenize_line_standalone("fn main() {}", Language::Plain);
    assert_eq!(spans, Vec::<syntax::Span>::new());
}

#[test]
fn language_label_rust() {
    assert_eq!(Language::Rust.label(), "Rust");
}

#[test]
fn lua_line_comment() {
    let spans = syntax::tokenize_line_standalone("-- comment", Language::Lua);
    assert!(spans.iter().any(|s| s.kind == TokenKind::Comment));
}
