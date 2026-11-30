//! 유니코드 글자 넣기(#969, kitty `unicode_input` kitten)의 앱 쪽 연결. 모델은 `crate::unicode_input`, 목록 화면은 명령 팔레트(`palette_unicode`)를 다시 쓴다.
//! 여기는 목록을 열고, 고른 글자를 사람이 친 글(IME 확정 글)과 같은 함수(`commit_text`)에 넘기는 것만 한다.
//! 붙여넣기 길(`paste`)이 아니라 타자 길이다: 글자 하나는 붙여넣은 글이 아니라 친 글이라 괄호 붙여넣기 틀·붙여넣기 확인이 붙으면 안 된다.
//! 새 PTY 쓰기 길을 만들지 않는다: 읽기 전용 칸 거름, vi 복사 모드의 입력 막힘, 확인 막대·힌트 중의 입력 막힘, 입력 함께 보내기가 그대로 걸린다

use super::App;

impl App {
    /// `input_unicode_character`: 글자 찾기 목록을 연다. 이미 열려 있으면 닫는다. 스크립트(AppleScript·제어 소켓의 키)가 부르면 열지 않는다.
    /// 읽기 전용 칸이거나 vi 복사 모드이면 알리고 열지 않는다(고른 글자가 갈 곳이 없다)
    pub(super) fn open_unicode_input(&mut self) {
        if self.scripted {
            return;
        }
        if self.w.palette.is_some() && self.w.palette_unicode {
            self.w.palette = None;
            return;
        }
        if self.unicode_blocked() {
            return;
        }
        // 이름 표는 처음 쓸 때 한 번 만든다(디버그 빌드에서 0.5초쯤, 릴리스 빌드는 재지 않았다). 목록을 연 사이에 미리 만들어 첫 글자 입력이 멈추지 않게 한다
        std::thread::spawn(crate::unicode_input::warm_up);
        self.w.palette_history = false;
        self.w.palette_unicode = true;
        // 처음에는 아무것도 고르지 않는다: 글자를 치기 전에 Enter가 자주 쓰는 글자 하나를 넣지 않게 한다
        self.w.palette = Some((String::new(), None));
    }

    /// 글자를 넣을 수 없는 상태인가. 그렇면 이유를 알린다
    fn unicode_blocked(&mut self) -> bool {
        if self.active_pane().is_some_and(|t| t.session.readonly()) {
            self.toast("읽기 전용 칸에는 넣을 수 없습니다".into());
            return true;
        }
        if self.copy_mode_on() {
            self.toast("복사 모드에서는 글자를 넣을 수 없습니다".into());
            return true;
        }
        false
    }

    /// 목록에서 고른 글자를 넣는다. 넣을 수 없는 글자(제어 문자 등)는 목록에 없지만 여기서도 다시 막는다
    pub(super) fn unicode_pick(&mut self, c: char) {
        self.w.palette_unicode = false;
        if self.scripted || !crate::unicode_input::insertable(c) || self.unicode_blocked() {
            return;
        }
        let mut buf = [0u8; 4];
        self.commit_text(c.encode_utf8(&mut buf));
    }
}

#[cfg(test)]
mod tests {
    /// 이 파일의 함수 본문(주석 제외)만 본다
    fn body(name: &str) -> String {
        let src = include_str!("unicode_input_cmd.rs");
        let start = src.find(&format!("fn {name}(")).expect(name);
        let end = start + src[start..].find("\n    }\n").expect("끝");
        src[start..end]
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// 고른 글자는 사람이 친 글(IME 확정 글)의 길 `commit_text`로만 간다. 붙여넣기 길·PTY 쓰기 함수를 곧바로 부르는 새 길이 생기면 막는다
    #[test]
    fn picked_char_goes_through_the_typed_text_function_only() {
        let b = body("unicode_pick");
        assert!(b.contains("self.commit_text("));
        for banned in [
            "self.paste(",
            "paste_to(",
            "paste_into",
            "encode_paste",
            "write_input",
            "write_active",
            "write_pane",
            "session.write",
            "broadcast",
            "Bracketed",
        ] {
            assert!(!b.contains(banned), "unicode_pick이 {banned}를 쓴다");
        }
    }

    /// 넣기 전에 다시 거른다: 넣을 수 있는 글자인가, 스크립트가 아닌가, 읽기 전용·복사 모드가 아닌가
    #[test]
    fn pick_rechecks_before_writing() {
        let b = body("unicode_pick");
        let check = b.find("insertable(c)").expect("글자 검사");
        let blocked = b.find("self.unicode_blocked()").expect("읽기 전용·복사 모드 검사");
        let scripted = b.find("self.scripted").expect("스크립트 검사");
        let write = b.find("self.commit_text(").expect("넣기");
        assert!(check < write && blocked < write && scripted < write);
        let blocked_fn = body("unicode_blocked");
        assert!(blocked_fn.contains("t.session.readonly()") && blocked_fn.contains("self.copy_mode_on()"));
    }

    /// 목록은 스크립트가 열 수 없다(AppleScript `perform action`과 제어 소켓 키는 일하는 동안 `scripted`를 켠다)
    #[test]
    fn opening_is_refused_while_scripted() {
        let b = body("open_unicode_input");
        let scripted = b.find("if self.scripted {").expect("스크립트 거름");
        let open = b.find("self.w.palette_unicode = true;").expect("열기");
        assert!(scripted < open);
    }

    /// 스크립트 길은 동작 해석에서도 닫는다: AppleScript `perform action`이 이 동작을 풀지 못한다
    #[test]
    fn script_action_resolver_closes_it() {
        let src = include_str!("script.rs");
        let start = src.find("pub fn resolve_script_action(").expect("해석기");
        let end = start + src[start..].find("\n}\n").expect("끝");
        assert!(src[start..end].contains("Action::UnicodeInput"));
    }

    /// 팔레트가 유니코드 목록으로 열리는 길: 동작이 켜고, 항목을 검색어에서 만들고, 명령 팔레트를 열 때 끄고, 붙여넣기 기록 목록이 열릴 때도 끈다
    #[test]
    fn palette_shows_the_unicode_list_only_when_opened_for_it() {
        let app = include_str!("../app.rs");
        let start = app.find("fn palette_entries(").unwrap();
        let end = start + app[start..].find("\n    }\n").unwrap();
        let b = &app[start..end];
        assert!(b.contains("if self.w.palette_unicode {") && b.contains("unicode_entries(query)"));
        let toggle = app.find("Action::TogglePalette =>").unwrap();
        assert!(app[toggle..toggle + 160].contains("self.w.palette_unicode = false;"));
        assert!(app.contains("Action::UnicodeInput => self.open_unicode_input(),"));
        assert!(app.contains("Some(crate::palette::Command::UnicodeChar(c)) => self.unicode_pick(c),"));
        assert!(include_str!("paste_history_cmd.rs").contains("self.w.palette_unicode = false;"));
        assert!(body("open_unicode_input").contains("self.w.palette_history = false;"));
    }

    /// `commit_text`가 팔레트·찾기·제목 입력이 열려 있으면 거기로 보내므로, 목록을 닫은 뒤에 넣어야 한다(`unicode_pick`은 팔레트 키가 목록을 닫은 뒤에 불린다)
    #[test]
    fn palette_is_closed_before_the_pick_runs() {
        let app = include_str!("../app.rs");
        let at = app.find("Some(crate::palette::Command::UnicodeChar(c))").unwrap();
        let enter = app[..at].rfind("Key::Named(NamedKey::Enter) =>").unwrap();
        let closed = app[enter..at].find("self.w.palette = None;").expect("먼저 닫는다");
        assert!(closed < at - enter);
    }
}
