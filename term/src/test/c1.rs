//! Testing C1 control sequences

use super::*;

#[test]
fn test_ind() {
    let mut term = TestTerm::new(4, 4, 0);
    term.print("a\r\nb\x1bD");
    term.assert_cursor_pos(1, 2, None, None);
    assert_visible_contents(&term, file!(), line!(), &["a", "b", "", ""]);
    term.print("\x1bD");
    term.assert_cursor_pos(1, 3, None, None);
    term.print("\x1bD");
    term.assert_cursor_pos(1, 3, None, Some(term.current_seqno() - 1));
    assert_visible_contents(&term, file!(), line!(), &["b", "", "", ""]);
}

#[test]
fn test_nel() {
    let mut term = TestTerm::new(4, 4, 0);
    term.print("a\r\nb\x1bE");
    term.assert_cursor_pos(0, 2, None, None);
    term.print("\x1bE");
    term.assert_cursor_pos(0, 3, None, None);
    term.print("\x1bE");
    term.assert_cursor_pos(0, 3, None, None);
    assert_visible_contents(&term, file!(), line!(), &["b", "", "", ""]);
}

#[test]
fn test_hts() {
    let mut term = TestTerm::new(3, 25, 0);
    term.print("boo");
    term.print("\x1bH\r\n");
    term.assert_cursor_pos(0, 1, None, None);
    term.print("\t");
    term.assert_cursor_pos(3, 1, None, None);
    term.print("\t");
    term.assert_cursor_pos(8, 1, None, None);

    // Check that tabs are expanded if we resize
    term.resize(TerminalSize {
        rows: 4,
        cols: 80,
        pixel_width: 4 * 16,
        pixel_height: 80 * 8,
        dpi: 0,
    });
    term.cup(0, 1);
    term.print("\t");
    term.assert_cursor_pos(3, 1, None, None);
    term.print("\t");
    term.assert_cursor_pos(8, 1, None, None);
    term.print("\t");
    term.assert_cursor_pos(16, 1, None, None);
    term.print("\t");
    term.assert_cursor_pos(24, 1, None, None);
    term.print("\t");
    term.assert_cursor_pos(32, 1, None, None);
}

#[test]
fn test_hts_past_right_edge() {
    // CUP clamps to the right margin but keeps x == cols so that a cursor
    // belonging to a wrapped line isn't forgotten across a resize. HTS at
    // that position must be ignored: there is no tab stop column to set.
    for hts in [&b"\x88"[..], &b"\x1bH"[..]] {
        let mut term = TestTerm::new(3, 25, 0);
        term.print("\x1b[;26H");
        term.assert_cursor_pos(25, 0, None, None);
        term.print(hts);

        // HTS still sets a stop at a column that exists.
        term.cup(2, 0);
        term.print(hts);
        term.cup(0, 0);
        term.print("\t");
        term.assert_cursor_pos(2, 0, None, None);
    }
}

#[test]
fn test_ri() {
    let mut term = TestTerm::new(4, 2, 0);
    term.print("a\r\nb\r\nc\r\nd.");
    assert_visible_contents(&term, file!(), line!(), &["a", "b", "c", "d."]);
    term.assert_cursor_pos(1, 3, None, None);
    term.print("\x1bM");
    term.assert_cursor_pos(1, 2, None, None);
    term.print("\x1bM");
    term.assert_cursor_pos(1, 1, None, None);
    term.print("\x1bM");
    term.assert_cursor_pos(1, 0, None, None);
    let seqno = term.current_seqno();
    term.print("\x1bM");
    term.assert_cursor_pos(1, 0, None, Some(seqno));
    assert_visible_contents(&term, file!(), line!(), &["", "a", "b", "c"]);
}
