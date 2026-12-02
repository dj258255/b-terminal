//! 저장 커서(DECSC·SCOSC)가 줄바꿈 대기인 채로 창 폭을 넓혔다 도로 줄여도 대기를 지키는가(#1047).
//!
//! kitty a140a5f6("Preserve pending wrap of cursors across resizes", 2026-12-02)의 시험 입력을 따랐다(동작만 견주고 코드는 옮기지 않음).
//! 저장하지 않은 커서와 1049 대체 화면은 이미 지킨다. 저장 커서는 넓힐 때 대기를 풀고 한 칸 오른쪽으로 가는데(Ghostty와 같음),
//! 도로 줄일 때 그 자리가 줄 끝 바로 다음 칸이 되어도 대기로 되돌리지 않아 되돌린 뒤 첫 글자가 마지막 칸을 덮어썼다.

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line};
use alacritty_terminal::term::cell::Flags;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;
use std::sync::mpsc;
use std::time::Duration;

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

struct T {
    term: Term<VoidListener>,
    parser: Processor,
}

impl T {
    fn new(cols: usize, rows: usize, history: usize) -> Self {
        let cfg = Config {
            scrolling_history: history,
            ..Config::default()
        };
        T {
            term: Term::new(cfg, &Dims(cols, rows), VoidListener),
            parser: Processor::new(),
        }
    }
    fn feed(&mut self, s: &str) {
        self.parser.advance(&mut self.term, s.replace('\n', "\r\n").as_bytes());
    }
    /// 크기를 바꾼다. 끝나지 않으면(옛 엔진은 1열 + 넓은 글자에서 CPU 100%로 돌며 메모리를 먹었다) 2초 뒤 실패로 알린다
    fn resize(self, cols: usize, rows: usize) -> T {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let mut t = self;
            t.term.resize(Dims(cols, rows));
            let _ = tx.send(t);
        });
        rx.recv_timeout(Duration::from_secs(2))
            .unwrap_or_else(|_| panic!("resize({cols}x{rows})가 2초 안에 끝나지 않았다"))
    }
    fn lines(&self, from: i32, to: i32) -> String {
        let g = self.term.grid();
        let mut lines: Vec<String> = Vec::new();
        for r in from..to {
            let mut s = String::new();
            for c in 0..self.term.columns() {
                let cell = &g[Line(r)][Column(c)];
                if cell
                    .flags
                    .intersects(Flags::WIDE_CHAR_SPACER | Flags::LEADING_WIDE_CHAR_SPACER)
                {
                    continue;
                }
                s.push(cell.c);
            }
            lines.push(s.trim_end().to_string());
        }
        while lines.last().is_some_and(|l| l.is_empty()) {
            lines.pop();
        }
        lines.join("\n")
    }
    fn cur(&self) -> (usize, usize) {
        let p = self.term.grid().cursor.point;
        (p.column.0, p.line.0 as usize)
    }
}

const SAVES: [(&str, &str); 2] = [("\x1b7", "\x1b8"), ("\x1b[s", "\x1b[u")];

/// 6열에서 줄 끝 대기로 저장 → 7열 → 6열 → 되돌리고 `!`: `!`는 다음 줄에 간다
#[test]
fn saved_pending_wrap_survives_grow_then_shrink() {
    for (save, restore) in SAVES {
        let mut t = T::new(6, 3, 100);
        t.feed(&format!("violet{save}\x1b[2;1H"));
        let mut t = t.resize(7, 3).resize(6, 3);
        t.feed(&format!("{restore}!"));
        assert_eq!(t.lines(0, 3), "violet\n!", "저장 {save:?}");
        assert_eq!(t.cur(), (1, 1), "저장 {save:?}");
    }
}

/// 넓은 글자로 끝난 줄도 같다(지금까지는 넓은 글자의 반을 덮어써 글자가 깨졌다)
#[test]
fn saved_pending_wrap_after_wide_char_survives_grow_then_shrink() {
    for (save, restore) in SAVES {
        let mut t = T::new(6, 3, 100);
        t.feed(&format!("viol中{save}\x1b[2;1H"));
        let mut t = t.resize(7, 3).resize(6, 3);
        t.feed(&format!("{restore}!"));
        assert_eq!(t.lines(0, 3), "viol中\n!", "저장 {save:?}");
    }
}

/// 대기가 아니던 저장 커서(위치 지정으로 마지막 칸)는 그대로 마지막 칸을 덮어쓴다
#[test]
fn saved_cursor_without_pending_wrap_stays_on_last_column() {
    for (save, restore) in SAVES {
        let mut t = T::new(6, 3, 100);
        t.feed(&format!("violet\x1b[1;6H{save}\x1b[2;1H"));
        let mut t = t.resize(7, 3).resize(6, 3);
        t.feed(&format!("{restore}!"));
        assert_eq!(t.lines(0, 3), "viole!", "저장 {save:?}");
    }
}

/// 3열로 줄이면 다시 흘린 끝에서 대기: `vio`/`let`/`!`
#[test]
fn saved_pending_wrap_survives_shrink_with_reflow() {
    for (save, restore) in SAVES {
        let mut t = T::new(6, 3, 100);
        t.feed(&format!("violet{save}\x1b[2;1H"));
        let mut t = t.resize(3, 3);
        t.feed(&format!("{restore}!"));
        assert_eq!(t.lines(0, 3), "vio\nlet\n!", "저장 {save:?}");
    }
}

/// 저장하지 않은 커서는 이미 지킨다(견줌)
#[test]
fn live_pending_wrap_survives_grow_then_shrink() {
    let mut t = T::new(6, 3, 100);
    t.feed("violet");
    let mut t = t.resize(7, 3).resize(6, 3);
    t.feed("!");
    assert_eq!(t.lines(0, 3), "violet\n!");
}
