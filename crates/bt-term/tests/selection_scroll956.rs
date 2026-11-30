//! 화면 일부만 스크롤될 때의 고르기(#956). 기준: kitty 668c77f(`index_selection`, `test_selection_during_partial_scroll`).
//! 규칙: 제자리 줄의 고르기는 그대로, 움직이는 줄의 고르기(스크롤백으로 들어가는 줄 포함)는 글을 따라가고,
//! 움직이는 줄과 제자리 줄에 걸치거나 버려지는 줄 위의 고르기는 지운다. 엔진(`Term`)을 직접 만들어 PTY를 열지 않는다
//!
//! 한 가지 다름: kitty의 `CSI n + T`(스크롤백에서 줄을 끌어옴)는 우리 엔진에 없어 옮기지 않았다. SD·IL은 스크롤백을 건드리지 않는다

use alacritty_terminal::event::EventListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point, Side};
use alacritty_terminal::selection::{Selection, SelectionType};
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;

struct Dims(usize, usize);
impl Dimensions for Dims {
    fn total_lines(&self) -> usize {
        self.1
    }
    fn screen_lines(&self) -> usize {
        self.1
    }
    fn columns(&self) -> usize {
        self.0
    }
}

#[derive(Clone, Copy)]
struct Quiet;
impl EventListener for Quiet {}

struct T {
    term: Term<Quiet>,
    parser: Processor,
}

const FILL: &str = "11111\r\n22222\r\n33333\r\n44444\r\n55555\r\n66666";

impl T {
    fn new(history: usize) -> Self {
        let config = Config {
            scrolling_history: history,
            ..Config::default()
        };
        T {
            term: Term::new(config, &Dims(10, 6), Quiet),
            parser: Processor::new(),
        }
    }
    fn feed(&mut self, s: &str) -> &mut Self {
        self.parser.advance(&mut self.term, s.as_bytes());
        self
    }
    /// 줄 `start`부터 `end`까지(줄 전체)를 고른다
    fn select(&mut self, start: i32, end: i32) -> &mut Self {
        let mut s = Selection::new(SelectionType::Simple, Point::new(Line(start), Column(0)), Side::Left);
        s.update(Point::new(Line(end), Column(9)), Side::Right);
        self.term.selection = Some(s);
        self
    }
    fn text(&self) -> Option<String> {
        self.term.selection_to_string()
    }
}

/// kitty `screen(start, end, alt)`와 `check(...)`: 채우고, 고르고, 스크롤 바이트를 보낸 뒤 글이 그대로인지(`kept`) 지워졌는지 본다
fn check(start: i32, end: i32, scroll: &str, kept: bool, alt: bool) -> T {
    let mut t = T::new(100);
    if alt {
        t.feed("\x1b[?1049h");
    }
    t.feed(FILL).select(start, end);
    let before = t.text();
    assert!(before.is_some(), "고르기가 있어야 시험이 뜻이 있다");
    t.feed(scroll);
    assert_eq!(
        t.text(),
        if kept { before } else { None },
        "줄 {start}..{end}, 보낸 것 {scroll:?}, 대체 화면 {alt}"
    );
    t
}

/// 스크롤백으로 한 줄 밀며 고정 영역을 아래에 둔다(OpenAI 에이전트 CLI가 입력 칸 위에 출력을 붙이는 모양)
const APPEND_HISTORY: &str = "\x1b[1;3r\x1b[3;1H\x1bDnew\x1b[r";

#[test]
fn up_via_history_keeps_every_single_row_on_its_text() {
    for row in 0..6 {
        check(row, row, APPEND_HISTORY, true, false);
    }
}

#[test]
fn spanning_moving_and_stationary_rows_is_cleared_when_going_into_history() {
    check(0, 2, APPEND_HISTORY, true, false);
    check(2, 3, APPEND_HISTORY, false, false);
}

#[test]
fn a_selection_moved_into_the_scrollback_keeps_following_its_text() {
    let mut t = check(1, 1, APPEND_HISTORY, true, false);
    t.feed("\x1b[6;1H\x1bD");
    assert_eq!(t.text().as_deref(), Some("22222"));
}

#[test]
fn region_not_at_top_scroll_up_discards_its_top_row() {
    for alt in [false, true] {
        for row in 0..6 {
            check(row, row, "\x1b[2;5r\x1b[1S", row != 1, alt);
        }
    }
}

#[test]
fn region_scroll_down_discards_its_bottom_row() {
    for alt in [false, true] {
        for row in 0..6 {
            check(row, row, "\x1b[3;5r\x1b[1T", row != 4, alt);
        }
        for (start, end, kept) in [(1, 2, false), (4, 5, false), (2, 3, true), (0, 1, true)] {
            check(start, end, "\x1b[3;5r\x1b[1T", kept, alt);
        }
    }
}

#[test]
fn reverse_index_at_region_top_discards_its_bottom_row() {
    for alt in [false, true] {
        for row in 0..6 {
            check(row, row, "\x1b[2;4r\x1b[2;1H\x1bM", row != 3, alt);
        }
    }
}

#[test]
fn full_screen_scroll_down_discards_the_bottom_row() {
    for alt in [false, true] {
        for row in 0..6 {
            check(row, row, "\x1b[1T", row != 5, alt);
        }
    }
}

#[test]
fn alt_screen_has_no_scrollback_so_scroll_up_discards_the_top_row() {
    for row in 0..6 {
        check(row, row, "\x1b[1;4r\x1b[1S", row != 0, true);
        check(row, row, "\x1b[1S", row != 0, true);
    }
}

#[test]
fn insert_and_delete_lines_follow_the_same_rule() {
    // IL: 커서 줄(3번째)부터 영역 끝(5번째)까지 아래로, 5번째 줄이 버려진다
    for row in 0..6 {
        check(row, row, "\x1b[3;5r\x1b[3;1H\x1b[1L", row != 4, false);
    }
    // DL: 커서 줄이 버려지고 아래가 올라온다. 스크롤백은 만들지 않는다
    for row in 0..6 {
        check(row, row, "\x1b[2;5r\x1b[3;1H\x1b[1M", row != 2, false);
    }
    // 위 여백이 맨 위여도 DL은 스크롤백으로 보내지 않으므로 맨 윗줄 고르기가 영역 안에서 버려진다
    for row in 0..6 {
        check(row, row, "\x1b[1;4r\x1b[1;1H\x1b[1M", row != 0, false);
    }
}

fn scrolled_history_term() -> T {
    // 8줄을 찍어 'aaaaa'(-2)와 'bbbbb'(-1)가 스크롤백에 들어가 있다
    let mut t = T::new(100);
    t.feed("aaaaa\r\nbbbbb\r\n").feed(FILL);
    t.select(-2, -2);
    assert_eq!(t.text().as_deref(), Some("aaaaa"));
    t
}

#[test]
fn selection_in_a_scrollback_that_does_not_move_stays_on_its_text() {
    for scroll in [
        "\x1b[H\x1bM",
        "\x1b[1T",
        "\x1b[3;5r\x1b[1T",
        "\x1b[2T",
        "\x1b[3;5r\x1b[3;1H\x1b[1L",
        "\x1b[2;5r\x1b[1M",
    ] {
        let mut t = scrolled_history_term();
        t.feed(scroll);
        assert_eq!(t.text().as_deref(), Some("aaaaa"), "보낸 것 {scroll:?}");
    }
}

#[test]
fn selection_spanning_scrollback_and_screen_is_cleared_when_only_the_screen_moves() {
    for scroll in ["\x1b[H\x1bM", "\x1b[1T"] {
        let mut t = scrolled_history_term();
        t.select(-1, 0);
        assert!(t.text().is_some());
        t.feed(scroll);
        assert_eq!(t.text(), None, "보낸 것 {scroll:?}");
    }
}

#[test]
fn selection_in_the_scrollback_follows_when_new_lines_enter_it() {
    let mut t = scrolled_history_term();
    t.feed("\x1b[6;1H\r\n\r\n");
    assert_eq!(t.text().as_deref(), Some("aaaaa"));
}

#[test]
fn oldest_scrollback_row_dropped_by_the_limit_clears_the_selection() {
    // 스크롤백 한도 2줄: 맨 위 줄이 밀려 나가면 그 줄 위의 고르기가 옆 줄 글로 옮겨 가면 안 된다
    let mut t = T::new(2);
    t.feed("aaaaa\r\nbbbbb\r\n").feed(FILL);
    t.select(-2, -2);
    assert_eq!(t.text().as_deref(), Some("aaaaa"));
    t.feed("\r\n");
    assert_eq!(t.text(), None);
    assert!(t.term.selection.is_none(), "범위를 벗어난 고르기를 남기지 않는다");
    // 밀려 나가지 않는 줄은 글을 따라간다
    let mut t = T::new(2);
    t.feed("aaaaa\r\nbbbbb\r\n").feed(FILL);
    t.select(-1, -1);
    t.feed("\r\n");
    assert_eq!(t.text().as_deref(), Some("bbbbb"));
}

#[test]
fn an_empty_selection_follows_its_text_and_can_be_extended() {
    let mut t = T::new(100);
    t.feed(FILL);
    t.term.selection = Some(Selection::new(
        SelectionType::Simple,
        Point::new(Line(2), Column(0)),
        Side::Left,
    ));
    t.feed("\x1b[2;5r\x1b[1S");
    t.term
        .selection
        .as_mut()
        .unwrap()
        .update(Point::new(Line(1), Column(9)), Side::Right);
    assert_eq!(t.text().as_deref(), Some("33333"));
}

#[test]
fn scroll_with_left_right_margins_clears_only_selections_touching_the_moved_rows() {
    // DECSLRM(#311): 한 줄의 일부만 움직이므로 줄 단위로 따라갈 수 없다. 움직이는 줄에 걸친 고르기는 지우고 바깥 줄은 둔다
    for row in 0..6 {
        let mut t = T::new(100);
        t.feed("\x1b[?69h").feed(FILL).select(row, row);
        let before = t.text();
        t.feed("\x1b[3;5r\x1b[3;8s\x1b[3;3H\x1b[1S");
        let kept = !(2..=4).contains(&row);
        assert_eq!(t.text(), if kept { before } else { None }, "줄 {row}");
    }
}
