use craye::buffer::Buffer;

fn buf_with(lines: &[&str]) -> Buffer {
    let mut b = Buffer::new();
    b.lines = lines.iter().map(|s| (*s).to_string()).collect();
    b.reset_history();
    b
}

#[test]
fn new_buffer_has_one_empty_line() {
    let b = Buffer::new();
    assert_eq!(b.num_lines(), 1);
    assert_eq!(b.line(0), Some(""));
    assert!(!b.dirty);
    assert!(!b.can_undo());
}

#[test]
fn insert_str_at_start() {
    let mut b = Buffer::new();
    let (cx, cy) = b.insert_str(0, 0, "hello").unwrap();
    assert_eq!(b.line(0), Some("hello"));
    assert_eq!((cx, cy), (5, 0));
    assert!(b.dirty);
}

#[test]
fn insert_str_middle() {
    let mut b = buf_with(&["helloworld"]);
    let (cx, _) = b.insert_str(5, 0, " ").unwrap();
    assert_eq!(b.line(0), Some("hello world"));
    assert_eq!(cx, 6);
}

#[test]
fn insert_str_utf8() {
    let mut b = Buffer::new();
    b.insert_str(0, 0, "héllo").unwrap();
    assert_eq!(b.line(0), Some("héllo"));
    assert_eq!(b.line_len(0), 6);
}

#[test]
fn insert_str_rejects_non_boundary() {
    let mut b = buf_with(&["é"]);
    assert!(b.insert_str(1, 0, "x").is_err());
}

#[test]
fn insert_str_empty_is_noop() {
    let mut b = Buffer::new();
    let (cx, cy) = b.insert_str(0, 0, "").unwrap();
    assert_eq!((cx, cy), (0, 0));
    assert!(!b.dirty);
    assert!(!b.can_undo());
}

#[test]
fn insert_str_out_of_range_line() {
    let mut b = Buffer::new();
    assert!(b.insert_str(0, 5, "x").is_err());
}

#[test]
fn insert_str_out_of_range_x() {
    let mut b = buf_with(&["hi"]);
    assert!(b.insert_str(99, 0, "x").is_err());
}

#[test]
fn delete_str_basic() {
    let mut b = buf_with(&["hello world"]);
    let (cx, _) = b.delete_str(5, 0, 6).unwrap();
    assert_eq!(b.line(0), Some("hello"));
    assert_eq!(cx, 5);
}

#[test]
fn delete_str_empty_noop() {
    let mut b = buf_with(&["hello"]);
    let (cx, cy) = b.delete_str(2, 0, 0).unwrap();
    assert_eq!((cx, cy), (2, 0));
    assert!(!b.dirty);
    assert!(!b.can_undo());
}

#[test]
fn delete_str_out_of_bounds() {
    let mut b = buf_with(&["hi"]);
    assert!(b.delete_str(0, 0, 10).is_err());
}

#[test]
fn delete_to_eol_basic() {
    let mut b = buf_with(&["hello world"]);
    b.delete_to_eol(5, 0).unwrap();
    assert_eq!(b.line(0), Some("hello"));
}

#[test]
fn delete_to_eol_at_end_noop() {
    let mut b = buf_with(&["hello"]);
    b.delete_to_eol(5, 0).unwrap();
    assert_eq!(b.line(0), Some("hello"));
    assert!(!b.can_undo());
}

#[test]
fn replace_char_basic() {
    let mut b = buf_with(&["abc"]);
    b.replace_char(1, 0, 'X').unwrap();
    assert_eq!(b.line(0), Some("aXc"));
}

#[test]
fn replace_char_same_noop() {
    let mut b = buf_with(&["abc"]);
    b.replace_char(1, 0, 'b').unwrap();
    assert!(!b.can_undo());
}

#[test]
fn toggle_case_at_upper_to_lower() {
    let mut b = buf_with(&["Abc"]);
    let n = b.toggle_case_at(0, 0).unwrap();
    assert_eq!(b.line(0), Some("abc"));
    assert_eq!(n, 1);
}

#[test]
fn toggle_case_at_lower_to_upper() {
    let mut b = buf_with(&["abc"]);
    b.toggle_case_at(0, 0).unwrap();
    assert_eq!(b.line(0), Some("Abc"));
}

#[test]
fn toggle_case_at_non_letter_noop() {
    let mut b = buf_with(&["1bc"]);
    let n = b.toggle_case_at(0, 0).unwrap();
    assert_eq!(b.line(0), Some("1bc"));
    assert_eq!(n, 1);
    assert!(!b.can_undo());
}

#[test]
fn insert_newline_no_auto_indent() {
    let mut b = buf_with(&["hello world"]);
    b.auto_indent = false;
    let (cx, cy) = b.insert_newline(5, 0).unwrap();
    assert_eq!(b.lines, vec!["hello", " world"]);
    assert_eq!((cx, cy), (0, 1));
}

#[test]
fn insert_newline_with_auto_indent() {
    let mut b = buf_with(&["    hello world"]);
    b.auto_indent = true;
    b.smart_indent = false;
    let (cx, cy) = b.insert_newline(9, 0).unwrap();
    assert_eq!(b.lines, vec!["    hello", "     world"]);
    assert_eq!((cx, cy), (4, 1));
}

#[test]
fn insert_newline_smart_indent_brace() {
    let mut b = buf_with(&["fn main() {"]);
    b.auto_indent = true;
    b.smart_indent = true;
    b.use_tabs = false;
    b.tab_size = 4;
    let (cx, _) = b.insert_newline(11, 0).unwrap();
    assert_eq!(b.lines[1], "    ");
    assert_eq!(cx, 4);
}

#[test]
fn insert_newline_smart_dedent_close_brace() {
    let mut b = buf_with(&["    }"]);
    b.auto_indent = true;
    b.smart_indent = true;
    b.use_tabs = false;
    b.tab_size = 4;
    b.insert_newline(0, 0).unwrap();
    assert_eq!(b.lines[1], "}");
}

#[test]
fn insert_newline_empty_line() {
    let mut b = buf_with(&[""]);
    let (cx, cy) = b.insert_newline(0, 0).unwrap();
    assert_eq!(b.lines, vec!["", ""]);
    assert_eq!((cx, cy), (0, 1));
}

#[test]
fn join_lines_basic() {
    let mut b = buf_with(&["hello", "world"]);
    let (cx, cy) = b.join_lines(1).unwrap();
    assert_eq!(b.lines, vec!["helloworld"]);
    assert_eq!((cx, cy), (5, 0));
}

#[test]
fn join_lines_trims_leading_whitespace() {
    let mut b = buf_with(&["hello", "    world"]);
    b.join_lines(1).unwrap();
    assert_eq!(b.lines, vec!["helloworld"]);
}

#[test]
fn join_lines_at_zero_is_error() {
    let mut b = buf_with(&["hello"]);
    assert!(b.join_lines(0).is_err());
}

#[test]
fn join_lines_out_of_range() {
    let mut b = buf_with(&["hello"]);
    assert!(b.join_lines(5).is_err());
}

#[test]
fn undo_insert_char() {
    let mut b = Buffer::new();
    b.insert_str(0, 0, "hello").unwrap();
    let pos = b.undo().unwrap();
    assert_eq!(pos, Some((0, 0)));
    assert_eq!(b.line(0), Some(""));
}

#[test]
fn redo_insert_char() {
    let mut b = Buffer::new();
    b.insert_str(0, 0, "hello").unwrap();
    b.undo().unwrap();
    let pos = b.redo().unwrap();
    assert_eq!(pos, Some((5, 0)));
    assert_eq!(b.line(0), Some("hello"));
}

#[test]
fn undo_delete() {
    let mut b = buf_with(&["hello world"]);
    b.delete_str(5, 0, 6).unwrap();
    assert_eq!(b.line(0), Some("hello"));
    b.undo().unwrap();
    assert_eq!(b.line(0), Some("hello world"));
}

#[test]
fn undo_stack_cleared_on_new_op() {
    let mut b = Buffer::new();
    b.insert_str(0, 0, "a").unwrap();
    b.insert_str(1, 0, "b").unwrap();
    b.undo().unwrap();
    assert!(b.can_redo());
    b.insert_str(0, 0, "z").unwrap();
    assert!(!b.can_redo());
    assert_eq!(b.line(0), Some("za"));
}

#[test]
fn undo_newline() {
    let mut b = buf_with(&["hello world"]);
    b.insert_newline(5, 0).unwrap();
    assert_eq!(b.lines, vec!["hello", " world"]);
    b.undo().unwrap();
    assert_eq!(b.lines, vec!["hello world"]);
}

#[test]
fn redo_newline() {
    let mut b = buf_with(&["hello world"]);
    b.insert_newline(5, 0).unwrap();
    b.undo().unwrap();
    b.redo().unwrap();
    assert_eq!(b.lines, vec!["hello", " world"]);
}

#[test]
fn undo_join() {
    let mut b = buf_with(&["hello", "world"]);
    b.join_lines(1).unwrap();
    assert_eq!(b.lines, vec!["helloworld"]);
    b.undo().unwrap();
    assert_eq!(b.lines, vec!["hello", "world"]);
}

#[test]
fn undo_empty_returns_none() {
    let mut b = Buffer::new();
    assert_eq!(b.undo().unwrap(), None);
}

#[test]
fn redo_empty_returns_none() {
    let mut b = Buffer::new();
    assert_eq!(b.redo().unwrap(), None);
}

#[test]
fn word_forward_across_lines() {
    let b = buf_with(&["hello world", "foo bar"]);
    assert_eq!(b.word_forward(0, 0), (6, 0));
    assert_eq!(b.word_forward(6, 0), (0, 1));
    assert_eq!(b.word_forward(0, 1), (4, 1));
}

#[test]
fn word_forward_stops_at_punctuation() {
    let b = buf_with(&["foo.bar"]);
    assert_eq!(b.word_forward(0, 0), (3, 0));
}

#[test]
fn word_backward_basic() {
    let b = buf_with(&["hello world"]);
    assert_eq!(b.word_backward(8, 0), (6, 0));
    assert_eq!(b.word_backward(6, 0), (0, 0));
}

#[test]
fn word_backward_across_lines() {
    let b = buf_with(&["hello", "world"]);
    assert_eq!(b.word_backward(0, 1), (0, 0));
}

#[test]
fn word_end_basic() {
    let b = buf_with(&["hello world"]);
    assert_eq!(b.word_end(0, 0), (4, 0));
    assert_eq!(b.word_end(4, 0), (10, 0));
}

#[test]
fn delete_lines_basic() {
    let mut b = buf_with(&["a", "b", "c", "d"]);
    let (deleted, cursor) = b.delete_lines(1, 2, (0, 1)).unwrap();
    assert_eq!(deleted, vec!["b", "c"]);
    assert_eq!(b.lines, vec!["a", "d"]);
    assert_eq!(cursor, (0, 1));
}

#[test]
fn delete_lines_all_becomes_one_empty() {
    let mut b = buf_with(&["a", "b"]);
    b.delete_lines(0, 1, (0, 0)).unwrap();
    assert_eq!(b.lines, vec![""]);
}

#[test]
fn delete_lines_undo() {
    let mut b = buf_with(&["a", "b", "c"]);
    b.delete_lines(0, 1, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["c"]);
    b.undo().unwrap();
    assert_eq!(b.lines, vec!["a", "b", "c"]);
}

#[test]
fn insert_lines_at_basic() {
    let mut b = buf_with(&["a", "c"]);
    b.insert_lines_at(1, &["b".to_string()], (0, 1)).unwrap();
    assert_eq!(b.lines, vec!["a", "b", "c"]);
}

#[test]
fn insert_lines_at_undo() {
    let mut b = buf_with(&["a", "c"]);
    b.insert_lines_at(1, &["b".to_string()], (0, 1)).unwrap();
    b.undo().unwrap();
    assert_eq!(b.lines, vec!["a", "c"]);
}

#[test]
fn yank_lines_returns_range() {
    let b = buf_with(&["a", "b", "c"]);
    assert_eq!(b.yank_lines(1, 2), vec!["b", "c"]);
    assert_eq!(b.yank_lines(2, 1), vec!["b", "c"]);
}

#[test]
fn duplicate_line_basic() {
    let mut b = buf_with(&["hello"]);
    b.duplicate_line(0, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["hello", "hello"]);
}

#[test]
fn move_line_up_basic() {
    let mut b = buf_with(&["a", "b", "c"]);
    let new_y = b.move_line_up(1, (0, 1)).unwrap();
    assert_eq!(b.lines, vec!["b", "a", "c"]);
    assert_eq!(new_y, 0);
}

#[test]
fn move_line_up_at_top_noop() {
    let mut b = buf_with(&["a", "b"]);
    let new_y = b.move_line_up(0, (0, 0)).unwrap();
    assert_eq!(new_y, 0);
    assert!(!b.can_undo());
}

#[test]
fn move_line_down_basic() {
    let mut b = buf_with(&["a", "b", "c"]);
    let new_y = b.move_line_down(0, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["b", "a", "c"]);
    assert_eq!(new_y, 1);
}

#[test]
fn move_line_down_at_bottom_noop() {
    let mut b = buf_with(&["a", "b"]);
    let new_y = b.move_line_down(1, (0, 1)).unwrap();
    assert_eq!(new_y, 1);
    assert!(!b.can_undo());
}

#[test]
fn expand_tabs_all_converts_tabs() {
    let mut b = buf_with(&["\tfoo", "a\tb"]);
    b.tab_size = 4;
    b.expand_tabs_all(4, (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("    foo"));
    assert_eq!(b.line(1), Some("a   b"));
}

#[test]
fn expand_tabs_preserves_visual_cursor() {
    let mut b = buf_with(&["\tfoo"]);
    b.tab_size = 4;
    let (cx, _) = b.expand_tabs_all(4, (1, 0)).unwrap();
    assert_eq!(cx, 4);
}

#[test]
fn retab_all_to_tabs() {
    let mut b = buf_with(&["    foo", "        bar"]);
    b.retab_all(4, true, (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("\tfoo"));
    assert_eq!(b.line(1), Some("\t\tbar"));
}

#[test]
fn retab_all_to_spaces() {
    let mut b = buf_with(&["\tfoo"]);
    b.retab_all(4, false, (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("    foo"));
}

#[test]
fn retab_preserves_visual_cursor() {
    let mut b = buf_with(&["    foo"]);
    b.tab_size = 4;
    let (cx, _) = b.retab_all(4, true, (4, 0)).unwrap();
    assert_eq!(cx, 1);
}

#[test]
fn toggle_comment_single_rs() {
    let mut b = buf_with(&["let x = 1;"]);
    b.toggle_comment(0, 0, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("// let x = 1;"));
    b.toggle_comment(0, 0, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("let x = 1;"));
}

#[test]
fn toggle_comment_python() {
    let mut b = buf_with(&["def f():", "    pass"]);
    b.toggle_comment(0, 1, "test.py", (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["# def f():", "    # pass"]);
    b.toggle_comment(0, 1, "test.py", (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["def f():", "    pass"]);
}

#[test]
fn toggle_comment_preserves_indent() {
    let mut b = buf_with(&["    let x = 1;"]);
    b.toggle_comment(0, 0, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("    // let x = 1;"));
    b.toggle_comment(0, 0, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.line(0), Some("    let x = 1;"));
}

#[test]
fn toggle_comment_mixed_range() {
    let mut b = buf_with(&["// already", "not yet"]);
    b.toggle_comment(0, 1, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["// already", "// not yet"]);
}

#[test]
fn toggle_comment_skips_empty_lines() {
    let mut b = buf_with(&["a", "", "b"]);
    b.toggle_comment(0, 2, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["// a", "", "// b"]);
}

#[test]
fn toggle_comment_all_empty_is_noop() {
    let mut b = buf_with(&["", ""]);
    b.toggle_comment(0, 1, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["", ""]);
    assert!(!b.can_undo());
}

#[test]
fn sort_lines_basic() {
    let mut b = buf_with(&["c", "a", "b"]);
    b.sort_lines(0, 2, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["a", "b", "c"]);
}

#[test]
fn sort_lines_already_sorted_no_undo() {
    let mut b = buf_with(&["a", "b", "c"]);
    b.sort_lines(0, 2, (0, 0)).unwrap();
    assert!(!b.can_undo());
    assert!(!b.dirty);
}

#[test]
fn reverse_lines_basic() {
    let mut b = buf_with(&["a", "b", "c"]);
    b.reverse_lines(0, 2, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["c", "b", "a"]);
}

#[test]
fn upper_case_basic() {
    let mut b = buf_with(&["hello", "world"]);
    b.upper_case(0, 1, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["HELLO", "WORLD"]);
}

#[test]
fn lower_case_basic() {
    let mut b = buf_with(&["HELLO", "WORLD"]);
    b.lower_case(0, 1, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["hello", "world"]);
}

#[test]
fn trim_spaces_basic() {
    let mut b = buf_with(&["hello   ", "world\t\t"]);
    b.trim_spaces(0, 1, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["hello", "world"]);
}

#[test]
fn strip_comments_basic() {
    let mut b = buf_with(&["let a = 1; // comment", "let b = 2;"]);
    b.strip_comments(0, 1, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["let a = 1;", "let b = 2;"]);
}

#[test]
fn strip_comments_inside_string() {
    let mut b = buf_with(&[r#"let url = "http://example.com";"#]);
    b.strip_comments(0, 0, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.line(0), Some(r#"let url = "http://example.com";"#));
}

#[test]
fn strip_comments_inside_string_with_trailing_comment() {
    let mut b = buf_with(&[r#"let url = "http://example.com"; // the URL"#]);
    b.strip_comments(0, 0, "main.rs", (0, 0)).unwrap();
    assert_eq!(b.line(0), Some(r#"let url = "http://example.com";"#));
}

#[test]
fn indent_lines_basic() {
    let mut b = buf_with(&["a", "b"]);
    b.indent_lines(0, 1, 4, false, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["    a", "    b"]);
}

#[test]
fn indent_skips_empty_lines() {
    let mut b = buf_with(&["a", "", "b"]);
    b.indent_lines(0, 2, 4, false, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["    a", "", "    b"]);
}

#[test]
fn indent_with_tabs() {
    let mut b = buf_with(&["a", "b"]);
    b.indent_lines(0, 1, 4, true, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["\ta", "\tb"]);
}

#[test]
fn unindent_spaces() {
    let mut b = buf_with(&["    a", "  b", "c"]);
    b.unindent_lines(0, 2, 4, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["a", "b", "c"]);
}

#[test]
fn unindent_tab() {
    let mut b = buf_with(&["\ta"]);
    b.unindent_lines(0, 0, 4, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["a"]);
}

#[test]
fn block_edit_range_out_of_order() {
    let mut b = buf_with(&["c", "b", "a"]);
    b.sort_lines(2, 0, (0, 0)).unwrap();
    assert_eq!(b.lines, vec!["a", "b", "c"]);
}

#[test]
fn record_block_change_pushes_op() {
    let mut b = buf_with(&["a", "b"]);
    b.record_block_change(
        0,
        vec!["a".to_string(), "b".to_string()],
        vec!["x".to_string(), "y".to_string()],
        (0, 0),
        (0, 0),
    );
    assert!(b.can_undo());
}

#[test]
fn record_block_change_same_is_noop() {
    let mut b = buf_with(&["a", "b"]);
    b.record_block_change(
        0,
        vec!["a".to_string(), "b".to_string()],
        vec!["a".to_string(), "b".to_string()],
        (0, 0),
        (0, 0),
    );
    assert!(!b.can_undo());
}

#[test]
fn undo_restores_cursor() {
    let mut b = Buffer::new();
    b.insert_str(0, 0, "hello").unwrap();
    let _ = b.insert_str(5, 0, " world").unwrap();
    let pos = b.undo().unwrap();
    assert_eq!(pos, Some((5, 0)));
}

#[test]
fn comment_prefix_rust() {
    assert_eq!(craye::buffer::comment_prefix_for("main.rs"), "// ");
}

#[test]
fn comment_prefix_python() {
    assert_eq!(craye::buffer::comment_prefix_for("test.py"), "# ");
}

#[test]
fn comment_prefix_lua() {
    assert_eq!(craye::buffer::comment_prefix_for("init.lua"), "-- ");
}

#[test]
fn comment_prefix_makefile() {
    assert_eq!(craye::buffer::comment_prefix_for("Makefile"), "# ");
}

struct Lcg(u32);
impl Lcg {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        self.0
    }
}

#[test]
#[allow(clippy::many_single_char_names)]
fn fuzz_insert_newline_never_panics() {
    for seed in [1u32, 7, 42, 100, 255, 1000, 7777, 12345, 99999] {
        let mut r = Lcg(seed);
        let num = (r.next() % 6 + 1) as usize;
        let mut lines: Vec<String> = Vec::with_capacity(num);
        for _ in 0..num {
            let indent = (r.next() % 6) as usize;
            let len = (r.next() % 20) as usize;
            let mut s = String::new();
            for _ in 0..indent {
                s.push(if r.next() % 2 == 0 { ' ' } else { '\t' });
            }
            for _ in 0..len {
                match r.next() % 8 {
                    0 => s.push('{'),
                    1 => s.push('}'),
                    2 => s.push('('),
                    3 => s.push(')'),
                    4 => s.push(' '),
                    _ => s.push((b'a' + (r.next() % 26) as u8) as char),
                }
            }
            lines.push(s);
        }
        let strs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let mut b = buf_with(&strs);
        b.auto_indent = r.next() % 2 == 0;
        b.smart_indent = r.next() % 2 == 0;
        b.use_tabs = r.next() % 2 == 0;
        b.tab_size = (r.next() % 8 + 1) as usize;

        for _ in 0..15 {
            let n = b.num_lines();
            let y = (r.next() as usize) % n;
            let line_len = b.line_len(y);
            if line_len == 0 {
                continue;
            }
            let mut x = (r.next() as usize) % line_len;
            let line = b.line(y).unwrap();
            while x > 0 && !line.is_char_boundary(x) {
                x -= 1;
            }
            let _ = b.insert_newline(x, y);
        }
    }
}

#[test]
fn fuzz_strip_comments_never_panics() {
    let filenames = ["main.rs", "test.py", "init.lua", "Makefile", "doc.txt"];
    for seed in [1u32, 7, 42, 100, 255, 1000, 7777] {
        let mut r = Lcg(seed);
        let num = (r.next() % 6 + 1) as usize;
        let mut lines: Vec<String> = Vec::with_capacity(num);
        for _ in 0..num {
            let len = (r.next() % 25) as usize;
            let mut s = String::new();
            for _ in 0..len {
                match r.next() % 10 {
                    0 => s.push('/'),
                    1 => s.push('#'),
                    2 => s.push('-'),
                    3 => s.push('"'),
                    4 => s.push('\''),
                    5 => s.push(' '),
                    6 => s.push(';'),
                    _ => s.push((b'a' + (r.next() % 26) as u8) as char),
                }
            }
            lines.push(s);
        }
        let strs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let mut b = buf_with(&strs);
        let fname = filenames[(r.next() as usize) % filenames.len()];
        let n = b.num_lines();
        let sy = (r.next() as usize) % n;
        let ey = (r.next() as usize) % n;
        let _ = b.strip_comments(sy, ey, fname, (0, 0));
    }
}

#[test]
fn fuzz_delete_lines_never_panics() {
    for seed in [1u32, 7, 42, 100, 255, 1000, 7777, 99999] {
        let mut r = Lcg(seed);
        let num = (r.next() % 6 + 1) as usize;
        let lines: Vec<String> = (0..num)
            .map(|i| {
                let len = (r.next() % 12) as usize;
                let mut s = format!("l{}_", i);
                for _ in 0..len {
                    s.push((b'a' + (r.next() % 26) as u8) as char);
                }
                s
            })
            .collect();
        let strs: Vec<&str> = lines.iter().map(String::as_str).collect();
        let mut b = buf_with(&strs);
        for _ in 0..10 {
            let n = b.num_lines();
            if n == 0 {
                break;
            }
            let sy = (r.next() as usize) % n;
            let ey = (r.next() as usize) % n;
            let _ = b.delete_lines(sy, ey, (0, 0));
        }
        while b.can_undo() {
            let _ = b.undo();
        }
    }
}
