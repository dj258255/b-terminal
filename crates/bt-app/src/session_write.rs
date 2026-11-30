//! kitty 세션 파일 쓰기(#958, `save_as_session`): 지금 창·탭·칸 배치를 읽는 쪽(`session_file`)이 그대로 읽는 글로 만든다.
//! 창과 PTY를 모르는 순수 함수와 파일 쓰기만 있다. 연결은 `app/session_save.rs`. 원본은 kitty `session.py`의
//! `save_as_session_part2`·`session_launch_line`·`sanitize_for_session_line`과 `tabs.py`의 `serialize_state_as_session`이다.
//!
//! 쓰는 것: 창·탭 제목, 탭의 분할 배치(`layout splits`와 `launch --location`·`--bias`), 칸의 작업 폴더·제목, 칸을 띄운 명령(인자 배열).
//! 쓰지 않는 것: 환경 변수(`--env`)·화면 글·스크롤백, 칸 안의 셸이 띄운 프로그램(kitty `--use-foreground-process`), 창 크기·자리, 확대 상태.
//! 줄바꿈 글자는 한 줄 안에 그대로 두지 않는다(제목은 공백으로, 명령 인자는 `$'…'`로). 그래야 칸 제목이나 인자가 새 줄을 끼워 넣지 못한다

use std::io;
use std::path::{Path, PathBuf};

use bt_core::session_path::{expand_tilde, resolve_session_arg};

use crate::session_file::{PanePlan, TabPlan, WindowPlan};
use crate::session_layout::PlanNode;

/// 세션 파일의 줄 경계 글자(파이썬 `str.splitlines()`, 읽는 쪽 `split_lines`와 같다)
const BREAKS: [char; 10] = [
    '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}', '\u{2029}',
];

/// 칸 이름을 붙이는 변수. 앞 칸이 아닌 칸을 나눌 때 `focus_matching_window var:`로 그 칸을 고른다
const SLOT_VAR: &str = "bt_slot";

/// 이름 없는 사람이 친 경로에 붙이는 확장자(kitty `save_as_session_part2`)
const DEFAULT_EXTENSION: &str = ".kitty-session";

/// 칸의 작업 폴더를 고를 때 보는 사실들(#967)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CwdFacts {
    /// 셸이 프롬프트에 있다(OSC 133)
    pub at_prompt: bool,
    /// 칸을 띄운 프로세스가 전경이다(셸 통합이 없어도 셸이 아무것도 돌리지 않으면 참)
    pub root_in_foreground: bool,
}

/// 세션 파일에 쓸 칸의 작업 폴더(kitty `Window.cwd_for_serialization`, 커밋 ffa9de31f).
/// 다시 띄우는 것은 칸을 띄운 프로세스(셸)이므로 그 프로세스의 폴더를 쓴다. OSC 7로 알린 폴더는 셸이 프롬프트에 있거나
/// 칸을 띄운 프로세스가 전경일 때만 믿는다(셸이 돌리는 프로그램도 폴더를 알린다. zsh는 `(cd /tmp && cmd)` 서브셸에서 알린다).
/// 칸을 띄운 프로세스의 폴더를 모를 때만 전경 프로세스의 폴더로 물러선다
pub fn saved_cwd(
    reported: Option<&Path>,
    facts: CwdFacts,
    root: impl FnOnce() -> Option<PathBuf>,
    foreground: impl FnOnce() -> Option<PathBuf>,
) -> Option<PathBuf> {
    reported
        .filter(|_| facts.at_prompt || facts.root_in_foreground)
        .map(Path::to_path_buf)
        .or_else(root)
        .or_else(foreground)
}

fn sanitize_line(text: &str) -> String {
    text.chars()
        .map(|c| if BREAKS.contains(&c) { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

/// 읽을 때 `$`가 변수로 풀리는 자리(`new_tab`·`cd`·`launch`의 옵션 값)에 쓰는 글: `$`를 `$$`로
fn dollars(text: &str) -> String {
    text.replace('$', "$$")
}

/// 낱말 하나를 읽는 쪽(`split_words`)이 같은 낱말로 읽도록 따옴표로 감싼다.
/// 안전한 글자뿐이면 그대로, 줄바꿈 글자가 있으면 `$'…'`(ANSI-C), 아니면 작은따옴표
pub fn quote_word(word: &str) -> String {
    let safe = |c: char| c.is_ascii_alphanumeric() || "@%+=:,./-".contains(c);
    if !word.is_empty() && word.chars().all(safe) {
        return word.to_string();
    }
    if word.chars().any(|c| BREAKS.contains(&c)) {
        let mut out = String::from("$'");
        for c in word.chars() {
            match c {
                '\\' => out.push_str("\\\\"),
                '\'' => out.push_str("\\'"),
                '\n' => out.push_str("\\n"),
                '\r' => out.push_str("\\r"),
                '\u{b}' | '\u{c}' | '\u{1c}' | '\u{1d}' | '\u{1e}' => out.push_str(&format!("\\x{:02x}", c as u32)),
                '\u{85}' | '\u{2028}' | '\u{2029}' => out.push_str(&format!("\\u{:04x}", c as u32)),
                c => out.push(c),
            }
        }
        out.push('\'');
        return out;
    }
    format!("'{}'", word.replace('\'', "'\"'\"'"))
}

/// 분할 트리의 맨 앞(왼쪽 위) 칸
fn leftmost(node: &PlanNode) -> usize {
    match node {
        PlanNode::Leaf(i) => *i,
        PlanNode::Split { first, .. } => leftmost(first),
    }
}

/// `launch` 한 줄을 이루는 것: 어느 칸을(계획의 칸 번호), 어느 앞선 launch(차례 번호)를 어떻게 나눠 만드는가
struct Launch {
    pane: usize,
    /// 나눌 칸을 만든 launch의 차례 번호. 첫 칸은 없다
    parent: Option<usize>,
    horizontal: bool,
    /// 새 칸이 차지할 몫
    share: f64,
}

/// 트리를 launch 차례로 푼다. 노드가 `anchor`(그 노드의 맨 앞 칸을 만든 launch)의 자리를 차지한다고 보고,
/// 둘째 쪽의 맨 앞 칸을 `anchor`를 나눠 만든다. 그 뒤 첫째 쪽은 `anchor`를, 둘째 쪽은 새 칸을 자리로 이어 푼다.
/// 읽는 쪽은 launch마다 칸 하나를 그 칸의 자리에서 나누므로(`splits`), 같은 트리가 나온다
fn plan_launches(node: &PlanNode, anchor: usize, seq: &mut Vec<Launch>) {
    if let PlanNode::Split {
        horizontal,
        ratio,
        first,
        second,
    } = node
    {
        let new = seq.len();
        seq.push(Launch {
            pane: leftmost(second),
            parent: Some(anchor),
            horizontal: *horizontal,
            share: (1.0 - f64::from(*ratio)).clamp(0.01, 0.99),
        });
        plan_launches(first, anchor, seq);
        plan_launches(second, new, seq);
    }
}

/// 탭의 칸 가운데 `cd`로 쓸 폴더: 모든 칸의 폴더를 알고 줄에 그대로 쓸 수 있을 때 가장 많은 폴더(같으면 먼저 나온 것).
/// 하나라도 폴더를 모르는 칸이 있으면 쓰지 않는다(`cd`가 그 칸에 폴더를 만들어 주면 안 된다)
fn common_cwd(panes: &[PanePlan], order: &[usize]) -> Option<String> {
    let mut counts: Vec<(String, usize)> = Vec::new();
    for &i in order {
        let dir = panes[i].cwd.as_ref()?.to_str()?;
        if dir.chars().any(|c| BREAKS.contains(&c)) || dir != dir.trim() || dir.is_empty() {
            return None;
        }
        match counts.iter_mut().find(|(d, _)| d == dir) {
            Some((_, n)) => *n += 1,
            None => counts.push((dir.to_string(), 1)),
        }
    }
    let mut best: Option<&(String, usize)> = None;
    for c in &counts {
        if best.is_none_or(|b| c.1 > b.1) {
            best = Some(c);
        }
    }
    best.map(|b| b.0.clone())
}

fn percent(share: f64) -> String {
    format!("{}", (share * 10000.0).round() / 100.0)
}

fn launch_line(pane: &PanePlan, cd: Option<&str>, split: Option<&Launch>, slot: Option<usize>) -> String {
    let mut words = vec!["launch".to_string()];
    if let Some(dir) = pane.cwd.as_ref().and_then(|d| d.to_str()) {
        let writable = !dir.chars().any(|c| BREAKS.contains(&c)) && !dir.is_empty();
        if writable && Some(dir) != cd {
            words.push(quote_word(&format!("--cwd={}", dollars(dir))));
        }
    }
    if let Some(title) = pane.title.as_deref().map(sanitize_line).filter(|t| !t.is_empty()) {
        words.push(quote_word(&format!("--title={}", dollars(&title))));
    }
    if let Some(l) = split {
        words.push(format!("--location={}", if l.horizontal { "vsplit" } else { "hsplit" }));
        if (l.share - 0.5).abs() > f64::EPSILON {
            words.push(format!("--bias={}", percent(l.share)));
        }
    }
    if let Some(n) = slot {
        words.push(format!("--var={SLOT_VAR}={n}"));
    }
    if let Some(program) = pane.program.as_deref().filter(|p| !p.is_empty()) {
        // 읽는 쪽은 `-`로 시작하는 낱말을 옵션으로 읽으므로 `--`로 옵션이 끝났음을 알린다
        if program.starts_with('-') {
            words.push("--".into());
        }
        words.push(quote_word(program));
        words.extend(pane.args.iter().map(|a| quote_word(a)));
    }
    words.join(" ")
}

fn tab_lines(tab: &TabPlan, out: &mut Vec<String>) {
    if tab.panes.is_empty() {
        return;
    }
    let mut seq = vec![Launch {
        pane: leftmost(&tab.tree),
        parent: None,
        horizontal: true,
        share: 0.5,
    }];
    plan_launches(&tab.tree, 0, &mut seq);
    // 칸을 만든 차례대로: 나눌 칸이 마지막으로 연 칸이 아니면 그 칸을 고르는 줄이 필요하다
    let mut needs_slot = vec![false; seq.len()];
    let mut active = 0;
    for (i, l) in seq.iter().enumerate().skip(1) {
        let parent = l.parent.unwrap_or(0);
        if parent != active {
            needs_slot[parent] = true;
        }
        active = i;
    }
    let order: Vec<usize> = seq.iter().map(|l| l.pane).collect();
    let cd = common_cwd(&tab.panes, &order);

    out.push(String::new());
    let title = tab.title.as_deref().map(sanitize_line).unwrap_or_default();
    out.push(format!("new_tab {}", dollars(&title)).trim_end().to_string());
    out.push("layout splits".into());
    if let Some(dir) = &cd {
        out.push(format!("cd {}", dollars(dir)));
    }
    out.push(String::new());
    let mut active = 0;
    for (i, l) in seq.iter().enumerate() {
        if let Some(parent) = l.parent {
            if parent != active {
                out.push(format!("focus_matching_window var:{SLOT_VAR}={parent}"));
            }
        }
        let pane = &tab.panes[l.pane.min(tab.panes.len() - 1)];
        out.push(launch_line(
            pane,
            cd.as_deref(),
            l.parent.map(|_| l),
            needs_slot[i].then_some(i),
        ));
        active = i;
        if l.pane == tab.focus {
            out.push("focus".into());
        }
    }
}

/// 배치를 세션 파일 글로 만든다. 읽는 쪽(`session_file::parse`)으로 다시 읽으면 같은 배치가 나온다
pub fn to_text(windows: &[WindowPlan]) -> String {
    let mut out = vec!["# b-terminal save_as_session으로 저장한 세션 파일".to_string()];
    let mut first = true;
    for w in windows.iter().filter(|w| w.tabs.iter().any(|t| !t.panes.is_empty())) {
        if !first {
            out.push(String::new());
            out.push(String::new());
            out.push("new_os_window".into());
        }
        first = false;
        if let Some(t) = w.title.as_deref().map(sanitize_line).filter(|t| !t.is_empty()) {
            out.push(format!("os_window_title {}", dollars(&t)));
        }
        let mut written = 0;
        let mut active = 0;
        for (i, tab) in w.tabs.iter().enumerate() {
            if tab.panes.is_empty() {
                continue;
            }
            if i == w.active_tab {
                active = written;
            }
            written += 1;
            tab_lines(tab, &mut out);
        }
        out.push(String::new());
        out.push(format!("focus_tab {active}"));
    }
    out.push(String::new());
    out.join("\n")
}

/// `save_as_session`의 경로(사람이 친 글 또는 키 묶음 값)를 파일 경로로 바꾼다. `~`를 풀고, 상대 경로는 설정 폴더 기준이다
/// (`goto_session`과 같다). 사람이 친 이름에 점이 없으면 `.kitty-session`을 붙인다(kitty와 같다)
pub fn resolve_save_path(input: &str, typed: bool, home: &Path, base: &Path) -> Result<PathBuf, String> {
    let s = input.trim();
    if s.is_empty() {
        return Err("경로가 비었습니다".into());
    }
    if s.chars().any(char::is_control) {
        return Err("제어 문자가 들어 있습니다".into());
    }
    if s == "~" || s.ends_with('/') {
        return Err("폴더가 아니라 파일 이름이어야 합니다".into());
    }
    let p = expand_tilde(s, home);
    let mut p = if p.is_absolute() { p } else { base.join(p) };
    let Some(name) = p.file_name().map(|n| n.to_string_lossy().into_owned()) else {
        return Err("파일 이름이 없습니다".into());
    };
    if typed && !name.contains('.') {
        p.set_file_name(format!("{name}{DEFAULT_EXTENSION}"));
    }
    Ok(p)
}

/// `goto_session`의 경로를 파일 경로로 바꾼다(kitty `resolve_session_arg_path`: `~`·`$변수`를 풀고 상대 경로는 설정 폴더 기준).
/// 폴더는 고르는 화면이 없어 거절한다
pub fn resolve_goto_path(
    raw: &str,
    home: &Path,
    base: &Path,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<PathBuf, String> {
    let path = resolve_session_arg(raw, home, base, env).ok_or("경로가 없습니다")?;
    match std::fs::metadata(&path) {
        Ok(m) if m.is_dir() => Err(format!("폴더입니다. 세션 파일 하나를 적어 주세요: {}", path.display())),
        Ok(m) if m.is_file() => Ok(path),
        Ok(_) => Err(format!("보통 파일이 아닙니다: {}", path.display())),
        Err(e) => Err(format!("{}: {e}", path.display())),
    }
}

/// 세션 파일을 쓴다. 폴더가 없으면 만들고, 같은 폴더에 0600 임시 파일을 새로 만들어 쓴 뒤 rename으로 바꾼다
/// (쓰다 멈춰도 있던 파일이 반쯤 잘리지 않는다). 있는 파일의 권한은 이어받지 않고, 심볼릭 링크는 따라 쓰지 않고 링크 자리를 바꾼다
pub fn write_file(path: &Path, text: &str) -> io::Result<()> {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let dir = path
        .parent()
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| io::Error::other("파일 이름이 없습니다"))?
        .to_string_lossy()
        .into_owned();
    if std::fs::symlink_metadata(path).is_ok_and(|m| m.is_dir()) {
        return Err(io::Error::other("폴더입니다"));
    }
    std::fs::create_dir_all(dir)?;
    let mut opened = None;
    for n in 0..1000 {
        let tmp = dir.join(format!(".{name}.{}.{n}.tmp", std::process::id()));
        // create_new(O_EXCL)는 그 이름에 링크가 있어도 따라가지 않고 실패한다
        match std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)
        {
            Ok(f) => {
                opened = Some((tmp, f));
                break;
            }
            Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
    }
    let Some((tmp, mut file)) = opened else {
        return Err(io::Error::other("쓸 임시 파일 이름이 남지 않았습니다"));
    };
    let result = file
        .write_all(text.as_bytes())
        .and_then(|()| file.sync_all())
        .and_then(|()| std::fs::rename(&tmp, path));
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}
