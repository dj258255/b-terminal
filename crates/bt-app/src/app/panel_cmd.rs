//! 화면 가장자리에 고정되는 패널 창을 열고 보이고 숨기는 앱 쪽 연결(#970, kitty `panel`).
//! 자리·크기 계산은 `panel`(순수 함수), 화면 영역 고르기는 퀵 터미널과 같은 `screen_area`를 쓴다.
//! 퀵 터미널과 다른 점: 포커스를 잃어도 숨지 않고, 움직임이 없고, 창 상태 복원·세션 저장에 들지 않는다.
//! 패널을 여는 길은 사용자가 쓴 키 묶음·메뉴와 세션 파일뿐이다(프로그램 출력·소켓·AppleScript로는 열지 않는다)

use winit::dpi::{LogicalPosition, LogicalSize};
use winit::event_loop::ActiveEventLoop;

use super::App;
use crate::panel::PanelState;
use crate::session_file::PanelPlan;
use bt_core::panel::PanelSpec;
use bt_term::SpawnOptions;

impl App {
    /// `toggle_panel`: 설정(`panel-*`)의 패널이 없으면 열고, 있으면 보이고 숨긴다
    pub(super) fn toggle_panel(&mut self, event_loop: &ActiveEventLoop) {
        let existing = std::iter::once(&self.w)
            .chain(&self.others)
            .find(|w| w.panel.is_some_and(|p| p.toggled))
            .and_then(|w| w.id());
        let Some(id) = existing else {
            self.open_config_panel(event_loop);
            return;
        };
        self.switch_to(id);
        let Some(g) = &self.w.gfx else { return };
        if g.window.is_visible() == Some(true) {
            g.window.set_visible(false);
        } else {
            self.place_panel(event_loop, true);
            self.last_focused = Some(id);
        }
    }

    /// 설정의 `panel-*` 모양과 `panel-command`로 패널을 연다. 명령은 셸을 거치지 않고 빈칸으로 갈라 인자 배열로 띄운다.
    /// 명령이 없으면 기본 셸이다(`command` 설정은 따르지 않는다)
    fn open_config_panel(&mut self, event_loop: &ActiveEventLoop) {
        let mut opts = self.default_spawn();
        (opts.program, opts.args) = (None, Vec::new());
        if let Some(cmd) = self.config.panel_command.clone() {
            match crate::cliact::split_command(&cmd) {
                Ok(argv) if !argv.is_empty() => {
                    opts.program = Some(argv[0].clone());
                    opts.args = argv[1..].to_vec();
                }
                Ok(_) => {}
                Err(e) => {
                    self.toast(format!("panel-command를 읽지 못했습니다: {e}"));
                    return;
                }
            }
        }
        let spec = self.config.panel;
        self.open_panel(event_loop, spec, opts, true, true);
    }

    /// 패널 창 하나를 만든다. `focus`가 거짓이면 보이기만 하고 포커스를 가져오지 않는다(세션 파일로 열 때)
    fn open_panel(
        &mut self,
        event_loop: &ActiveEventLoop,
        spec: PanelSpec,
        opts: SpawnOptions,
        toggled: bool,
        focus: bool,
    ) -> bool {
        // 퀵 창과 같은 모양(테두리 없음, 처음엔 보이지 않음)으로 만들고 자리·층은 아래에서 정한다
        if self.open_window_with(event_loop, opts, true).is_none() {
            return false;
        }
        self.w.panel = Some(PanelState { spec, toggled });
        self.place_panel(event_loop, focus);
        true
    }

    /// 지금 창(패널)을 고른 화면의 가장자리에 놓고 보인다
    fn place_panel(&mut self, event_loop: &ActiveEventLoop, focus: bool) {
        let Some(state) = self.w.panel else { return };
        let Some(area) = self.screen_area(event_loop, self.config.panel_screen) else {
            return;
        };
        let Some(m) = self.chrome_metrics() else { return };
        let (cell, scale) = ((m.width, m.height), self.scale.max(0.1));
        let want = crate::panel::wanted_size(&state.spec, |cols, rows| {
            let (w, h) = self.window_inner_for(Some((cols, rows)), cell);
            (f64::from(w) / scale, f64::from(h) / scale)
        });
        let frame = crate::panel::frame(&state.spec, area, want);
        let Some(g) = &self.w.gfx else { return };
        // 보통 창의 최소 크기(320x200)가 한두 줄짜리 패널을 막지 않게 한다
        g.window.set_min_inner_size(None::<LogicalSize<f64>>);
        g.window.set_window_level(crate::panel::window_level(state.spec.layer));
        // 포커스를 받지 않고 열리는 패널(세션 파일)도 모든 Space에 있고 창 순환에서 빠지게, 보이기 전에 단다(#987)
        crate::panel::apply_space_behavior(&g.window);
        let _ = g.window.request_inner_size(LogicalSize::new(frame.w, frame.h));
        g.window.set_outer_position(LogicalPosition::new(frame.x, frame.y));
        g.window.set_visible(true);
        if focus {
            g.window.focus_window();
        }
        log::debug!("패널: 영역 {area:?}, 자리 {frame:?}, 원하는 크기 {want:?}");
        #[cfg(target_os = "macos")]
        log::debug!(
            "패널: Space 동작 {:?}",
            crate::nswin::collection_behavior_bits(&g.window)
        );
    }

    /// 세션 파일의 `launch --type=os-panel`로 정한 패널들을 연다. 포커스는 가져오지 않고, 열기 전의 창이 지금 창으로 남는다
    pub(super) fn open_plan_panels(&mut self, event_loop: &ActiveEventLoop, panels: &[PanelPlan]) {
        let main = self.w.id();
        for p in panels {
            let opts = self.plan_spawn_options(&p.pane);
            if self.open_panel(event_loop, p.spec, opts, false, false)
                && let Some(t) = p.pane.title.as_deref().and_then(super::clean_user_title)
                && let Some(id) = self.w.tabs.first().map(|g| g.focus)
            {
                self.set_user_title(id, &t);
            }
        }
        if let Some(id) = main {
            self.switch_to(id);
            self.last_focused = Some(id);
        }
    }
}
