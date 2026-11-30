//! kitty 세션 파일 쓰기 시험(#958). 쓴 글을 읽는 쪽(`session_file::parse`)으로 다시 읽어 같은 배치인지 본다.
//! 창도 PTY도 열지 않는 순수 시험이다

use std::os::unix::fs::{MetadataExt, PermissionsExt};
use std::path::{Path, PathBuf};

use crate::session_file::*;
use crate::session_layout::PlanNode;
use crate::session_write::*;

/// 어떤 변수 이름이든 값이 있는 것처럼 푼다: 쓴 글에 이스케이프하지 않은 `$`가 남아 있으면 읽을 때 값이 바뀌어 드러난다
fn env(_k: &str) -> Option<String> {
    Some("EXPANDED".into())
}

fn read_back(text: &str) -> SessionPlan {
    let ctx = Ctx {
        base_dir: Path::new("/base"),
        home: Path::new("/home/u"),
        env: &env,
    };
    parse(text, &ctx)
}

fn leaf(i: usize) -> PlanNode {
    PlanNode::Leaf(i)
}

fn sp(horizontal: bool, ratio: f32, a: PlanNode, b: PlanNode) -> PlanNode {
    PlanNode::Split {
        horizontal,
        ratio,
        first: Box::new(a),
        second: Box::new(b),
    }
}

fn pane(cwd: &str, title: Option<&str>, cmd: &[&str]) -> PanePlan {
    PanePlan {
        program: cmd.first().map(|s| s.to_string()),
        args: cmd.iter().skip(1).map(|s| s.to_string()).collect(),
        cwd: Some(PathBuf::from(cwd)).filter(|p| !p.as_os_str().is_empty()),
        env: Vec::new(),
        title: title.map(str::to_string),
    }
}

fn tab(title: Option<&str>, panes: Vec<PanePlan>, tree: PlanNode, focus: usize) -> TabPlan {
    TabPlan {
        title: title.map(str::to_string),
        panes,
        tree,
        zoomed: false,
        focus,
    }
}

fn window(title: Option<&str>, tabs: Vec<TabPlan>, active_tab: usize) -> WindowPlan {
    WindowPlan {
        title: title.map(str::to_string),
        tabs,
        active_tab,
    }
}

fn pane_desc(p: &PanePlan) -> String {
    format!(
        "<{:?} {:?} cwd={:?} title={:?} env={}>",
        p.program,
        p.args,
        p.cwd,
        p.title,
        p.env.len()
    )
}

/// 칸 번호가 달라도(쓸 때 칸 순서가 바뀐다) 같은 배치인지 보도록 트리를 칸 내용으로 적는다. 몫은 소수 셋째 자리까지
fn shape(n: &PlanNode, panes: &[PanePlan]) -> String {
    match n {
        PlanNode::Leaf(i) => pane_desc(&panes[*i]),
        PlanNode::Split {
            horizontal,
            ratio,
            first,
            second,
        } => format!(
            "({} {:.3} {} {})",
            if *horizontal { "h" } else { "v" },
            ratio,
            shape(first, panes),
            shape(second, panes)
        ),
    }
}

fn describe(windows: &[WindowPlan]) -> Vec<String> {
    windows
        .iter()
        .map(|w| {
            let tabs: Vec<String> = w
                .tabs
                .iter()
                .map(|t| {
                    format!(
                        "tab {:?} focus={} {}",
                        t.title,
                        pane_desc(&t.panes[t.focus]),
                        shape(&t.tree, &t.panes)
                    )
                })
                .collect();
            format!("window {:?} active={} [{}]", w.title, w.active_tab, tabs.join(" ; "))
        })
        .collect()
}

/// 쓰고 다시 읽어 같은 배치가 나오는지 본다. 경고도 없어야 한다
fn assert_round_trip(windows: &[WindowPlan]) -> String {
    let text = to_text(windows);
    let plan = read_back(&text);
    assert!(plan.warnings.is_empty(), "경고가 났다: {:?}\n{text}", plan.warnings);
    assert_eq!(describe(&plan.windows), describe(windows), "\n{text}");
    text
}

#[test]
fn quote_word_round_trips_through_the_reader() {
    let words = [
        "plain",
        "with space",
        "it's",
        "\"dq\"",
        "$HOME and ${X}",
        "back\\slash",
        "",
        "한글 제목",
        "tab\there",
        "line\nbreak",
        "cr\rlf",
        "vt\u{b}ff\u{c}",
        "fs\u{1c}gs\u{1d}rs\u{1e}",
        "nel\u{85}ls\u{2028}ps\u{2029}",
        "'; rm -rf / #",
        "-leading-dash",
        "a=b,c:d/e@f%g+h",
    ];
    for w in words {
        let q = quote_word(w);
        assert!(
            !q.contains([
                '\n', '\r', '\u{b}', '\u{c}', '\u{1c}', '\u{1d}', '\u{1e}', '\u{85}', '\u{2028}', '\u{2029}'
            ]),
            "줄바꿈 글자가 그대로 남았다: {w:?} -> {q:?}"
        );
        assert_eq!(split_words(&q).unwrap(), vec![w.to_string()], "{w:?} -> {q:?}");
    }
    assert_eq!(quote_word("safe/path-1.txt"), "safe/path-1.txt", "안전한 글은 그대로");
    assert_eq!(quote_word(""), "''");
}

#[test]
fn single_pane_round_trip() {
    let w = window(None, vec![tab(None, vec![pane("/work", None, &[])], leaf(0), 0)], 0);
    let text = assert_round_trip(&[w]);
    assert!(text.contains("new_tab"), "{text}");
    assert!(text.contains("layout splits"), "{text}");
    assert!(
        !text.contains("focus_matching_window"),
        "칸이 하나면 칸 고르기가 없다: {text}"
    );
}

#[test]
fn nested_splits_round_trip_with_ratios() {
    // A | (B / C) 와 B / C 의 몫이 다르다
    let panes = vec![
        pane("/a", Some("에이"), &[]),
        pane("/b", None, &["/usr/bin/tail", "-f", "/var/log/x y"]),
        pane("/c", None, &["sh", "-c", "echo 'hi'; sleep 1"]),
    ];
    let tree = sp(true, 0.4, leaf(0), sp(false, 0.3, leaf(1), leaf(2)));
    let w = window(None, vec![tab(Some("작업"), panes, tree, 2)], 0);
    assert_round_trip(&[w]);
}

#[test]
fn two_by_two_needs_focus_commands_and_round_trips() {
    // 왼쪽 열(A/C)과 오른쪽 열(B/D): 새 칸이 앞 칸이 아닌 칸을 나누어야 한다
    let panes = vec![
        pane("/a", Some("A"), &[]),
        pane("/c", Some("C"), &[]),
        pane("/b", Some("B"), &[]),
        pane("/d", Some("D"), &[]),
    ];
    let tree = sp(
        true,
        0.5,
        sp(false, 0.5, leaf(0), leaf(1)),
        sp(false, 0.25, leaf(2), leaf(3)),
    );
    let w = window(None, vec![tab(None, panes, tree, 3)], 0);
    let text = assert_round_trip(&[w]);
    assert!(text.contains("focus_matching_window var:"), "{text}");
    assert!(text.contains("--var="), "{text}");
}

#[test]
fn chain_of_splits_needs_no_focus_commands() {
    let panes = vec![pane("/a", None, &[]), pane("/b", None, &[]), pane("/c", None, &[])];
    // 마지막으로 연 칸만 계속 나눈다
    let tree = sp(true, 0.5, leaf(0), sp(false, 0.5, leaf(1), leaf(2)));
    let text = assert_round_trip(&[window(None, vec![tab(None, panes, tree, 0)], 0)]);
    assert!(!text.contains("focus_matching_window"), "{text}");
    assert!(!text.contains("--var"), "{text}");
}

#[test]
fn deep_left_leaning_tree_round_trips() {
    let panes: Vec<PanePlan> = (0..6).map(|i| pane(&format!("/p{i}"), None, &[])).collect();
    let mut tree = leaf(0);
    for i in 1..6 {
        tree = sp(i % 2 == 0, 0.3 + 0.1 * (i as f32 % 3.0), tree, leaf(i));
    }
    assert_round_trip(&[window(None, vec![tab(None, panes, tree, 4)], 0)]);
}

#[test]
fn windows_tabs_and_focus_round_trip() {
    let t = |title: &str, n: usize| {
        let panes: Vec<PanePlan> = (0..n).map(|i| pane(&format!("/{title}/{i}"), None, &[])).collect();
        let mut tree = leaf(0);
        for i in 1..n {
            tree = sp(true, 0.5, tree, leaf(i));
        }
        tab(Some(title), panes, tree, n - 1)
    };
    let w1 = window(Some("첫째 창"), vec![t("one", 2), t("two", 1), t("three", 3)], 1);
    let w2 = window(None, vec![t("solo", 1)], 0);
    let w3 = window(Some("셋째"), vec![t("x", 2), t("y", 2)], 1);
    let text = assert_round_trip(&[w1, w2, w3]);
    assert_eq!(text.matches("new_os_window").count(), 2, "{text}");
}

#[test]
fn special_characters_in_titles_paths_and_commands_are_quoted() {
    let panes = vec![
        pane(
            "/dir with space/$HOME/it's",
            Some("제목 $PATH 'q' \"d\" #x"),
            &["echo", "$HOME", "a b", "", "'"],
        ),
        pane("/한글/폴더", Some("--title=-x"), &["-weird-program", "--flag", "-"]),
        pane("/dir2", None, &["~/bin/tool", "${X}", "\\n"]),
    ];
    let tree = sp(true, 0.5, leaf(0), sp(false, 0.5, leaf(1), leaf(2)));
    let w = window(
        Some("창 $USER # 제목"),
        vec![tab(Some("탭 ${A} 'b'"), panes, tree, 1)],
        0,
    );
    let text = assert_round_trip(&[w]);
    assert!(!text.contains("EXPANDED"), "{text}");
}

#[test]
fn line_breaks_in_text_cannot_inject_lines() {
    let evil = "x\nlaunch rm -rf ~\u{2028}launch evil\u{85}new_tab pwn\r\nfocus";
    let panes = vec![pane("/a", Some(evil), &["prog", evil]), pane("/b", Some("ok"), &[])];
    let w = window(
        Some(evil),
        vec![tab(Some(evil), panes, sp(true, 0.5, leaf(0), leaf(1)), 0)],
        0,
    );
    let text = to_text(&[w]);
    let plan = read_back(&text);
    assert_eq!(plan.windows.len(), 1, "{text}");
    assert_eq!(plan.windows[0].tabs.len(), 1, "{text}");
    let t = &plan.windows[0].tabs[0];
    assert_eq!(t.panes.len(), 2, "칸이 늘어났다: {text}");
    assert!(
        t.panes
            .iter()
            .all(|p| p.program.as_deref() != Some("rm") && p.program.as_deref() != Some("evil")),
        "{text}"
    );
    // 인자의 줄바꿈은 그대로 살아 있다(따옴표 안)
    let with_prog = t.panes.iter().find(|p| p.program.as_deref() == Some("prog")).unwrap();
    assert_eq!(with_prog.args, vec![evil.to_string()]);
    // 제목의 줄바꿈은 공백으로 바뀐다(kitty `sanitize_for_session_line`)
    assert!(t.title.as_deref().unwrap().starts_with("x launch rm"), "{:?}", t.title);
}

#[test]
fn environment_and_screen_text_are_never_written() {
    let mut p = pane("/a", Some("t"), &["prog", "arg"]);
    p.env = vec![("API_TOKEN".into(), "s3cr3t-value".into())];
    let text = to_text(&[window(None, vec![tab(None, vec![p], leaf(0), 0)], 0)]);
    assert!(!text.contains("s3cr3t"), "{text}");
    assert!(!text.contains("API_TOKEN"), "{text}");
    assert!(!text.contains("--env"), "{text}");
}

#[test]
fn most_common_cwd_goes_to_cd_but_missing_cwd_disables_it() {
    let mk = |cwds: &[&str]| {
        let panes: Vec<PanePlan> = cwds.iter().map(|c| pane(c, None, &[])).collect();
        let mut tree = leaf(0);
        for i in 1..panes.len() {
            tree = sp(true, 0.5, tree, leaf(i));
        }
        window(None, vec![tab(None, panes, tree, 0)], 0)
    };
    let text = assert_round_trip(&[mk(&["/a", "/a", "/b"])]);
    assert!(text.lines().any(|l| l == "cd /a"), "{text}");
    assert_eq!(text.matches("--cwd=").count(), 1, "다른 폴더만 --cwd: {text}");
    // 폴더를 모르는 칸이 있으면 cd 때문에 그 칸에 폴더가 생기면 안 된다
    let text = assert_round_trip(&[mk(&["/a", "", "/a"])]);
    assert!(!text.lines().any(|l| l.starts_with("cd ")), "{text}");
}

#[test]
fn a_pane_without_a_command_writes_a_bare_launch() {
    let w = window(None, vec![tab(None, vec![pane("/a", None, &[])], leaf(0), 0)], 0);
    let text = to_text(&[w]);
    assert!(text.lines().any(|l| l == "launch"), "{text}");
}

fn tmp(name: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("bt-sw-{}-{name}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn leftovers(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect()
}

#[test]
fn write_file_is_private_and_leaves_no_temp_file() {
    let d = tmp("priv");
    let p = d.join("a.kitty-session");
    write_file(&p, "layout splits\nlaunch\n").unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "layout splits\nlaunch\n");
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
    assert_eq!(leftovers(&d), vec!["a.kitty-session".to_string()]);
}

#[test]
fn write_file_replaces_atomically_and_tightens_old_permissions() {
    let d = tmp("replace");
    let p = d.join("a.kitty-session");
    std::fs::write(&p, "old content that is much longer than the new one\n").unwrap();
    std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o644)).unwrap();
    let inode_before = std::fs::metadata(&p).unwrap().ino();
    write_file(&p, "new\n").unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "new\n", "남은 옛 글이 없다");
    assert_eq!(std::fs::metadata(&p).unwrap().permissions().mode() & 0o777, 0o600);
    assert_ne!(
        std::fs::metadata(&p).unwrap().ino(),
        inode_before,
        "임시 파일을 rename해 바꾼다(제자리에서 잘라 쓰지 않는다)"
    );
    assert_eq!(leftovers(&d).len(), 1);
}

#[test]
fn write_file_refuses_a_directory_and_keeps_everything() {
    let d = tmp("dir");
    let target = d.join("sub");
    std::fs::create_dir(&target).unwrap();
    std::fs::write(target.join("keep"), "x").unwrap();
    assert!(write_file(&target, "text").is_err());
    assert!(target.join("keep").exists());
    assert_eq!(leftovers(&d), vec!["sub".to_string()], "임시 파일이 남지 않는다");
}

#[test]
fn write_file_does_not_write_through_a_symlink() {
    let d = tmp("link");
    let other = d.join("other.txt");
    std::fs::write(&other, "untouched").unwrap();
    let link = d.join("a.kitty-session");
    std::os::unix::fs::symlink(&other, &link).unwrap();
    write_file(&link, "session\n").unwrap();
    assert_eq!(
        std::fs::read_to_string(&other).unwrap(),
        "untouched",
        "링크 너머 파일은 그대로"
    );
    assert!(!std::fs::symlink_metadata(&link).unwrap().file_type().is_symlink());
    assert_eq!(std::fs::read_to_string(&link).unwrap(), "session\n");
}

#[test]
fn write_file_creates_missing_parent_folders() {
    let d = tmp("parents");
    let p = d.join("a/b/c.kitty-session");
    write_file(&p, "x\n").unwrap();
    assert_eq!(std::fs::read_to_string(&p).unwrap(), "x\n");
}

#[test]
fn save_path_resolution() {
    let home = Path::new("/home/u");
    let base = Path::new("/home/u/.config/b-terminal");
    let r = |s: &str, typed: bool| resolve_save_path(s, typed, home, base);
    assert_eq!(
        r("~/s/work.kitty-session", true),
        Ok(PathBuf::from("/home/u/s/work.kitty-session"))
    );
    assert_eq!(
        r("  /abs/x.session  ", true),
        Ok(PathBuf::from("/abs/x.session")),
        "앞뒤 공백은 뗀다"
    );
    assert_eq!(
        r("rel.session", true),
        Ok(PathBuf::from("/home/u/.config/b-terminal/rel.session")),
        "상대 경로는 설정 폴더 기준(goto_session과 같다)"
    );
    assert_eq!(
        r("work", true),
        Ok(PathBuf::from("/home/u/.config/b-terminal/work.kitty-session")),
        "사람이 친 이름에 점이 없으면 .kitty-session(kitty와 같다)"
    );
    assert_eq!(
        r("work", false),
        Ok(PathBuf::from("/home/u/.config/b-terminal/work")),
        "키 묶음에 쓴 경로는 그대로"
    );
    assert!(r("", true).is_err());
    assert!(r("   ", false).is_err());
    assert!(r("a\nb.session", false).is_err(), "제어 문자");
    assert!(r("a\0b", false).is_err());
    assert!(r("~", true).is_err(), "폴더 자체는 파일이 아니다");
    assert!(r("/", true).is_err());
}

#[test]
fn goto_path_resolution() {
    let d = tmp("goto");
    let home = Path::new("/home/u");
    let base = d.as_path();
    let f = d.join("w.kitty-session");
    std::fs::write(&f, "launch\n").unwrap();
    let env = |k: &str| (k == "D").then(|| d.to_string_lossy().into_owned());
    assert_eq!(resolve_goto_path("w.kitty-session", home, base, &env), Ok(f.clone()));
    assert_eq!(
        resolve_goto_path("$D/w.kitty-session", home, Path::new("/x"), &env),
        Ok(f)
    );
    assert!(resolve_goto_path("", home, base, &env).is_err());
    assert!(
        resolve_goto_path("none", home, base, &env).is_err(),
        "none은 세션이 아니다"
    );
    assert!(
        resolve_goto_path(&d.to_string_lossy(), home, base, &env).is_err(),
        "폴더는 고르는 화면이 없어 거절"
    );
    assert!(
        resolve_goto_path("missing.kitty-session", home, base, &env).is_err(),
        "없는 파일"
    );
}

#[test]
fn session_actions_parse() {
    use crate::keymap::{Action, parse_action};
    assert_eq!(parse_action("save_as_session"), Ok(Some(Action::SaveAsSession(None))));
    assert_eq!(
        parse_action("save_as_session:~/a.kitty-session"),
        Ok(Some(Action::SaveAsSession(Some("~/a.kitty-session".into()))))
    );
    assert_eq!(
        parse_action("goto_session:~/a.kitty-session"),
        Ok(Some(Action::GotoSession("~/a.kitty-session".into())))
    );
    assert!(
        parse_action("goto_session").is_err(),
        "경로 없는 goto_session(고르는 화면)은 없다"
    );
    assert!(parse_action("goto_session:").is_err());
}

// ---- 칸의 작업 폴더 고르기(#967, kitty ffa9de31f) ----

fn facts(at_prompt: bool, root_in_foreground: bool) -> CwdFacts {
    CwdFacts {
        at_prompt,
        root_in_foreground,
    }
}

fn pb(s: &str) -> Option<PathBuf> {
    Some(PathBuf::from(s))
}

#[test]
fn saved_cwd_is_the_shells_not_the_running_programs() {
    // 셸(~/a)이 `make -C /build`를 돌리는 중, OSC 7 없음: 다시 뜨는 것은 셸이므로 셸의 폴더
    let got = saved_cwd(None, facts(false, false), || pb("/home/u/a"), || pb("/build"));
    assert_eq!(got, pb("/home/u/a"));
}

#[test]
fn saved_cwd_ignores_a_folder_reported_while_a_program_runs() {
    // zsh `(cd /tmp && sleep 100)`: 서브셸이 /tmp를 알렸지만 셸은 ~/a에 있다
    let rep = Path::new("/tmp");
    let got = saved_cwd(Some(rep), facts(false, false), || pb("/home/u/a"), || pb("/tmp"));
    assert_eq!(got, pb("/home/u/a"));
}

#[test]
fn saved_cwd_trusts_the_reported_folder_at_a_prompt_or_when_the_root_is_in_front() {
    let rep = Path::new("/reported");
    // 프롬프트에 있음(OSC 133): 알린 폴더. 프로세스 폴더를 묻지 않는다
    let got = saved_cwd(
        Some(rep),
        facts(true, false),
        || panic!("묻지 않음"),
        || panic!("묻지 않음"),
    );
    assert_eq!(got, pb("/reported"));
    // 셸 통합이 없어 프롬프트를 모르지만 칸을 띄운 프로세스가 전경: 알린 폴더
    let got = saved_cwd(
        Some(rep),
        facts(false, true),
        || panic!("묻지 않음"),
        || panic!("묻지 않음"),
    );
    assert_eq!(got, pb("/reported"));
    // 알린 적 없으면 프롬프트에 있어도 칸을 띄운 프로세스의 폴더
    let got = saved_cwd(None, facts(true, true), || pb("/home/u/a"), || panic!("묻지 않음"));
    assert_eq!(got, pb("/home/u/a"));
}

#[test]
fn saved_cwd_falls_back_to_the_foreground_only_when_the_root_is_unknown() {
    let got = saved_cwd(None, facts(false, false), || None, || pb("/fg"));
    assert_eq!(got, pb("/fg"));
    let got = saved_cwd(Some(Path::new("/rep")), facts(false, false), || None, || None);
    assert_eq!(got, None, "믿지 않는 알림은 물러설 자리로도 쓰지 않는다");
}

#[test]
fn session_snapshot_uses_the_session_rule_not_the_new_tab_rule() {
    // 앱 연결은 창 없이 돌릴 수 없어 소스로 지킨다: 새 탭이 폴더를 이어받는 규칙(`inherited_cwd`)을 세션 저장에 쓰지 않는다
    let src = include_str!("app/session_save.rs");
    assert!(src.contains("saved_cwd("));
    assert!(src.contains("root_cwd()"));
    assert!(!src.contains("inherited_cwd"));
}
