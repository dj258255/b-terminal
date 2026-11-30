//! Ghostty v1.4.0 OSC 파서 단위 시험(`src/terminal/osc/parsers/*.zig`)을 같은 바이트로 우리 엔진에 먹여 견준다(#760).
//! PTY는 열지 않는다. 세션의 읽기 스레드와 같은 길(스캐너가 신호를 뽑고, 나머지는 VT 엔진이 처리)을 `Rig`로 되풀이한다.

use std::sync::Arc;

use alacritty_terminal::event::{Event as VtEvent, EventListener};
use alacritty_terminal::grid::Dimensions;
use alacritty_terminal::index::{Column, Line, Point};
use alacritty_terminal::term::{Config, Osc52, Term};
use alacritty_terminal::vte::ansi::{Processor, Rgb};
use bt_term::notify::{Scanner, Signal};
use bt_term::osc133::{Action, SemanticPrompt};
use parking_lot::Mutex;

struct Dims;
impl Dimensions for Dims {
    fn total_lines(&self) -> usize {
        10
    }
    fn screen_lines(&self) -> usize {
        10
    }
    fn columns(&self) -> usize {
        40
    }
}

/// 엔진이 앱에 보내는 사건을 글로 적어 둔다
#[derive(Clone, Default)]
struct Cap(Arc<Mutex<Vec<String>>>);

impl EventListener for Cap {
    fn send_event(&self, event: VtEvent) {
        let s = match event {
            VtEvent::Title(t) => format!("title({t})"),
            VtEvent::ResetTitle => "title-reset".to_string(),
            VtEvent::ClipboardStore(_, t) => format!("clip-store({t})"),
            // 읽기: 클립보드 글이 `TEXT`라고 치고 답 바이트를 적는다
            VtEvent::ClipboardLoad(_, f) => f("TEXT"),
            // 색 질의: 프로그램이 정한 색이 없으면 (1,2,3)으로 답한다. 답 바이트를 그대로 적는다
            VtEvent::ColorRequest(i, set, _, f) => {
                let c = set.unwrap_or(Rgb { r: 1, g: 2, b: 3 });
                {
                    let _ = i;
                    f(c)
                }
            }
            VtEvent::PtyWrite(t) => t,
            _ => return,
        };
        self.0.lock().push(s);
    }
}

struct Rig {
    term: Term<Cap>,
    parser: Processor,
    scanner: Scanner,
    cap: Cap,
    sigs: Vec<Signal>,
}

impl Rig {
    fn new(osc52: Osc52) -> Self {
        let cap = Cap::default();
        let config = Config {
            osc52,
            kitty_keyboard: true,
            ..Config::default()
        };
        Self {
            term: Term::new(config, &Dims, cap.clone()),
            parser: Processor::new(),
            scanner: Scanner::default(),
            cap,
            sigs: Vec::new(),
        }
    }

    /// `Emulator::feed`와 같은 차례: 스캐너가 신호 끝에서 자르고, 그 앞까지 VT 엔진에 먹인다
    fn feed(&mut self, bytes: &[u8]) {
        let mut pos = 0;
        for (end, sig) in self.scanner.feed_at(bytes) {
            let end = end.min(bytes.len());
            self.parser.advance(&mut self.term, &bytes[pos..end]);
            pos = end;
            self.sigs.push(sig);
        }
        self.parser.advance(&mut self.term, &bytes[pos..]);
    }

    fn events(&self) -> Vec<String> {
        self.cap.0.lock().clone()
    }

    fn palette(&self, i: usize) -> Option<(u8, u8, u8)> {
        self.term.colors()[i].map(|c| (c.r, c.g, c.b))
    }

    /// 첫 칸의 링크 `(id, uri)`
    fn link0(&self) -> Option<(String, String)> {
        let cell = &self.term.grid()[Point::new(Line(0), Column(0))];
        cell.hyperlink().map(|h| (h.id().to_string(), h.uri().to_string()))
    }
}

fn osc(body: &str, term: &str) -> Vec<u8> {
    format!("\x1b]{body}{term}").into_bytes()
}

const ST: &str = "\x1b\\";
const BEL: &str = "\x07";

/// 글에서 눈에 안 보이는 바이트를 읽을 수 있게 바꾼다
fn esc(s: &str) -> String {
    s.replace('\x1b', "\\e").replace('\x07', "\\a")
}

fn sp_str(sp: &SemanticPrompt) -> String {
    let a = match sp.action {
        Action::FreshLine => 'L',
        Action::FreshLineNewPrompt => 'A',
        Action::NewCommand => 'N',
        Action::PromptStart => 'P',
        Action::EndPromptStartInput => 'B',
        Action::EndPromptStartInputTerminateEol => 'I',
        Action::EndInputStartOutput => 'C',
        Action::EndCommand => 'D',
    };
    let mut s = format!("sp[{a}");
    if let Some(v) = &sp.aid {
        s += &format!(" aid={v}");
    }
    if let Some(v) = sp.kind {
        s += &format!(" k={v:?}");
    }
    if let Some(v) = sp.redraw {
        s += &format!(" redraw={v:?}");
    }
    if let Some(v) = sp.click_events {
        s += &format!(" click_events={v:?}");
    }
    if let Some(v) = sp.cl {
        s += &format!(" cl={v:?}");
    }
    if let Some(v) = sp.exit_code {
        s += &format!(" exit={v}");
    }
    s + "]"
}

fn sig_str(s: &Signal) -> Option<String> {
    Some(match s {
        Signal::Notify(n) => format!("notify[{}|{}]", n.title, n.body),
        Signal::Progress { state, percent } => {
            format!(
                "progress[{state},{}]",
                percent.map_or("-".to_string(), |p| p.to_string())
            )
        }
        Signal::Cwd { host, path } => format!("cwd[{host}|{}]", path.display()),
        Signal::CwdReset => "cwd-reset".to_string(),
        Signal::Semantic(sp) => sp_str(sp),
        // 133의 옛 표지는 `Semantic`과 같은 OSC에서 함께 나오므로 따로 적지 않는다
        Signal::Prompt(_) => return None,
        Signal::MouseShape(Some(m)) => format!("shape[{m:?}]"),
        Signal::MouseShape(None) => "shape-reset".to_string(),
        Signal::KittyColor { requests, bel } => format!("kcolor[{requests:?}|bel={bel}]"),
        Signal::KittyClipboard { packet, bel } => format!("kclip[{packet}|bel={bel}]"),
        Signal::KittyNotifyReply(b) => format!("reply[{}]", esc(&String::from_utf8_lossy(b))),
        Signal::ProgramStatus(r) => format!("ps[{r:?}]"),
        Signal::ProgramStatusQuery { bel } => format!("ps-query[bel={bel}]"),
        other => format!("{other:?}"),
    })
}

fn pal_str(r: &Rig) -> Option<String> {
    let name = |i: usize| match i {
        256 => "fg".to_string(),
        257 => "bg".to_string(),
        258 => "cur".to_string(),
        i => i.to_string(),
    };
    let v: Vec<String> = (0..259)
        .filter_map(|i| {
            r.palette(i)
                .map(|c| format!("{}=#{:02x}{:02x}{:02x}", name(i), c.0, c.1, c.2))
        })
        .collect();
    (!v.is_empty()).then(|| format!("pal[{}]", v.join(" ")))
}

fn event_str(e: &str) -> String {
    // 클립보드 읽기 답과 색 질의 답은 눈에 보이게 적는다
    esc(e)
}

/// 먹인 뒤의 관찰: 신호, 엔진 사건, 바뀐 팔레트를 `, `로 이은 글. 아무것도 없으면 빈 글
fn observe(r: &Rig) -> String {
    let mut v: Vec<String> = r.sigs.iter().filter_map(sig_str).collect();
    v.extend(r.events().iter().map(|e| event_str(e)));
    v.extend(pal_str(r));
    v.join(", ")
}

fn run_with(osc52: Osc52, chunks: &[Vec<u8>]) -> Rig {
    let mut r = Rig::new(osc52);
    for c in chunks {
        r.feed(c);
    }
    r
}

/// `OSC body ST`를 먹이고 관찰한다
fn obs(body: &str) -> String {
    observe(&run_with(Osc52::CopyPaste, &[osc(body, ST)]))
}

fn obs_bel(body: &str) -> String {
    observe(&run_with(Osc52::CopyPaste, &[osc(body, BEL)]))
}

// ---------- 결과 기록(표) ----------

/// 환경 변수 `OSC_TABLE`이 있으면 시험마다 한 줄(`파일\t줄\t이름\t분류\t설명`)을 덧붙인다
fn record(file: &str, line: u32, name: &str, class: &str, note: &str) {
    use std::io::Write;
    if let Ok(path) = std::env::var("OSC_TABLE") {
        // 시험 스레드가 함께 쓰므로 한 줄을 한 번에 쓴다
        let row = format!("{file}\t{line}\t{name}\t{class}\t{note}\n");
        if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = f.write_all(row.as_bytes());
        }
    }
}

/// 같음: Ghostty 시험의 기대와 우리 관찰이 같다
fn same(file: &str, line: u32, name: &str, got: String, want: &str) {
    assert_eq!(got, want, "{file}:{line} {name}");
    record(file, line, name, "같음", "");
}

/// 다름: Ghostty 기대(`ghostty`)와 우리 동작(`want`)이 다르고 두기로 했다(이유는 `why`)
fn differs(file: &str, line: u32, name: &str, got: String, want: &str, ghostty: &str, why: &str) {
    assert_eq!(got, want, "{file}:{line} {name}");
    record(
        file,
        line,
        name,
        "다름(둠)",
        &format!("Ghostty: {ghostty}; 이유: {why}"),
    );
}

/// 옮길 수 없음
fn skip(file: &str, line: u32, name: &str, why: &str) {
    record(file, line, name, "옮길 수 없음", why);
}

macro_rules! t {
    ($f:expr, $l:expr, $n:expr, $body:expr, $want:expr) => {
        same($f, $l, $n, obs($body), $want)
    };
}

// ---------- OSC 9(osc9.zig) ----------

const F9: &str = "osc9.zig";

#[test]
fn osc9_notifications_and_conemu_fallbacks() {
    // ConEmu 명령(sleep·message box·tab title·wait·guimacro·run process·환경 변수·xterm emulation·comment)은 Ghostty 앱이
    // 처리기로 넘기지 않고 버린다(stream.zig 2957~2967줄). 우리도 아무것도 하지 않는다(관찰이 빈 글)
    t!(
        F9,
        289,
        "OSC 9: numeric fields reject digit separators (sleep)",
        "9;1;4_2",
        ""
    );
    t!(
        F9,
        289,
        "OSC 9: numeric fields reject digit separators (progress)",
        "9;4;1;4_2",
        "progress[1,-]"
    );
    t!(
        F9,
        303,
        "OSC 9: show desktop notification",
        "9;Hello world",
        "notify[|Hello world]"
    );
    t!(
        F9,
        317,
        "OSC 9: show single character desktop notification",
        "9;H",
        "notify[|H]"
    );
    t!(F9, 331, "OSC 9;1: ConEmu sleep", "9;1;420", "");
    t!(
        F9,
        345,
        "OSC 9;1: ConEmu sleep with no value default to 100ms",
        "9;1;",
        ""
    );
    t!(F9, 359, "OSC 9;1: conemu sleep cannot exceed 10000ms", "9;1;12345", "");
    t!(F9, 373, "OSC 9;1: conemu sleep invalid input", "9;1;foo", "");
    t!(
        F9,
        387,
        "OSC 9;1: conemu sleep -> desktop notification 1",
        "9;1",
        "notify[|1]"
    );
    t!(
        F9,
        401,
        "OSC 9;1: conemu sleep -> desktop notification 2",
        "9;1a",
        "notify[|1a]"
    );
    t!(F9, 415, "OSC 9;2: ConEmu message box", "9;2;hello world", "");
    t!(
        F9,
        428,
        "OSC 9;2: ConEmu message box invalid input",
        "9;2",
        "notify[|2]"
    );
    t!(F9, 441, "OSC 9;2: ConEmu message box empty message", "9;2;", "");
    t!(
        F9,
        454,
        "OSC 9;2: ConEmu message box spaces only message",
        "9;2;   ",
        ""
    );
    t!(
        F9,
        467,
        "OSC 9;2: message box -> desktop notification 1",
        "9;2",
        "notify[|2]"
    );
    t!(
        F9,
        481,
        "OSC 9;2: message box -> desktop notification 2",
        "9;2a",
        "notify[|2a]"
    );
    t!(F9, 495, "OSC 9;3: ConEmu change tab title", "9;3;foo bar", "");
    t!(F9, 508, "OSC 9;3: ConEmu change tab title reset", "9;3;", "");
    t!(F9, 522, "OSC 9;3: ConEmu change tab title spaces only", "9;3;   ", "");
    t!(
        F9,
        536,
        "OSC 9;3: change tab title -> desktop notification 1",
        "9;3",
        "notify[|3]"
    );
    t!(
        F9,
        550,
        "OSC 9;3: message box -> desktop notification 2",
        "9;3a",
        "notify[|3a]"
    );
    t!(F9, 564, "OSC 9;4: ConEmu progress set", "9;4;1;100", "progress[1,100]");
    t!(
        F9,
        578,
        "OSC 9;4: ConEmu progress set overflow",
        "9;4;1;900",
        "progress[1,100]"
    );
    t!(
        F9,
        592,
        "OSC 9;4: ConEmu progress set single digit",
        "9;4;1;9",
        "progress[1,9]"
    );
    t!(
        F9,
        606,
        "OSC 9;4: ConEmu progress set double digit",
        "9;4;1;94",
        "progress[1,94]"
    );
    t!(
        F9,
        620,
        "OSC 9;4: ConEmu progress set extra semicolon ignored",
        "9;4;1;100",
        "progress[1,100]"
    );
    t!(
        F9,
        634,
        "OSC 9;4: ConEmu progress remove with no progress",
        "9;4;0;",
        "progress[0,-]"
    );
    t!(
        F9,
        648,
        "OSC 9;4: ConEmu progress remove with double semicolon",
        "9;4;0;;",
        "progress[0,-]"
    );
    t!(
        F9,
        662,
        "OSC 9;4: ConEmu progress remove ignores progress",
        "9;4;0;100",
        "progress[0,-]"
    );
    t!(
        F9,
        676,
        "OSC 9;4: ConEmu progress remove extra semicolon",
        "9;4;0;100;",
        "progress[0,-]"
    );
    t!(F9, 689, "OSC 9;4: ConEmu progress error", "9;4;2", "progress[2,-]");
    t!(
        F9,
        703,
        "OSC 9;4: ConEmu progress error with progress",
        "9;4;2;100",
        "progress[2,100]"
    );
    t!(F9, 717, "OSC 9;4: progress pause", "9;4;4", "progress[4,-]");
    t!(
        F9,
        731,
        "OSC 9;4: ConEmu progress pause with progress",
        "9;4;4;100",
        "progress[4,100]"
    );
    t!(
        F9,
        745,
        "OSC 9;4: progress -> desktop notification 1",
        "9;4",
        "notify[|4]"
    );
    t!(
        F9,
        759,
        "OSC 9;4: progress -> desktop notification 2",
        "9;4;",
        "notify[|4;]"
    );
    t!(
        F9,
        773,
        "OSC 9;4: progress -> desktop notification 3",
        "9;4;5",
        "notify[|4;5]"
    );
    t!(
        F9,
        787,
        "OSC 9;4: progress -> desktop notification 4",
        "9;4;5a",
        "notify[|4;5a]"
    );
    t!(F9, 801, "OSC 9;5: ConEmu wait input", "9;5", "");
    t!(
        F9,
        813,
        "OSC 9;5: ConEmu wait ignores trailing characters",
        "9;5;foo",
        ""
    );
    t!(F9, 825, "OSC 9;6: ConEmu guimacro 1", "9;6;a", "");
    t!(F9, 839, "OSC: 9;6: ConEmu guimacro 2", "9;6;ab", "");
    t!(
        F9,
        853,
        "OSC: 9;6: ConEmu guimacro 3 incomplete -> desktop notification",
        "9;6",
        "notify[|6]"
    );
    t!(F9, 867, "OSC: 9;7: ConEmu run process 1", "9;7;ab", "");
    t!(F9, 881, "OSC: 9;7: ConEmu run process 2", "9;7;", "");
    t!(
        F9,
        895,
        "OSC: 9;7: ConEmu run process incomplete -> desktop notification",
        "9;7",
        "notify[|7]"
    );
    t!(F9, 909, "OSC: 9;8: ConEmu output environment variable 1", "9;8;ab", "");
    t!(F9, 923, "OSC: 9;8: ConEmu output environment variable 2", "9;8;", "");
    t!(
        F9,
        937,
        "OSC: 9;8: ConEmu output environment variable incomplete -> desktop notification",
        "9;8",
        "notify[|8]"
    );
    // 9;9;경로는 report_pwd다. 값 `ab`는 file URL이 아니라 Ghostty `reportPwd`가 버린다(stream_handler.zig 1542줄)
    t!(F9, 951, "OSC: 9;9: ConEmu set current working directory", "9;9;ab", "");
    t!(
        F9,
        951,
        "OSC: 9;9: (추가) 같은 길의 올바른 file URL",
        "9;9;file:///tmp/x",
        "cwd[|/tmp/x]"
    );
    t!(
        F9,
        965,
        "OSC: 9;9: incomplete -> desktop notification",
        "9;9",
        "notify[|9]"
    );
    t!(
        F9,
        979,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 1",
        "9;10",
        ""
    );
    t!(
        F9,
        996,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 2",
        "9;10;0",
        ""
    );
    t!(
        F9,
        1013,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 3",
        "9;10;1",
        ""
    );
    t!(
        F9,
        1030,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 4",
        "9;10;2",
        ""
    );
    t!(
        F9,
        1046,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 5",
        "9;10;3",
        ""
    );
    t!(
        F9,
        1062,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 6",
        "9;10;4",
        "notify[|10;4]"
    );
    t!(
        F9,
        1076,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 7",
        "9;10;",
        "notify[|10;]"
    );
    t!(
        F9,
        1090,
        "OSC: 9;10: ConEmu xterm keyboard and output emulation 8",
        "9;10;abc",
        "notify[|10;abc]"
    );
    t!(F9, 1104, "OSC: 9;11: ConEmu comment", "9;11;ab", "");
    t!(
        F9,
        1118,
        "OSC: 9;11: ConEmu comment incomplete -> desktop notification",
        "9;11",
        "notify[|11]"
    );
    t!(F9, 1132, "OSC: 9;12: ConEmu mark prompt start 1", "9;12", "sp[A]");
    t!(F9, 1145, "OSC: 9;12: ConEmu mark prompt start 2", "9;12;abc", "sp[A]");
}

// ---------- OSC 133(semantic_prompt.zig) ----------

const F133: &str = "semantic_prompt.zig";

const CMDLINE_WHY: &str = "`cmdline`·`cmdline_url`은 libghostty-vt의 `stream_terminal.zig`(955줄)만 읽고 Ghostty 앱(`termio/stream_handler.zig` 1475줄)은 읽지 않는다. 우리는 133;C의 옵션 `cmdline`을 읽지 않는다(명령 글은 633;E로만 받는다)";

#[test]
fn osc133_actions_and_options() {
    t!(F133, 408, "OSC 133: end_input_start_output", "133;C", "sp[C]");
    t!(
        F133,
        423,
        "OSC 133: end_input_start_output extra contents",
        "133;Cextra",
        ""
    );
    t!(
        F133,
        432,
        "OSC 133: end_input_start_output with options",
        "133;C;aid=foo",
        "sp[C aid=foo]"
    );
    for (line, name) in [
        (445, "with cmdline"),
        (463, "with cmdline 3"),
        (480, "with cmdline 4"),
        (498, "with cmdline 5"),
        (516, "with cmdline 6"),
        (532, "with cmdline 7"),
        (549, "with cmdline 8"),
        (565, "with cmdline 9"),
        (583, "with cmdline_url 1"),
        (601, "with cmdline_url 2"),
        (619, "with cmdline_url 3"),
        (637, "with cmdline_url 4"),
        (653, "with cmdline_url 5"),
        (669, "with cmdline_url 6"),
        (687, "with cmdline_url 7"),
        (703, "with cmdline_url 8"),
    ] {
        skip(
            F133,
            line,
            &format!("OSC 133: end_input_start_output {name}"),
            CMDLINE_WHY,
        );
    }
    // cmdline 옵션이 붙어도 우리는 C 동작만 읽는다(앱이 쓰지 않는 값이라 Ghostty 앱과 같은 결과)
    assert_eq!(obs("133;C;cmdline=echo bobr kurwa"), "sp[C]");
    t!(F133, 719, "OSC 133: fresh_line", "133;L", "sp[L]");
    t!(F133, 732, "OSC 133: fresh_line extra contents (Lol)", "133;Lol", "");
    t!(
        F133,
        732,
        "OSC 133: fresh_line extra contents (options)",
        "133;L;aid=foo",
        ""
    );
    t!(F133, 752, "OSC 133: fresh_line_new_prompt", "133;A", "sp[A]");
    t!(
        F133,
        767,
        "OSC 133: fresh_line_new_prompt with aid",
        "133;A;aid=14",
        "sp[A aid=14]"
    );
    t!(
        F133,
        781,
        "OSC 133: fresh_line_new_prompt with '=' in aid",
        "133;A;aid=a=b",
        "sp[A aid=a=b]"
    );
    t!(
        F133,
        795,
        "OSC 133: fresh_line_new_prompt with cl=line",
        "133;A;cl=line",
        "sp[A cl=Line]"
    );
    t!(
        F133,
        809,
        "OSC 133: fresh_line_new_prompt with cl=m",
        "133;A;cl=m",
        "sp[A cl=Multiple]"
    );
    t!(
        F133,
        823,
        "OSC 133: fresh_line_new_prompt with invalid cl",
        "133;A;cl=invalid",
        "sp[A]"
    );
    t!(
        F133,
        837,
        "OSC 133: fresh_line_new_prompt with trailing ;",
        "133;A;",
        "sp[A]"
    );
    t!(
        F133,
        850,
        "OSC 133: fresh_line_new_prompt with bare key",
        "133;A;barekey",
        "sp[A]"
    );
    t!(
        F133,
        865,
        "OSC 133: fresh_line_new_prompt with multiple options",
        "133;A;aid=foo;cl=line",
        "sp[A aid=foo cl=Line]"
    );
    t!(
        F133,
        880,
        "OSC 133: fresh_line_new_prompt default redraw",
        "133;A",
        "sp[A]"
    );
    t!(
        F133,
        894,
        "OSC 133: fresh_line_new_prompt with redraw=0",
        "133;A;redraw=0",
        "sp[A redraw=False]"
    );
    t!(
        F133,
        908,
        "OSC 133: fresh_line_new_prompt with redraw=1",
        "133;A;redraw=1",
        "sp[A redraw=True]"
    );
    t!(
        F133,
        922,
        "OSC 133: fresh_line_new_prompt with invalid redraw",
        "133;A;redraw=x",
        "sp[A]"
    );
    t!(F133, 936, "OSC 133: prompt_start", "133;P", "sp[P]");
    t!(
        F133,
        950,
        "OSC 133: prompt_start with k=i",
        "133;P;k=i",
        "sp[P k=Initial]"
    );
    t!(
        F133,
        964,
        "OSC 133: prompt_start with k=r",
        "133;P;k=r",
        "sp[P k=Right]"
    );
    t!(
        F133,
        978,
        "OSC 133: prompt_start with k=c",
        "133;P;k=c",
        "sp[P k=Continuation]"
    );
    t!(
        F133,
        992,
        "OSC 133: prompt_start with k=s",
        "133;P;k=s",
        "sp[P k=Secondary]"
    );
    t!(F133, 1006, "OSC 133: prompt_start with invalid k", "133;P;k=x", "sp[P]");
    t!(F133, 1020, "OSC 133: prompt_start extra contents", "133;Pextra", "");
    t!(F133, 1029, "OSC 133: new_command", "133;N", "sp[N]");
    t!(
        F133,
        1044,
        "OSC 133: new_command with aid",
        "133;N;aid=foo",
        "sp[N aid=foo]"
    );
    t!(
        F133,
        1058,
        "OSC 133: new_command with cl=line",
        "133;N;cl=line",
        "sp[N cl=Line]"
    );
    t!(
        F133,
        1072,
        "OSC 133: new_command with multiple options",
        "133;N;aid=foo;cl=line",
        "sp[N aid=foo cl=Line]"
    );
    t!(F133, 1087, "OSC 133: new_command extra contents", "133;Nextra", "");
    t!(F133, 1096, "OSC 133: end_prompt_start_input", "133;B", "sp[B]");
    t!(
        F133,
        1109,
        "OSC 133: end_prompt_start_input extra contents",
        "133;Bextra",
        ""
    );
    t!(
        F133,
        1118,
        "OSC 133: end_prompt_start_input with options",
        "133;B;aid=foo",
        "sp[B aid=foo]"
    );
    t!(
        F133,
        1131,
        "OSC 133: end_prompt_start_input_terminate_eol",
        "133;I",
        "sp[I]"
    );
    t!(
        F133,
        1144,
        "OSC 133: end_prompt_start_input_terminate_eol extra contents",
        "133;Iextra",
        ""
    );
    t!(
        F133,
        1153,
        "OSC 133: end_prompt_start_input_terminate_eol with options",
        "133;I;aid=foo",
        "sp[I aid=foo]"
    );
    t!(F133, 1166, "OSC 133: end_command", "133;D", "sp[D]");
    t!(F133, 1182, "OSC 133: end_command extra contents", "133;Dextra", "");
    t!(
        F133,
        1191,
        "OSC 133: end_command with exit code 0",
        "133;D;0",
        "sp[D exit=0]"
    );
    t!(
        F133,
        1205,
        "OSC 133: end_command with exit code and aid",
        "133;D;12;aid=foo",
        "sp[D aid=foo exit=12]"
    );
}

#[test]
fn osc133_option_read_rules() {
    // `Option.read`는 비공개 함수라 같은 입력을 133;A(또는 D) 한 줄에 넣어 신호의 옵션으로 견준다
    let n = "Option.read aid";
    t!(F133, 1220, n, "133;A;aid=test123", "sp[A aid=test123]");
    t!(
        F133,
        1220,
        n,
        "133;A;cl=line;aid=myaid;k=i",
        "sp[A aid=myaid k=Initial cl=Line]"
    );
    t!(F133, 1220, n, "133;A;cl=line;k=i", "sp[A k=Initial cl=Line]");
    t!(F133, 1220, n, "133;A;aid=", "sp[A aid=]");
    t!(F133, 1220, n, "133;A;k=i;aid=last", "sp[A aid=last k=Initial]");
    t!(F133, 1220, n, "133;A;aid=first;k=i", "sp[A aid=first k=Initial]");
    t!(F133, 1220, n, "133;A", "sp[A]");
    t!(F133, 1220, n, "133;A;aid", "sp[A]");
    t!(F133, 1220, n, "133;A;;;aid=value;;", "sp[A aid=value]");
    let n = "Option.read cl";
    t!(F133, 1233, n, "133;A;cl=line", "sp[A cl=Line]");
    t!(F133, 1233, n, "133;A;cl=m", "sp[A cl=Multiple]");
    t!(F133, 1233, n, "133;A;cl=v", "sp[A cl=ConservativeVertical]");
    t!(F133, 1233, n, "133;A;cl=w", "sp[A cl=SmartVertical]");
    t!(F133, 1233, n, "133;A;cl=invalid", "sp[A]");
    t!(F133, 1233, n, "133;A;aid=foo", "sp[A aid=foo]");
    let n = "Option.read prompt_kind";
    t!(F133, 1243, n, "133;A;k=i", "sp[A k=Initial]");
    t!(F133, 1243, n, "133;A;k=r", "sp[A k=Right]");
    t!(F133, 1243, n, "133;A;k=c", "sp[A k=Continuation]");
    t!(F133, 1243, n, "133;A;k=s", "sp[A k=Secondary]");
    t!(F133, 1243, n, "133;A;k=x", "sp[A]");
    t!(F133, 1243, n, "133;A;k=ii", "sp[A]");
    t!(F133, 1243, n, "133;A;k=", "sp[A]");
    skip(
        F133,
        1254,
        "Option.read err",
        "`err`는 133;D의 오류 글인데 Ghostty 앱(stream_handler.zig 1484줄)은 종료 코드만 쓴다. 우리는 읽지 않는다",
    );
    let n = "Option.read redraw";
    t!(F133, 1260, n, "133;A;redraw=1", "sp[A redraw=True]");
    t!(F133, 1260, n, "133;A;redraw=0", "sp[A redraw=False]");
    t!(F133, 1260, n, "133;A;redraw=last", "sp[A redraw=Last]");
    t!(F133, 1260, n, "133;A;redraw=2", "sp[A]");
    t!(F133, 1260, n, "133;A;redraw=10", "sp[A]");
    t!(F133, 1260, n, "133;A;redraw=", "sp[A]");
    skip(
        F133,
        1270,
        "Option.read special_key",
        "`special_key`는 Ghostty 1.4.0도 읽기만 하고 아무 데도 쓰지 않는다(`readOption(.special_key)` 사용처 없음). 우리는 읽지 않는다",
    );
    let n = "Option.read click_events";
    t!(F133, 1277, n, "133;A;click_events=yes", "sp[A]");
    t!(F133, 1277, n, "133;A;click_events=0", "sp[A]");
    t!(F133, 1277, n, "133;A;click_events=1", "sp[A click_events=Absolute]");
    t!(F133, 1277, n, "133;A;click_events=2", "sp[A click_events=Relative]");
    let n = "Option.read exit_code";
    t!(F133, 1285, n, "133;D;42", "sp[D exit=42]");
    t!(F133, 1285, n, "133;D;0", "sp[D exit=0]");
    t!(F133, 1285, n, "133;D;-1", "sp[D exit=-1]");
    t!(F133, 1285, n, "133;D;abc", "sp[D]");
    t!(F133, 1285, n, "133;D;127;aid=foo", "sp[D aid=foo exit=127]");
    t!(
        F133,
        1294,
        "OSC 133: exit codes reject digit separators",
        "133;D;-4_2;aid=foo",
        "sp[D aid=foo]"
    );
}

// ---------- 제목(change_window_title.zig, change_window_icon.zig) ----------

fn title_of(bytes: &[u8]) -> String {
    let mut r = Rig::new(Osc52::CopyPaste);
    r.feed(bytes);
    r.events().join(",")
}

#[test]
fn osc0_osc2_titles() {
    let f = "change_window_title.zig";
    let st = |b: &str| osc(b, ST);
    same(f, 23, "OSC 0: change_window_title", title_of(&st("0;ab")), "title(ab)");
    // Ghostty `Parser.MAX_BUF`는 2048이고 끝 널 한 칸을 비워 둔다: 본문 2047바이트까지가 명령이다
    let long = |n: usize| format!("0;{}", "a".repeat(n));
    same(f, 36, "OSC 0: longer than buffer", title_of(&st(&long(2048 + 2))), "");
    same(
        f,
        47,
        "OSC 0: one shorter than buffer length",
        title_of(&st(&long(2047))),
        &format!("title({})", "a".repeat(2047)),
    );
    same(f, 61, "OSC 0: exactly at buffer length", title_of(&st(&long(2048))), "");
    same(
        f,
        72,
        "OSC 2: change_window_title with 2",
        title_of(&st("2;ab")),
        "title(ab)",
    );
    let mut utf8 = b"\x1b]2;".to_vec();
    // 0xE2 0x80 0x94 `—`, 공백, 0xE2 0x80 0x90 `‐`(마지막 바이트 0x90은 C1 DCS와 같은 값이다)
    utf8.extend_from_slice(&[0xE2, 0x80, 0x94, b' ', 0xE2, 0x80, 0x90]);
    utf8.extend_from_slice(ST.as_bytes());
    same(
        f,
        85,
        "OSC 2: change_window_title with utf8",
        title_of(&utf8),
        "title(— ‐)",
    );
    same(
        f,
        107,
        "OSC 2: change_window_title empty",
        title_of(&st("2;")),
        "title()",
    );
    same(
        "change_window_icon.zig",
        22,
        "OSC 1: change_window_icon",
        title_of(&st("1;ab")),
        "",
    );
}

// ---------- OSC 8(hyperlink.zig) ----------

/// 먼저 `before`(여러 OSC)를 먹이고 `body`를 먹인 뒤 첫 칸에 `x`를 찍어 그 칸의 링크를 적는다.
/// 자동으로 붙은 id(`N_alacritty`)는 `auto`로 적는다
fn link_after(before: &[&str], body: &str) -> String {
    let mut chunks: Vec<Vec<u8>> = before.iter().map(|b| osc(b, ST)).collect();
    chunks.push(osc(body, ST));
    chunks.push(b"x".to_vec());
    let r = run_with(Osc52::CopyPaste, &chunks);
    match r.link0() {
        None => "none".to_string(),
        Some((id, uri)) => {
            let id = if id.ends_with("_alacritty") {
                "auto".to_string()
            } else {
                id
            };
            format!("link[{id}|{uri}]")
        }
    }
}

#[test]
fn osc8_hyperlinks() {
    let f = "hyperlink.zig";
    let u = "http://example.com";
    same(
        f,
        59,
        "OSC 8: hyperlink",
        link_after(&[], &format!("8;;{u}")),
        "link[auto|http://example.com]",
    );
    same(
        f,
        72,
        "OSC 8: hyperlink with id set",
        link_after(&[], &format!("8;id=foo;{u}")),
        "link[foo|http://example.com]",
    );
    same(
        f,
        86,
        "OSC 8: hyperlink with empty id",
        link_after(&[], &format!("8;id=;{u}")),
        "link[auto|http://example.com]",
    );
    same(
        f,
        100,
        "OSC 8: hyperlink with incomplete key",
        link_after(&[], &format!("8;id;{u}")),
        "link[auto|http://example.com]",
    );
    same(
        f,
        114,
        "OSC 8: hyperlink with empty key",
        link_after(&[], &format!("8;=value;{u}")),
        "link[auto|http://example.com]",
    );
    same(
        f,
        128,
        "OSC 8: hyperlink with empty key and id",
        link_after(&[], &format!("8;=value:id=foo;{u}")),
        "link[foo|http://example.com]",
    );
    // 주소가 비고 id가 있으면 잘못된 명령이라 열린 링크가 그대로 이어진다(끝나지 않는다)
    same(
        f,
        142,
        "OSC 8: hyperlink with empty uri",
        link_after(&["8;;http://a"], "8;id=foo;"),
        "link[auto|http://a]",
    );
    same(
        f,
        154,
        "OSC 8: hyperlink end",
        link_after(&["8;;http://a"], "8;;"),
        "none",
    );
}

// ---------- OSC 52(clipboard_operation.zig) ----------

fn clip(body: &str, term: &str) -> String {
    observe(&run_with(Osc52::CopyPaste, &[osc(body, term)]))
}

#[test]
fn osc52_clipboard() {
    let f = "clipboard_operation.zig";
    // Ghostty는 읽기 답을 요청의 끝맺음과 상관없이 늘 ST로 맺는다(Surface.zig 6430줄). 클립보드 글은 `TEXT`로 친다(base64 `VEVYVA==`)
    same(
        f,
        52,
        "OSC 52: get/set clipboard",
        clip("52;s;?", ST),
        r"\e]52;s;VEVYVA==\e\",
    );
    differs(
        f,
        67,
        "OSC 52: get clipboard with BEL terminator",
        clip("52;c;?", BEL),
        r"\e]52;c;VEVYVA==\a",
        r"\e]52;c;VEVYVA==\e\ (끝맺음을 따르지 않고 늘 ST)",
        "xterm은 요청과 같은 끝맺음으로 답한다(ADR-056: Ghostty와 다른 곳이 xterm과 같으면 둔다)",
    );
    same(
        f,
        80,
        "OSC 52: get/set clipboard (optional parameter)",
        clip("52;;?", ST),
        r"\e]52;c;VEVYVA==\e\",
    );
    same(
        f,
        94,
        "OSC 52: get/set clipboard with allocator",
        clip("52;s;?", ST),
        r"\e]52;s;VEVYVA==\e\",
    );
    same(f, 109, "OSC 52: clear clipboard", clip("52;;", ST), "clip-store()");
}

// ---------- OSC 7·22·777(report_pwd.zig, mouse_shape.zig, rxvt_extension.zig) ----------

#[test]
fn osc7_osc22_osc777() {
    same(
        "report_pwd.zig",
        25,
        "OSC 7: report pwd",
        obs("7;file:///tmp/example"),
        "cwd[|/tmp/example]",
    );
    same("report_pwd.zig", 38, "OSC 7: report pwd empty", obs("7;"), "cwd-reset");
    same(
        "mouse_shape.zig",
        28,
        "OSC 22: pointer cursor",
        obs("22;pointer"),
        "shape[Pointer]",
    );
    same(
        "rxvt_extension.zig",
        47,
        "OSC: OSC 777 show desktop notification with title",
        obs("777;notify;Title;Body"),
        "notify[Title|Body]",
    );
}

// ---------- 색(color.zig) ----------

/// 여러 OSC를 차례로 먹이고 바뀐 팔레트와 사건을 적는다
fn colors(bodies: &[&str]) -> String {
    let chunks: Vec<Vec<u8>> = bodies.iter().map(|b| osc(b, ST)).collect();
    observe(&run_with(Osc52::CopyPaste, &chunks))
}

#[test]
fn osc4_osc5_palette_set_and_query() {
    let f = "color.zig";
    same(f, 105, "OSC 4: empty param", colors(&["4;;"]), "");
    // 번호에 `_`가 있으면 거기서 멈추고 앞까지만 쓴다
    same(
        f,
        360,
        "OSC color indexes reject digit separators (4)",
        colors(&["4;1;red;0_3;blue;2;green"]),
        "pal[1=#ff0000]",
    );
    same(
        f,
        360,
        "OSC color indexes reject digit separators (104)",
        colors(&["4;0;red;1;red;2;red", "104;1;0_3;2"]),
        "pal[0=#ff0000]",
    );
    // 팔레트 번호마다(Ghostty 시험은 0..255 미만)
    for idx in 0..=255usize {
        same(
            f,
            379,
            &format!("OSC 4: {idx} set"),
            colors(&[&format!("4;{idx};red")]),
            &format!("pal[{idx}=#ff0000]"),
        );
        same(
            f,
            379,
            &format!("OSC 4: {idx} query"),
            colors(&[&format!("4;{idx};?")]),
            &format!(r"\e]4;{idx};rgb:0101/0202/0303\e\"),
        );
        same(
            f,
            379,
            &format!("OSC 4: {idx} trailing semicolon"),
            colors(&[&format!("4;{idx};red;")]),
            &format!("pal[{idx}=#ff0000]"),
        );
        same(
            f,
            379,
            &format!("OSC 4: {idx} trailing space"),
            colors(&[&format!("4;{idx};red ")]),
            &format!("pal[{idx}=#ff0000]"),
        );
    }
    // 256~259는 특수 색(굵게·밑줄·깜빡임·반전). Ghostty도 설정만 받고 쓰지 않는다("not implemented")
    for i in 256..260 {
        same(
            f,
            379,
            &format!("OSC 4: special {i} set"),
            colors(&[&format!("4;{i};red")]),
            "",
        );
    }
    for i in 0..4 {
        same(
            f,
            496,
            &format!("OSC 5: special {i} set"),
            colors(&[&format!("5;{i};red")]),
            "",
        );
    }
    same(
        f,
        527,
        "OSC 4: multiple requests",
        colors(&["4;0;red;1;blue"]),
        "pal[0=#ff0000 1=#0000ff]",
    );
    same(
        f,
        527,
        "OSC 4: multiple requests (same index overwrite)",
        colors(&["4;0;red;0;blue"]),
        "pal[0=#0000ff]",
    );
}

#[test]
fn osc104_osc105_palette_reset() {
    let f = "color.zig";
    let set_all = "4;0;red;1;red;2;red;255;red";
    for idx in 0..=255usize {
        let got = colors(&[&format!("4;{idx};red"), &format!("104;{idx}")]);
        same(f, 583, &format!("OSC 104: {idx}"), got, "");
    }
    for i in 256..260 {
        same(
            f,
            583,
            &format!("OSC 104: special {i}"),
            colors(&[set_all, &format!("104;{i}")]),
            "pal[0=#ff0000 1=#ff0000 2=#ff0000 255=#ff0000]",
        );
    }
    same(
        f,
        632,
        "OSC 104: empty index",
        colors(&[set_all, "104;0;;1"]),
        "pal[2=#ff0000 255=#ff0000]",
    );
    same(
        f,
        649,
        "OSC 104: invalid index",
        colors(&[set_all, "104;ffff;1"]),
        "pal[0=#ff0000 2=#ff0000 255=#ff0000]",
    );
    same(f, 662, "OSC 104: reset all", colors(&[set_all, "104"]), "");
    same(
        f,
        662,
        "OSC 104: reset all (trailing semicolon)",
        colors(&[set_all, "104;"]),
        "",
    );
    // 105(특수 색 전체 되돌림)는 팔레트를 건드리지 않는다
    same(
        f,
        675,
        "OSC 105: reset all",
        colors(&[set_all, "105"]),
        "pal[0=#ff0000 1=#ff0000 2=#ff0000 255=#ff0000]",
    );
}

#[test]
fn osc10_to_osc19_dynamic_colors() {
    let f = "color.zig";
    // 10 글자색, 11 바탕색, 12 커서색만 쓴다. 13~19(포인터·Tektronix·강조)는 Ghostty도 "not implemented"
    let name = "OSC 10: OSC 11: OSC 12: OSC: 13: OSC 14: OSC 15: OSC: 16: OSC 17: OSC 18: OSC 19: dynamic";
    for n in 10..=19 {
        let want = match n {
            10 => "pal[fg=#ff0000]",
            11 => "pal[bg=#ff0000]",
            12 => "pal[cur=#ff0000]",
            _ => "",
        };
        same(f, 689, &format!("{name} ({n})"), colors(&[&format!("{n};red")]), want);
    }
    let name = "OSC 10: OSC 11: OSC 12: OSC: 13: OSC 14: OSC 15: OSC: 16: OSC 17: OSC 18: OSC 19: dynamic multiple";
    same(f, 715, name, colors(&["11;red;blue"]), "pal[bg=#ff0000 cur=#0000ff]");
    // 질의: 13~19는 Ghostty도 답하지 않는다
    same(
        f,
        715,
        &format!("{name} (query)"),
        colors(&["10;?"]),
        r"\e]10;rgb:0101/0202/0303\e\",
    );
    same(f, 715, &format!("{name} (query 13)"), colors(&["13;?"]), "");
    // 되돌리기
    let name =
        "OSC 110: OSC 111: OSC 112: OSC: 113: OSC 114: OSC 115: OSC: 116: OSC 117: OSC 118: OSC 119: reset dynamic";
    let set = "10;red;blue;green";
    for n in 110..=119 {
        let want = match n {
            110 => "pal[bg=#0000ff cur=#00ff00]",
            111 => "pal[fg=#ff0000 cur=#00ff00]",
            112 => "pal[fg=#ff0000 bg=#0000ff]",
            _ => "pal[fg=#ff0000 bg=#0000ff cur=#00ff00]",
        };
        same(f, 747, &format!("{name} ({n})"), colors(&[set, &format!("{n}")]), want);
        // xterm은 끝의 `;`를 허용한다
        same(
            f,
            747,
            &format!("{name} ({n};)"),
            colors(&[set, &format!("{n};")]),
            want,
        );
    }
}

// ---------- OSC 21(kitty_color.zig) ----------

#[test]
fn osc21_kitty_color_protocol() {
    let f = "kitty_color.zig";
    let input = "21;foreground=?;background=rgb:f0/f8/ff;cursor=aliceblue;cursor_text;visual_bell=;selection_foreground=#xxxyyzz;selection_background=?;selection_background=#aabbcc;2=?;3=rgbi:1.0/1.0/1.0";
    // 항목 9개, 차례와 값이 Ghostty 시험(80~150줄)과 같다. `selection_foreground=#xxxyyzz`는 색이 틀려 빠진다
    let want = "kcolor[[Query(Special(Foreground)), Set(Special(Background), (240, 248, 255)), Set(Special(Cursor), (240, 248, 255)), Reset(Special(CursorText)), Reset(Special(VisualBell)), Query(Special(SelectionBackground)), Set(Special(SelectionBackground), (170, 187, 204)), Query(Palette(2)), Set(Palette(3), (255, 255, 255))]|bel=false]";
    same(f, 80, "OSC 21: kitty color protocol", obs(input), want);
    skip(
        f,
        152,
        "OSC 21: kitty color protocol without allocator",
        "Zig 할당기 없이 파서를 만드는 시험이다. 우리 파서는 할당기를 고르지 않는다",
    );
    skip(
        f,
        163,
        "OSC 21: kitty color protocol double reset",
        "Zig 파서 상태(`reset`을 두 번 부름)를 보는 시험이다. 우리 스캐너는 신호마다 새로 읽는다",
    );
    skip(
        f,
        179,
        "OSC 21: kitty color protocol reset after invalid",
        "Zig 파서 상태(`Parser.State`)를 보는 시험이다. 우리 스캐너에는 같은 상태가 없다",
    );
    // 키가 없는 `21;`는 항목 0개다. Ghostty는 빈 요청이라 답을 쓰지 않고, 우리는 신호를 내지 않는다
    same(f, 200, "OSC 21: kitty color protocol no key", obs("21;"), "");
}

// ---------- OSC 99(kitty_desktop_notification.zig) ----------

const F99: &str = "kitty_desktop_notification.zig";
const WHY99: &str = "Ghostty 1.4.0 앱은 OSC 99를 처리기로 넘기지 않고 버린다(stream.zig 2967줄). 이 시험은 파서가 읽는 옵션 값(`readOption`) 하나를 보는데 우리 파서는 같은 값을 비공개로 읽고, 이 키는 읽어도 알림에 쓰지 않는다(kitty_notify.rs 머리말)";

#[test]
fn osc99_parser_rules_seen_through_notifications_and_query_replies() {
    // 파서 규칙을 우리 알림·질의 답으로 본다(Ghostty 앱에는 견줄 동작이 없어 파서 규칙만 견준다)
    same(F99, 337, "OSC 99: empty metadata and payload", obs("99;;"), "");
    same(
        F99,
        372,
        "OSC 99: empty metadata with payload",
        obs("99;;bobr"),
        "notify[bobr|]",
    );
    // 상한: 평문 2048바이트, base64 4096바이트(`MAX_PLAIN_PAYLOAD_BYTES`·`MAX_ENCODED_PAYLOAD_BYTES`).
    // 인코딩 쪽은 `QUFB`(= `AAA`)를 되풀이해 풀리는 글로 바꿨다
    let plain = |n: usize| format!("99;;{}", "a".repeat(n));
    let enc = |n: usize| format!("99;e=1;{}", "QUFB".repeat(n / 4) + &"Q".repeat(n % 4));
    let seen = |b: &str| if obs(b).is_empty() { "dropped" } else { "notify" }.to_string();
    same(
        F99,
        406,
        "OSC 99: payload size limits (plain)",
        seen(&plain(2048)),
        "notify",
    );
    same(
        F99,
        406,
        "OSC 99: payload size limits (plain+1)",
        seen(&plain(2049)),
        "dropped",
    );
    same(
        F99,
        406,
        "OSC 99: payload size limits (encoded)",
        seen(&enc(4096)),
        "notify",
    );
    same(
        F99,
        406,
        "OSC 99: payload size limits (encoded+1)",
        seen(&enc(4097)),
        "dropped",
    );
    // 식별자는 `p=?` 질의의 답에 되돌아온다(`p=?`는 페이로드를 보지 않는다)
    let q = |meta: &str| obs(&format!("99;{meta};foobar"));
    let r = |id: &str| format!(r"reply[\e]99;{id}p=?;o=always:p=title,body,?\e\]");
    same(
        F99,
        432,
        "OSC 99: unknown prefix does not hide dotted identifier",
        q("invalid=wrong:i=org.ghostty:p=?"),
        &r("i=org.ghostty:"),
    );
    same(F99, 446, "OSC 99: single parameter i", q("i=bobr:p=?"), &r("i=bobr:"));
    same(
        F99,
        460,
        "OSC 99: repeated parameter i",
        q("i=bobr:i=foobar:p=?"),
        &r("i=bobr:"),
    );
    same(F99, 730, "OSC 99: i 1", q("p=?"), &r(""));
    same(F99, 744, "OSC 99: i 2", q("i=bobr:p=?"), &r("i=bobr:"));
    same(F99, 758, "OSC 99: i 3", q("i=:p=?"), &r(""));
    same(F99, 772, "OSC 99: i 4", q("i= ::p=?"), &r(""));
    same(F99, 786, "OSC 99: i 5", q("i= bobr :p=?"), &r("i=bobr:"));
    same(F99, 800, "OSC 99: i 6", q("i= bobr : i=kurwa :p=?"), &r("i=bobr:"));
    // d: 0이면 아직 끝나지 않았다. 값이 틀리면 기본값(1)이다. `i`가 있어야 쌓인다
    same(F99, 590, "OSC 99: d 1", obs("99;i=a:d=0;foobar"), "");
    same(F99, 604, "OSC 99: d 2", obs("99;i=b:d=1;foobar"), "notify[foobar|]");
    same(F99, 618, "OSC 99: d 3", obs("99;i=c:d=bobr;foobar"), "notify[foobar|]");
    // e: 1이면 base64. 다른 값은 평문(기본값 0). 풀리는 글(`aGk=` = `hi`)로 바꿨다
    same(F99, 632, "OSC 99: e 1", obs("99;e=0;aGk="), "notify[aGk=|]");
    same(F99, 646, "OSC 99: e 2", obs("99;e=1;aGk="), "notify[hi|]");
    same(F99, 660, "OSC 99: e 3", obs("99;e=bobr;aGk="), "notify[aGk=|]");
    // p: 제목이 기본, body는 본문, `?`는 질의. 그 밖(alive·buttons·close·icon·모르는 값)은 조각을 버린다
    same(F99, 917, "OSC 99: p 1", obs("99;p=alive;foobar"), "");
    same(F99, 931, "OSC 99: p 2", obs("99;p=body;foobar"), "notify[|foobar]");
    same(F99, 945, "OSC 99: p 3", obs("99;p=buttons;foobar"), "");
    same(F99, 959, "OSC 99: p 4", obs("99;p=close;foobar"), "");
    same(F99, 973, "OSC 99: p 5", obs("99;p=icon;foobar"), "");
    same(F99, 987, "OSC 99: p 6", obs("99;p=?;foobar"), &r(""));
    same(F99, 1001, "OSC 99: p 7", obs("99;p=title;foobar"), "notify[foobar|]");
    same(F99, 1015, "OSC 99: p 8", obs("99;p=query;foobar"), "");
    same(F99, 1029, "OSC 99: p 9", obs("99;p=bobr;foobar"), "");
    for (line, name) in [
        (474, "multiple types"),
        (492, "a 1"),
        (506, "a 2"),
        (520, "a 3"),
        (534, "a 4"),
        (548, "c 1"),
        (562, "c 2"),
        (576, "c 3"),
        (674, "f 1"),
        (688, "f 2"),
        (702, "g 1"),
        (716, "g 2"),
        (814, "n 1"),
        (830, "n 2"),
        (847, "o 1"),
        (861, "o 2"),
        (875, "o 3"),
        (889, "o 4"),
        (903, "o 5"),
        (1043, "s 1"),
        (1057, "t 1"),
        (1073, "t 2"),
        (1090, "u 1"),
        (1104, "u 2"),
        (1118, "u 3"),
        (1132, "u 4"),
        (1146, "w 1"),
        (1160, "w 2"),
        (1174, "w 3"),
        (1188, "w 4"),
        (1202, "w 5"),
    ] {
        skip(F99, line, &format!("OSC 99: {name}"), WHY99);
    }
}

// ---------- OSC 5522(kitty_clipboard_protocol.zig) ----------

/// 5522 패킷 하나가 신호로 그대로 나오고(`메타데이터[;페이로드]`가 나뉘지 않은 채), 메타데이터가 읽히는 모양을 적는다
fn kclip(rest: &str) -> String {
    let got = obs(&format!("5522;{rest}"));
    assert_eq!(
        got,
        format!("kclip[{rest}|bel=false]"),
        "신호의 패킷이 입력과 같다: {rest:?}"
    );
    let meta = rest.split(';').next().unwrap_or("");
    match bt_term::kitty_clip::parse_meta(meta) {
        Ok(None) => "dropped".to_string(),
        Ok(Some(m)) => format!("{:?} primary={} id={:?} pw={:?}", m.op, m.primary, m.id, m.pw),
        Err(_) => "invalid".to_string(),
    }
}

#[test]
fn osc5522_packets() {
    let f = "kitty_clipboard_protocol.zig";
    let b64 = "dGV4dC9wbGFpbg=="; // text/plain
    // `type`이 없으면 우리는 패킷을 조용히 버린다(Ghostty 앱의 `Metadata.parse`도 `type` 없는 패킷을 버린다)
    same(
        f,
        157,
        "OSC: 5522: empty metadata and missing payload",
        kclip(""),
        "dropped",
    );
    same(
        f,
        180,
        "OSC: 5522: empty metadata and empty payload",
        kclip(";"),
        "dropped",
    );
    same(
        f,
        203,
        "OSC: 5522: non-empty metadata and payload",
        kclip(&format!("type=read;{b64}")),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        226,
        "OSC: 5522: empty id",
        kclip("type=read:id="),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        240,
        "OSC: 5522: valid id",
        kclip("type=read:id=5c076ad9-d36f-4705-847b-d4dbf356cc0d"),
        r#"Read primary=false id="5c076ad9-d36f-4705-847b-d4dbf356cc0d" pw="""#,
    );
    // 틀린 id: 파서는 id 없음으로 읽지만, 앱의 `Metadata.parse`가 쓸 수 없는 글자를 지운 id로 답한다(kitty/clipboard.zig 31줄). 우리도 지운다
    same(
        f,
        254,
        "OSC: 5522: invalid id",
        kclip("type=read:id=*42*"),
        r#"Read primary=false id="42" pw="""#,
    );
    // `status`는 터미널이 보내는 답에만 있다. 프로그램이 보낸 패킷에서는 읽지 않는다
    same(
        f,
        268,
        "OSC: 5522: invalid status",
        kclip("type=read:status=BOBR"),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        282,
        "OSC: 5522: valid status",
        kclip("type=write:status=DONE"),
        r#"Write primary=false id="" pw="""#,
    );
    same(
        f,
        296,
        "OSC: 5522: invalid location",
        kclip("type=read:loc=bobr"),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        310,
        "OSC: 5522: valid location",
        kclip("type=read:loc=primary"),
        r#"Read primary=true id="" pw="""#,
    );
    // 암호는 이름(`name`)이 있어야 쓴다. `pw`는 base64 UTF-8(`R2hvc3R0eQ==` = Ghostty)
    same(
        f,
        324,
        "OSC: 5522: password 1",
        kclip("type=read:pw=R2hvc3R0eQ==:name=Qk9CUiBLVVJXQQ=="),
        r#"Read primary=false id="" pw="Ghostty""#,
    );
    // Ghostty 파서는 `password=`도 읽지만 앱은 `pw`만 쓴다(kitty/clipboard_command.zig 164줄). 우리도 `pw`만 읽는다
    same(
        f,
        339,
        "OSC: 5522: password 2",
        kclip("type=read:password=R2hvc3R0eQ=="),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        353,
        "OSC: 5522: example 1",
        kclip("type=read:status=OK"),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        375,
        "OSC: 5522: example 2",
        kclip(&format!("type=read:mime={b64};R2hvc3R0eQ==")),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        397,
        "OSC: 5522: example 3",
        kclip("type=read:status=OK"),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        419,
        "OSC: 5522: example 4",
        kclip("type=write"),
        r#"Write primary=false id="" pw="""#,
    );
    same(
        f,
        441,
        "OSC: 5522: example 5",
        kclip(&format!("type=wdata:mime={b64};R2hvc3R0eQ==")),
        r#"Wdata primary=false id="" pw="""#,
    );
    same(
        f,
        463,
        "OSC: 5522: example 6",
        kclip("type=wdata"),
        r#"Wdata primary=false id="" pw="""#,
    );
    same(
        f,
        485,
        "OSC: 5522: example 7",
        kclip("type=write:status=DONE"),
        r#"Write primary=false id="" pw="""#,
    );
    same(
        f,
        507,
        "OSC: 5522: example 8",
        kclip("type=write:status=EPERM"),
        r#"Write primary=false id="" pw="""#,
    );
    same(
        f,
        529,
        "OSC: 5522: example 9",
        kclip(&format!("type=walias:mime={b64};dGV4dC9odG1sIGFwcGxpY2F0aW9uL2pzb24=")),
        r#"Walias primary=false id="" pw="""#,
    );
    same(
        f,
        551,
        "OSC: 5522: example 10",
        kclip("type=read:status=OK:password=Qk9CUiBLVVJXQQ=="),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        573,
        "OSC: 5522: example 11",
        kclip(&format!("type=read:status=DATA:mime={b64}")),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        595,
        "OSC: 5522: example 12",
        kclip(&format!("type=read:mime={b64}:password=Qk9CUiBLVVJXQQ==")),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        617,
        "OSC: 5522: example 13",
        kclip("type=read:status=OK"),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        639,
        "OSC: 5522: example 14",
        kclip(&format!("type=read:status=DATA:mime={b64};Qk9CUiBLVVJXQQ==")),
        r#"Read primary=false id="" pw="""#,
    );
    same(
        f,
        661,
        "OSC: 5522: example 15",
        kclip("type=read:status=OK"),
        r#"Read primary=false id="" pw="""#,
    );
}

// ---------- OSC 7501(program_status.zig) ----------

const F7501: &str = "program_status.zig";
const WHY7501: &str = "OSC 7501은 libghostty-vt의 `stream_terminal.zig`만 처리하고 Ghostty 앱(`termio/stream_handler.zig` 388줄)은 신호를 버린다. 앱에는 견줄 동작이 없어 파서 값(`bt_term::program_status::parse`)만 견준다";

fn ps(body: &str) -> Option<bt_term::program_status::Report> {
    match bt_term::program_status::parse(body.as_bytes()) {
        Some(bt_term::program_status::Command::Report(r)) => Some(r),
        _ => None,
    }
}

fn ps_ok(body: &str) -> bt_term::program_status::Report {
    ps(body).unwrap_or_else(|| panic!("보고여야 한다: {body:?}"))
}

#[test]
fn osc7501_program_status_parser() {
    use bt_term::program_status::{Command, Kind, State};
    let f = F7501;
    // 질의: 같은 끝맺음으로 답한다
    assert_eq!(obs("7501;?"), "ps-query[bel=false]");
    assert_eq!(obs_bel("7501;?"), "ps-query[bel=true]");
    same(
        f,
        453,
        "OSC 7501: query",
        format!("{} {}", obs("7501;?"), obs_bel("7501;?")),
        "ps-query[bel=false] ps-query[bel=true]",
    );
    // Ghostty `query_reply`는 `?:states=…:kinds=…`다. 명세는 `?`만 요구하고 목록은 "넣어도 된다"고 한다. 우리는 `?`만 답한다
    differs(
        f,
        467,
        "OSC 7501: query reply lists every state and kind",
        String::from_utf8_lossy(&bt_term::program_status::query_reply(false)).replace('\x1b', "\\e"),
        r"\e]7501;?\e\",
        "?:states=idle,working,done,blocked,error:kinds=permission,question,auth",
        "명세(0.4)는 `?`만 요구한다. Ghostty 앱은 답하지 않고(libghostty-vt 전용) 우리 답은 명세를 지킨다. 목록을 안 넣어도 프로그램은 명세의 상태·종류를 쓴다",
    );
    let r = ps_ok("state=idle");
    same(
        f,
        479,
        "OSC 7501: minimal report",
        format!(
            "{:?} {:?}",
            r.state,
            (r.kind, r.progress, &r.id, &r.app, &r.title, &r.msg)
        ),
        "Idle (None, None, None, None, None, None)",
    );
    let r = ps_ok(
        "state=blocked:kind=permission:progress=42:id=tf/plan:app=terraform:title=UGxhbg==:msg=QXBwbHkgMyB0byBhZGQsIDEgdG8gY2hhbmdlLCAwIHRvIGRlc3Ryb3k/",
    );
    same(
        f,
        496,
        "OSC 7501: all keys",
        format!(
            "{:?} {:?} {:?} {:?} {:?} {:?} {:?}",
            r.state, r.kind, r.progress, r.id, r.app, r.title, r.msg
        ),
        r#"Blocked Some(Permission) Some(42) Some("tf/plan") Some("terraform") Some("Plan") Some("Apply 3 to add, 1 to change, 0 to destroy?")"#,
    );
    same(
        f,
        525,
        "OSC 7501: base64 padding is optional",
        format!("{:?}", ps_ok("state=done:msg=UGxhbg").msg),
        r#"Some("Plan")"#,
    );
    let r = ps_ok("state=working:app=cargo");
    same(
        f,
        540,
        "OSC 7501: whitespace around keys and values",
        format!(
            "{:?} {:?}",
            ps_ok(" state = working :\tapp=cargo\t").state,
            ps_ok(" state = working :\tapp=cargo\t").app
        ),
        r#"Working Some("cargo")"#,
    );
    let _ = r;
    let r = ps_ok("state=idle:app=a:state=done:app=b");
    same(
        f,
        552,
        "OSC 7501: last value wins",
        format!("{:?} {:?}", r.state, r.app),
        r#"Done Some("b")"#,
    );
    let r = ps_ok("garbage:=x:Bad=1:app=b@d:future=yes:state=working:app=ok:::");
    same(
        f,
        564,
        "OSC 7501: malformed pairs and unknown keys are skipped",
        format!("{:?} {:?}", r.state, r.app),
        r#"Working Some("ok")"#,
    );
    let a = ps_ok("state=working:kind=auth:progress=10");
    let b = ps_ok("state=done:kind=auth:progress=10");
    let c = ps_ok("state=blocked:kind=dance");
    same(
        f,
        576,
        "OSC 7501: kind and progress only apply to some states",
        format!(
            "{:?} {:?} {:?} {:?} {:?}",
            (a.kind, a.progress),
            (b.kind, b.progress),
            c.kind,
            Kind::Auth,
            State::Idle
        ),
        "(None, Some(10)) (None, None) None Auth Idle",
    );
    let mut got = Vec::new();
    for v in [
        "0",
        "100",
        "101",
        "256",
        "99999999999999999999",
        "-1",
        "+1",
        "4.5",
        "1_0",
        "007",
        "",
    ] {
        got.push(format!(
            "{v}={:?}",
            ps_ok(&format!("state=working:progress={v}")).progress
        ));
    }
    same(
        f,
        599,
        "OSC 7501: out of range progress is absent",
        got.join(" "),
        "0=Some(0) 100=Some(100) 101=None 256=None 99999999999999999999=None -1=None +1=None 4.5=None 1_0=None 007=Some(7) =None",
    );
    same(
        f,
        628,
        "OSC 7501: invalid app is ignored",
        format!("{:?}", ps_ok("state=idle:app=a/b").app),
        "None",
    );
    // id: 올바른 것만 남고, 틀린 id가 하나라도 있으면 뒤에 올바른 id가 와도 보고 전체를 버린다
    let seg32 = "a".repeat(32);
    let mut valid_ok = true;
    for id in ["a", "build/test", "A-Z_0.9+", seg32.as_str(), "a/b/c/d/e/f/g/h"] {
        valid_ok &= ps_ok(&format!("state=clear:id={id}")).id.as_deref() == Some(id);
    }
    let long = format!("{}/", "a".repeat(31)).repeat(4) + "a";
    let invalid = [
        "",
        "/",
        "a/",
        "/a",
        "a//b",
        "a,b",
        "a=b",
        "a@b",
        "a b",
        "a%20b",
        &format!("{seg32}a"),
        "a/b/c/d/e/f/g/h/i",
        &long,
    ];
    let mut dropped_all = true;
    for id in invalid {
        dropped_all &= ps(&format!("state=clear:id={id}")).is_none();
        dropped_all &= ps(&format!("state=clear:id={id}:id=a")).is_none();
    }
    same(
        f,
        639,
        "OSC 7501: ids",
        format!("valid={valid_ok} invalid_dropped={dropped_all}"),
        "valid=true invalid_dropped=true",
    );
    same(
        f,
        698,
        "OSC 7501: limits apply to values with disallowed bytes",
        format!("{}", ps(&format!("state=idle:app=@{}", "a".repeat(32))).is_none()),
        "true",
    );
    let mut bad = true;
    for b in [
        "state=done:msg=a",
        "state=done:msg=QQ=",
        "state=done:title=a",
        "state=done:msg=YQpi",
        "state=done:msg=wps=",
        "state=done:msg=/w==",
    ] {
        bad &= ps(b).is_none();
    }
    same(
        f,
        710,
        "OSC 7501: text must decode to safe UTF-8",
        format!("bad_dropped={bad} {:?}", ps_ok("state=done:msg=5a6J5YWo").msg),
        r#"bad_dropped=true Some("安全")"#,
    );
    let r = ps_ok("state=done:msg=:title=");
    same(
        f,
        744,
        "OSC 7501: empty text is absent",
        format!("{:?} {:?}", r.msg, r.title),
        "None None",
    );
    // 버리는 보고. 한계값은 받고 한 걸음 넘으면 버린다
    let title = "QUFB".repeat(64); // max_title_encoded_bytes 256
    let main = "QUFB".repeat(2048 / 3);
    let msg = format!("{main}QUE");
    let fill = 4096 - "\x1b]7501;state=idle:".len() - "\x1b\\".len();
    let cases: Vec<(String, bool)> = vec![
        ("".into(), false),
        ("app=cargo".into(), false),
        ("state=sleeping".into(), false),
        ("state=".into(), false),
        ("state=IDLE".into(), false),
        (format!("state=idle:{}=1", "a".repeat(16)), true),
        (format!("state=idle:{}=1", "a".repeat(17)), false),
        (format!("state=idle:app={}", "a".repeat(33)), false),
        (format!("state=idle:app={}:app=ok", "a".repeat(33)), false),
        (format!("state=idle:title={title}"), true),
        (format!("state=idle:title={title}QUFB"), false),
        (format!("state=idle:msg={msg}"), true),
        (format!("state=idle:msg={main}QUFB"), false),
        (format!("state=idle:{}", "x".repeat(fill)), true),
        (format!("state=idle:{}", "x".repeat(fill + 1)), false),
    ];
    let mut out = Vec::new();
    for (body, want) in &cases {
        let ok = ps(body).is_some();
        out.push(format!("{}", ok == *want));
    }
    same(
        f,
        756,
        "OSC 7501: discarded reports",
        out.join(" "),
        &vec!["true"; cases.len()].join(" "),
    );
    // 7501로 시작만 하는 번호는 이 명령이 아니다(스캐너가 번호를 끝까지 읽는다)
    let mut prefixes = Vec::new();
    for b in ["75;state=idle", "750;state=idle", "75010;state=idle", "7501"] {
        prefixes.push(format!("{b}={:?}", obs(b)));
    }
    same(
        f,
        756,
        "OSC 7501: discarded reports (numbers that only start like 7501)",
        prefixes.join(" "),
        r#"75;state=idle="" 750;state=idle="" 75010;state=idle="" 7501="""#,
    );
    // 스캐너 길: 올바른 보고는 신호가 된다
    let sig = obs("7501;state=working:app=cargo");
    assert!(sig.starts_with("ps[Report"), "{sig}");
    same(
        f,
        809,
        "OSC 7501: no allocator",
        format!("{:?}", matches!(ps_ok("state=working:app=cargo").state, State::Working)),
        "true",
    );
    let _ = (Command::Query, WHY7501);
}

// ---------- unknown.zig ----------

#[test]
fn osc_unknown_is_not_forwarded() {
    // `unknown`은 파서에 `unknown_max_bytes`를 켠 호출자만 받는 명령이다. Ghostty 앱은 켜지 않고(기본 0, 시험 43줄) 처리기도 버린다
    // (`stream_handler.zig` 387줄). 우리 엔진도 모르는 OSC 번호를 아무 일 없이 버린다
    let f = "unknown.zig";
    same(f, 43, "OSC unknown: disabled by default", obs("7400;status=busy"), "");
    same(
        f,
        43,
        "OSC unknown: disabled by default (partial number)",
        obs("77"),
        "",
    );
    let why = "Zig 파서의 `unknown_max_bytes`·캡처 상태·할당기 단계를 보는 시험이다. Ghostty 앱은 이 기능을 켜지 않고(기본 0) `osc_unknown` 처리기도 비어 있다(stream_handler.zig 387줄). 우리 엔진에는 같은 구조가 없다";
    for (line, name) in [
        (26, "prefix state names are the bytes consumed"),
        (59, "reported"),
        (110, "supported commands are unchanged"),
        (141, "aborted sequences are dropped"),
        (159, "truncated at the limit"),
        (187, "limit smaller than the identifier"),
        (214, "fixed tier does not allocate"),
        (227, "allocating tier"),
        (258, "large limit without allocator uses fixed buffer"),
        (275, "allocation failure falls back to fixed buffer"),
        (286, "allocation failure while growing truncates"),
        (321, "nextSlice matches per-byte parsing"),
    ] {
        skip(f, line, &format!("OSC unknown: {name}"), why);
    }
}

// ---------- 시험 밖 파서 규칙(같은 파서 함수를 읽고 찾은 차이, 1.4.0 `parse`) ----------

#[test]
fn osc777_needs_the_semicolon_before_the_body() {
    // rxvt_extension.zig 9~45줄 `parse`: 제목 뒤에 `;`가 없으면(`notify;제목`) 명령이 아니다(`missing the title`, 34~37줄).
    // `notify;제목;`(본문이 빈 것)과 `notify;;본문`은 알림이다
    let f = "rxvt_extension.zig";
    same(
        f,
        34,
        "OSC 777: notify without the second semicolon is invalid (추가)",
        obs("777;notify;Title"),
        "",
    );
    same(
        f,
        34,
        "OSC 777: notify with an empty body (추가)",
        obs("777;notify;Title;"),
        "notify[Title|]",
    );
    same(
        f,
        34,
        "OSC 777: notify with an empty title (추가)",
        obs("777;notify;;Body"),
        "notify[|Body]",
    );
    same(
        f,
        34,
        "OSC 777: the body keeps later semicolons (추가)",
        obs("777;notify;a;b;c"),
        "notify[a|b;c]",
    );
    same(
        f,
        21,
        "OSC 777: other extensions are dropped (추가)",
        obs("777;other;a;b"),
        "",
    );
    same(f, 21, "OSC 777: notify alone is invalid (추가)", obs("777;notify"), "");
}

#[test]
fn osc52_data_is_everything_after_the_kind() {
    // clipboard_operation.zig 9~49줄 `parse`: 종류 뒤의 모든 것이 데이터다. `;`가 더 있으면 데이터에 `;`가 들어가
    // base64가 틀려(Surface.zig 2300줄 `decodeStrict`) 쓰기가 통째로 버려진다. `;` 없는 올바른 데이터는 그대로 쓴다
    let f = "clipboard_operation.zig";
    same(
        f,
        9,
        "OSC 52: data with an extra field is discarded (추가)",
        clip("52;c;SGVsbG8=;x", ST),
        "",
    );
    same(
        f,
        9,
        "OSC 52: data with an extra field is discarded, default kind (추가)",
        clip("52;;SGVsbG8=;x", ST),
        "",
    );
    same(
        f,
        9,
        "OSC 52: data with an empty extra field is discarded (추가)",
        clip("52;c;SGVsbG8=;", ST),
        "",
    );
    same(
        f,
        9,
        "OSC 52: plain data is written (추가)",
        clip("52;c;SGVsbG8=", ST),
        "clip-store(Hello)",
    );
    same(
        f,
        9,
        "OSC 52: a read with an extra field is discarded (추가)",
        clip("52;c;?;x", ST),
        "",
    );
}

#[test]
fn kept_differences_are_pinned() {
    // 두기로 한 차이는 우리 동작을 고정한다(ADR-056: Ghostty와 다른 곳은 xterm과 같거나 보안 거르기를 지키는 쪽이면 둔다)
    let f = "clipboard_operation.zig";
    // Ghostty는 종류 글자가 `c`·`s`·`p`가 아니면 표준 클립보드로 쓰고(`stream_handler.zig` 1046~1051줄), 우리는 버린다(엔진이 아는 종류만 받는다)
    differs(
        f,
        9,
        "OSC 52: an unknown kind letter (추가)",
        clip("52;0;SGVsbG8=", ST),
        "",
        "clip-store(Hello) (표준 클립보드)",
        "모르는 종류로 쓰기가 들어오는 길을 넓히지 않는다. 보고만 하고 둔다",
    );
    // Ghostty는 종류가 한 글자가 아니면(`cp`) 명령이 아니다(`data[1] != ';'`). xterm은 종류 목록(`cp`)을 받고 우리도 첫 글자를 쓴다
    differs(
        f,
        9,
        "OSC 52: a kind list (추가)",
        clip("52;cp;SGVsbG8=", ST),
        "clip-store(Hello)",
        "(없음: 명령이 아니다)",
        "xterm과 같다(ADR-056)",
    );
    // Ghostty 쓰기는 패딩이 빠진 base64를 받는다(`decodeStrict … .optional`, Surface.zig 2300줄). 우리는 패딩이 틀린 것을 버린다
    differs(
        f,
        9,
        "OSC 52: base64 without padding (추가)",
        clip("52;c;SGVsbG8", ST),
        "",
        "clip-store(Hello)",
        "base64 거르기를 느슨하게 하지 않는다(AGENTS.md). 보고만 하고 둔다",
    );
    // 알림 글은 앞뒤 공백을 자르고 제어 문자를 공백으로 바꾼다(Ghostty는 그대로 넘긴다). OSC 문자열을 믿지 않는 규칙(AGENTS.md)
    differs(
        "osc9.zig",
        0,
        "OSC 9: edge spaces in the body (추가)",
        obs("9;  hi there  "),
        "notify[|hi there]",
        "본문 그대로(앞뒤 공백 포함)",
        "알림 글은 길이를 자르고 제어 문자를 지운 뒤에 쓴다(AGENTS.md, 보안 경계)",
    );
}
