//! 붙여넣기 기록(#961)의 앱 쪽 연결. 모델은 `crate::paste_history`, 목록 화면은 명령 팔레트(`palette_history`)를 다시 쓴다.
//! 여기는 기록할 자리를 가리고, 목록을 열고, 고른 글을 사람의 붙여넣기 함수(`App::paste`)에 넘기는 것만 한다.
//! 고른 글을 PTY에 쓰는 길을 따로 만들지 않는다: 읽기 전용 칸 거름, 붙여넣기 확인, 괄호 붙여넣기 틀, 위험 제어 바이트 바꾸기가 그대로 걸린다

use super::App;

impl App {
    /// 복사한 글·붙여넣은 글을 기록한다. 스크립트가 한 일, 암호 입력 중, 보안 입력 중이면 하지 않는다.
    /// 프로그램이 OSC 52로 쓴 글(`store_clipboard`)과 제어 소켓의 `send`는 여기를 부르지 않는다
    pub(super) fn record_paste_history(&mut self, text: &str) {
        let (password, secure) = self.focused_private();
        if crate::paste_history::recordable(password, secure, self.scripted) {
            self.paste_history.record(text);
        }
    }

    /// 사람이 클립보드·선택 클립보드·가운데 단추·오른쪽 클릭으로 붙여넣는다: 기록하고 사람의 붙여넣기 길(`paste`)로 간다.
    /// 읽기 전용 칸에는 붙여넣지 못하므로 기록하지도 않는다
    pub(super) fn paste_typed(&mut self, text: String) {
        if self.active_pane().is_some_and(|t| !t.session.readonly()) {
            self.record_paste_history(&text);
        }
        self.paste(text);
    }

    /// `paste_from_history`: 기록 목록을 연다. 이미 열려 있으면 닫는다. 꺼져 있거나 비었거나 읽기 전용 칸이면 알리고 열지 않는다
    pub(super) fn open_paste_history(&mut self) {
        if self.w.palette.is_some() && self.w.palette_history {
            self.w.palette = None;
            return;
        }
        if self.paste_history.limit() == 0 {
            self.toast("붙여넣기 기록이 꺼져 있습니다(paste-history-size = 0)".into());
            return;
        }
        if self.active_pane().is_some_and(|t| t.session.readonly()) {
            self.toast("읽기 전용 칸에는 붙여넣을 수 없습니다".into());
            return;
        }
        if self.paste_history.len() == 0 {
            self.toast("붙여넣기 기록이 비어 있습니다".into());
            return;
        }
        self.w.palette_history = true;
        self.w.palette_unicode = false;
        // 맨 위(가장 최근 글)를 미리 고른다: Enter만 눌러도 방금 쓴 글이 붙는다
        self.w.palette = Some((String::new(), Some(0)));
    }

    /// 목록에서 고른 글을 붙인다. 목록을 연 사이에 기록에서 밀려난 글이면 아무것도 하지 않는다
    pub(super) fn paste_history_pick(&mut self, id: u64) {
        self.w.palette_history = false;
        let Some(text) = self.paste_history.get(id).map(|i| i.text.clone()) else {
            return;
        };
        self.paste_history.touch(id);
        self.paste(text);
    }
}

#[cfg(test)]
mod tests {
    /// 이 파일의 함수 본문(주석 제외)만 본다
    fn body(name: &str) -> String {
        let src = include_str!("paste_history_cmd.rs");
        let start = src.find(&format!("fn {name}(")).expect(name);
        let end = start + src[start..].find("\n    }\n").expect("끝");
        src[start..end]
            .lines()
            .filter(|l| !l.trim_start().starts_with("//"))
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// 고른 글은 사람의 붙여넣기 함수 `paste`로만 간다. PTY에 쓰는 함수·인코더를 곧바로 부르는 새 길이 생기면 막는다
    #[test]
    fn picked_text_goes_through_the_human_paste_function_only() {
        let b = body("paste_history_pick");
        assert!(b.contains("self.paste(text)"));
        for banned in [
            "paste_into",
            "paste_to(",
            "paste_into_group",
            "write_input",
            "session.write",
            "encode_paste",
            "broadcast::",
        ] {
            assert!(!b.contains(banned), "paste_history_pick이 {banned}를 직접 쓴다");
        }
    }

    /// 사람의 붙여넣기도 `paste`를 지나고, 기록 말고는 하는 일이 없다
    #[test]
    fn typed_paste_records_then_uses_paste() {
        let b = body("paste_typed");
        assert!(b.contains("self.record_paste_history(&text)") && b.contains("self.paste(text)"));
        assert!(!b.contains("write_input") && !b.contains("encode_paste"));
    }

    /// 기록은 `recordable`(암호·보안 입력·스크립트 거름) 하나를 지나서만 한다
    #[test]
    fn recording_is_gated_by_recordable() {
        let b = body("record_paste_history");
        assert!(b.contains("recordable(password, secure, self.scripted)"));
        assert!(b.contains("self.focused_private()"));
    }

    /// 기록에 글을 넣는 곳 목록. 프로그램이 OSC 52로 쓰는 길(`store_clipboard`·`on_clipboard_store`)과 제어 소켓·AppleScript의 글 넣기
    /// (`Call::Send`·`paste_dropped`·`input text`)는 기록하지 않는다. 새 호출이 생기면 이 시험이 알려 사람이 판단하게 한다
    #[test]
    fn only_human_paths_record() {
        let app = include_str!("../app.rs");
        let sites: Vec<usize> = app.match_indices("record_paste_history(").map(|(i, _)| i).collect();
        assert_eq!(
            sites.len(),
            2,
            "app.rs의 기록 호출: 사람의 복사(copy_selection_as)와 힌트 붙여넣기: {sites:?}"
        );
        for banned_fn in [
            "fn store_clipboard(",
            "fn on_clipboard_store(",
            "fn paste_dropped(",
            "fn paste_to(",
        ] {
            let start = app.find(banned_fn).expect(banned_fn);
            let end = start + app[start..].find("\n    }\n").unwrap();
            let b = &app[start..end];
            assert!(
                !b.contains("record_paste_history") && !b.contains("paste_typed"),
                "{banned_fn}가 기록한다"
            );
        }
        let script = include_str!("script.rs");
        assert!(!script.contains("record_paste_history") && !script.contains("paste_typed"));
    }

    /// 스크립트 길(AppleScript 명령 전체, 제어 소켓의 키)은 일하는 동안 `scripted`를 켜 두어 복사·붙여넣기 동작도 기록하지 않는다
    #[test]
    fn script_paths_mute_recording() {
        let script = include_str!("script.rs");
        let on = script.find("fn on_script(").unwrap();
        let body = &script[on..on + script[on..].find("\n    }\n").unwrap()];
        let set = body.find("self.scripted = true;").expect("켠다");
        let run = body.find("self.run_script(").expect("실행");
        let unset = body.find("self.scripted = false;").expect("끈다");
        assert!(set < run && run < unset, "실행하는 동안만 켠다");
        let app = include_str!("../app.rs");
        let call = app.find("Call::SendKey { tab, key, modifiers } =>").expect("SendKey");
        let end = call + app[call..].find("Call::GetText").unwrap();
        let b = &app[call..end];
        let set = b.find("self.scripted = true;").expect("켠다");
        let last = b.rfind("self.send_script_key(").expect("키 보내기");
        let unset = b.find("self.scripted = false;").expect("끈다");
        assert!(set < last && last < unset, "누름과 뗌 모두 켠 동안 보낸다");
    }

    /// 팔레트가 기록 목록으로 열리는 길: `paste_from_history`가 켜고, 같은 팔레트의 항목을 기록으로 바꾸고, 명령 목록을 열 때 끈다
    #[test]
    fn palette_shows_the_history_only_when_opened_for_it() {
        let app = include_str!("../app.rs");
        let start = app.find("fn palette_entries(").unwrap();
        let end = start + app[start..].find("\n    }\n").unwrap();
        let b = &app[start..end];
        assert!(b.contains("if self.w.palette_history {") && b.contains("history_entries(&self.paste_history)"));
        assert!(body("open_paste_history").contains("self.w.palette_history = true;"));
        let toggle = app.find("Action::TogglePalette =>").unwrap();
        assert!(app[toggle..toggle + 120].contains("self.w.palette_history = false;"));
        assert!(app.contains("Action::PasteFromHistory => self.open_paste_history(),"));
    }

    /// `copy-on-select`의 자동 복사는 기록하지 않고, 복사 명령은 기록한다
    #[test]
    fn auto_copy_does_not_record() {
        let app = include_str!("../app.rs");
        let start = app.find("fn copy_on_select_now(").unwrap();
        let end = start + app[start..].find("\n    }\n").unwrap();
        assert!(app[start..end].contains("copy_selection_as(bt_term::CopyFormat::Mixed, false)"));
        assert!(app.contains("self.copy_selection_as(format, true)"));
    }
}
