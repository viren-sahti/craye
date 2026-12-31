use craye::buffer::Buffer;
use craye::search::Search;

fn buf_with(lines: &[&str]) -> Buffer {
    let mut b = Buffer::new();
    b.lines = lines.iter().map(|s| (*s).to_string()).collect();
    b.reset_history();
    b
}

#[test]
fn new_search_is_inactive() {
    let s = Search::new();
    assert!(!s.is_active());
    assert_eq!(s.pattern(), None);
    assert_eq!(s.current(), None);
}

#[test]
fn set_pattern_makes_active() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    assert!(s.is_active());
    assert_eq!(s.pattern(), Some("foo"));
}

#[test]
fn set_pattern_empty_clears() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    assert!(s.is_active());
    s.set_pattern("", false, false).unwrap();
    assert!(!s.is_active());
}

#[test]
fn invalid_regex_errors() {
    let mut s = Search::new();
    assert!(s.set_pattern("[unclosed", false, false).is_err());
}

#[test]
fn find_next_simple() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo bar", "baz foo"]);
    let result = s.find_next(&b, 0, 0);
    assert_eq!(result, Some((4, 1)));
}

#[test]
fn find_next_within_same_line() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo bar foo"]);
    let result = s.find_next(&b, 0, 0);
    assert_eq!(result, Some((8, 0)));
}

#[test]
fn find_prev_simple() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo", "foo bar", "foo"]);
    let result = s.find_prev(&b, 5, 1);
    assert_eq!(result, Some((0, 1)));
}

#[test]
fn find_next_wraps_to_start() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo", "bar", "foo"]);
    let result = s.find_next_wrap(&b, 3, 2);
    assert_eq!(result, Some((0, 0)));
}

#[test]
fn find_prev_wraps_to_end() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo", "bar", "foo"]);
    let result = s.find_prev_wrap(&b, 0, 0);
    assert_eq!(result, Some((0, 2)));
}

#[test]
fn case_insensitive_by_default() {
    let mut s = Search::new();
    s.set_pattern("FOO", false, false).unwrap();
    let b = buf_with(&["foo"]);
    assert_eq!(s.find_first(&b), Some((0, 0)));
}

#[test]
fn case_sensitive_when_enabled() {
    let mut s = Search::new();
    s.set_pattern("FOO", true, false).unwrap();
    let b = buf_with(&["foo FOO"]);
    assert_eq!(s.find_next(&b, 0, 0), Some((4, 0)));
}

#[test]
fn case_sensitive_overrides_smart_case() {
    let mut s = Search::new();
    s.set_pattern("foo", true, true).unwrap();
    let b = buf_with(&["FOO", "foo"]);
    assert_eq!(s.find_first(&b), Some((0, 1)));
}

#[test]
fn smart_case_uppercase_is_sensitive() {
    let mut s = Search::new();
    s.set_pattern("Foo", false, true).unwrap();
    let b = buf_with(&["foo", "Foo"]);
    assert_eq!(s.find_next(&b, 0, 0), Some((0, 1)));
}

#[test]
fn smart_case_lowercase_is_insensitive() {
    let mut s = Search::new();
    s.set_pattern("foo", false, true).unwrap();
    let b = buf_with(&["FOO"]);
    assert_eq!(s.find_first(&b), Some((0, 0)));
}

#[test]
fn find_first_returns_start() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["bar", "foo", "foo"]);
    assert_eq!(s.find_first(&b), Some((0, 1)));
}

#[test]
fn find_last_returns_end() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo", "foo", "bar"]);
    assert_eq!(s.find_last(&b), Some((0, 1)));
}

#[test]
fn match_count() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo bar foo", "foo"]);
    assert_eq!(s.match_count(&b), 3);
}

#[test]
fn matches_in_line_returns_spans() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let matches = s.matches_in_line("foo bar foo");
    assert_eq!(matches, vec![(0, 3), (8, 11)]);
}

#[test]
fn matches_in_line_empty_when_inactive() {
    let s = Search::new();
    assert_eq!(s.matches_in_line("foo bar"), Vec::<(usize, usize)>::new());
}

#[test]
fn current_updated_on_find() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let b = buf_with(&["foo"]);
    s.find_first(&b);
    assert_eq!(s.current(), Some((0, 0, 3)));
}

#[test]
fn current_invalidated_after_buffer_edit() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    let mut b = buf_with(&["foo bar"]);
    s.find_first(&b);
    assert!(s.current().is_some());
    assert!(s.valid_current(b.version).is_some());
    b.insert_str(0, 0, "x").unwrap();
    assert!(s.valid_current(b.version).is_none());
}

#[test]
fn no_match_returns_none() {
    let mut s = Search::new();
    s.set_pattern("xyz", false, false).unwrap();
    let b = buf_with(&["foo bar"]);
    assert_eq!(s.find_next(&b, 0, 0), None);
}

#[test]
fn clear_resets_state() {
    let mut s = Search::new();
    s.set_pattern("foo", false, false).unwrap();
    s.clear();
    assert!(!s.is_active());
    assert_eq!(s.pattern(), None);
    assert_eq!(s.current(), None);
}

#[test]
fn regex_special_chars() {
    let mut s = Search::new();
    s.set_pattern("[0-9]+", false, false).unwrap();
    let b = buf_with(&["foo 123 bar 456"]);
    assert_eq!(s.find_next(&b, 0, 0), Some((4, 0)));
}

#[test]
fn match_count_zero_when_no_pattern() {
    let s = Search::new();
    let b = buf_with(&["foo"]);
    assert_eq!(s.match_count(&b), 0);
}
