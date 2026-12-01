//! 화면 가장자리에 고정되는 패널 창의 자리·크기 계산(#970, kitty `panel`). 창과 상관없는 순수 함수라 여기서 테스트한다.
//! 좌표는 논리 점(point), 원점은 주 화면 왼쪽 위다(`quick`과 같다). 화면 영역 고르기는 퀵 터미널 것을 다시 쓴다

use crate::quick::Rect;
use bt_core::panel::{PanelDim, PanelEdge, PanelLayer, PanelSpec};

/// 패널이 가질 수 있는 가장 작은 변(점). 여백이 영역을 넘어도 창이 사라지지 않게
const MIN_SIDE: f64 = 1.0;

/// 창 하나가 패널일 때 붙는 상태
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelState {
    pub spec: PanelSpec,
    /// `toggle_panel`이 보이고 숨기는 패널(설정의 `panel-*`로 연 것). 세션 파일로 연 패널은 아니다
    pub toggled: bool,
}

/// 줄·칸을 점으로 바꾼 원하는 크기 `(폭, 높이)`. 0은 그 축을 끝까지(자리 계산에서 영역 크기로 정한다).
/// `cells_to_pt(칸, 줄)`은 그 칸 수만큼의 격자가 차지하는 점 크기(패딩·위쪽 비움 포함)를 준다
pub fn wanted_size(spec: &PanelSpec, cells_to_pt: impl Fn(u32, u32) -> (f64, f64)) -> (f64, f64) {
    let cells = |d: PanelDim| match d {
        PanelDim::Cells(n) => n.max(1),
        PanelDim::Px(_) => 1,
    };
    let (cw, ch) = cells_to_pt(cells(spec.columns), cells(spec.lines));
    let pick = |d: PanelDim, from_cells: f64| match d {
        PanelDim::Cells(0) | PanelDim::Px(0) => 0.0,
        PanelDim::Cells(_) => from_cells,
        PanelDim::Px(p) => f64::from(p),
    };
    (pick(spec.columns, cw), pick(spec.lines, ch))
}

/// 한 축의 길이: 0·음수·NaN은 `avail`(끝까지), 그보다 크면 `avail`까지, 1점 아래로는 줄지 않는다
fn axis(want: f64, avail: f64) -> f64 {
    let avail = avail.max(MIN_SIDE);
    if want.is_nan() || want <= 0.0 {
        avail
    } else {
        want.min(avail).max(MIN_SIDE)
    }
}

/// 영역을 여백만큼 줄인다. 여백이 영역을 다 먹어도 폭·높이는 1점 이상 남는다
fn inset(area: Rect, top: f64, left: f64, bottom: f64, right: f64) -> Rect {
    let l = left.min(area.w - MIN_SIDE).max(0.0);
    let r = right.min(area.w - l - MIN_SIDE).max(0.0);
    let t = top.min(area.h - MIN_SIDE).max(0.0);
    let b = bottom.min(area.h - t - MIN_SIDE).max(0.0);
    Rect {
        x: area.x + l,
        y: area.y + t,
        w: (area.w - l - r).max(MIN_SIDE),
        h: (area.h - t - b).max(MIN_SIDE),
    }
}

/// 패널이 놓일 자리. `area`는 메뉴 막대·Dock을 뺀 화면 영역, `want`는 `wanted_size`
pub fn frame(spec: &PanelSpec, area: Rect, want: (f64, f64)) -> Rect {
    let (mt, ml, mb, mr) = (
        f64::from(spec.margin_top),
        f64::from(spec.margin_left),
        f64::from(spec.margin_bottom),
        f64::from(spec.margin_right),
    );
    // kitty 문서: margin-top은 아래 패널에, margin-left는 오른쪽 패널에, margin-bottom은 위 패널에, margin-right는 왼쪽 패널에 뜻이 없다
    match spec.edge {
        PanelEdge::Top => {
            let i = inset(area, mt, ml, 0.0, mr);
            Rect {
                h: axis(want.1, i.h),
                ..i
            }
        }
        PanelEdge::Bottom => {
            let i = inset(area, 0.0, ml, mb, mr);
            let h = axis(want.1, i.h);
            Rect {
                y: i.y + i.h - h,
                h,
                ..i
            }
        }
        PanelEdge::Left => {
            let i = inset(area, mt, ml, mb, 0.0);
            Rect {
                w: axis(want.0, i.w),
                ..i
            }
        }
        PanelEdge::Right => {
            let i = inset(area, mt, 0.0, mb, mr);
            let w = axis(want.0, i.w);
            Rect {
                x: i.x + i.w - w,
                w,
                ..i
            }
        }
        PanelEdge::Center => inset(area, mt, ml, mb, mr),
        PanelEdge::Corner => {
            let i = inset(area, mt, ml, 0.0, 0.0);
            Rect {
                w: axis(want.0, i.w),
                h: axis(want.1, i.h),
                ..i
            }
        }
        PanelEdge::CenterSized => {
            let (w, h) = (axis(want.0, area.w), axis(want.1, area.h));
            Rect {
                x: area.x + (area.w - w) / 2.0,
                y: area.y + (area.h - h) / 2.0,
                w,
                h,
            }
        }
    }
}

/// 창 층. macOS의 kitty는 `bottom`을 보통 창 바로 아래, `top`·`overlay`를 메뉴 층 가까이에 두지만
/// winit은 보통 위·보통 아래만 주므로 `top`·`overlay`는 같다
pub fn window_level(layer: PanelLayer) -> winit::window::WindowLevel {
    match layer {
        PanelLayer::Bottom => winit::window::WindowLevel::AlwaysOnBottom,
        PanelLayer::Top | PanelLayer::Overlay => winit::window::WindowLevel::AlwaysOnTop,
    }
}

/// 패널 창을 모든 Space에 두고 Cmd-` 창 순환에서 뺀다(kitty macOS: `CanJoinAllSpaces | Stationary | IgnoresCycle`).
/// 그 창의 `NSWindow`를 주소로 찾아 단다(`nswin::find`). 포커스를 받지 않고 열린 패널(세션 파일)에도 달린다(#987).
/// macOS 밖에서는 하는 일이 없다
#[cfg(target_os = "macos")]
pub fn apply_space_behavior(window: &winit::window::Window) {
    if let Some(w) = crate::nswin::find(window) {
        w.setCollectionBehavior(collection_behavior());
    }
}

#[cfg(not(target_os = "macos"))]
pub fn apply_space_behavior(_window: &winit::window::Window) {}

#[cfg(target_os = "macos")]
fn collection_behavior() -> objc2_app_kit::NSWindowCollectionBehavior {
    use objc2_app_kit::NSWindowCollectionBehavior as B;
    B::CanJoinAllSpaces | B::Stationary | B::IgnoresCycle
}

#[cfg(test)]
mod tests {
    use super::*;

    const AREA: Rect = Rect {
        x: 0.0,
        y: 25.0,
        w: 1000.0,
        h: 700.0,
    };

    fn spec(edge: PanelEdge) -> PanelSpec {
        PanelSpec {
            edge,
            ..PanelSpec::default()
        }
    }

    fn r(x: f64, y: f64, w: f64, h: f64) -> Rect {
        Rect { x, y, w, h }
    }

    #[test]
    fn wanted_size_turns_cells_into_points_and_keeps_px() {
        // 칸 하나가 8x16점, 위쪽 비움이 4점이라고 치는 변환
        let cells = |c: u32, l: u32| (f64::from(c) * 8.0, f64::from(l) * 16.0 + 4.0);
        let mut s = spec(PanelEdge::Top);
        s.lines = PanelDim::Cells(2);
        assert_eq!(wanted_size(&s, cells), (8.0, 36.0), "columns 기본 1칸");
        s.columns = PanelDim::Cells(40);
        assert_eq!(wanted_size(&s, cells), (320.0, 36.0));
        s.lines = PanelDim::Px(90);
        s.columns = PanelDim::Px(300);
        assert_eq!(wanted_size(&s, cells), (300.0, 90.0), "px는 그대로");
        s.lines = PanelDim::Cells(0);
        s.columns = PanelDim::Px(0);
        assert_eq!(wanted_size(&s, cells), (0.0, 0.0), "0은 끝까지");
    }

    #[test]
    fn edges_stick_to_the_visible_area_like_kitty_on_macos() {
        let want = (200.0, 60.0);
        assert_eq!(frame(&spec(PanelEdge::Top), AREA, want), r(0.0, 25.0, 1000.0, 60.0));
        assert_eq!(frame(&spec(PanelEdge::Bottom), AREA, want), r(0.0, 665.0, 1000.0, 60.0));
        assert_eq!(frame(&spec(PanelEdge::Left), AREA, want), r(0.0, 25.0, 200.0, 700.0));
        assert_eq!(frame(&spec(PanelEdge::Right), AREA, want), r(800.0, 25.0, 200.0, 700.0));
        // 가운데: 크기 값은 쓰지 않고 영역 전체
        assert_eq!(frame(&spec(PanelEdge::Center), AREA, want), AREA);
        // none은 왼쪽 위에 정한 크기로, center-sized는 가운데에
        assert_eq!(frame(&spec(PanelEdge::Corner), AREA, want), r(0.0, 25.0, 200.0, 60.0));
        assert_eq!(
            frame(&spec(PanelEdge::CenterSized), AREA, want),
            r(400.0, 345.0, 200.0, 60.0)
        );
    }

    #[test]
    fn margins_apply_only_where_kitty_documents_them() {
        let mut s = spec(PanelEdge::Top);
        s.margin_top = 10;
        s.margin_left = 20;
        s.margin_right = 30;
        s.margin_bottom = 99; // 위쪽 패널에는 뜻이 없다
        assert_eq!(frame(&s, AREA, (0.0, 60.0)), r(20.0, 35.0, 950.0, 60.0));
        let mut s = spec(PanelEdge::Bottom);
        s.margin_bottom = 10;
        s.margin_left = 20;
        s.margin_right = 30;
        s.margin_top = 99;
        assert_eq!(frame(&s, AREA, (0.0, 60.0)), r(20.0, 655.0, 950.0, 60.0));
        let mut s = spec(PanelEdge::Left);
        s.margin_left = 5;
        s.margin_top = 10;
        s.margin_bottom = 20;
        s.margin_right = 99;
        assert_eq!(frame(&s, AREA, (200.0, 0.0)), r(5.0, 35.0, 200.0, 670.0));
        let mut s = spec(PanelEdge::Right);
        s.margin_right = 5;
        s.margin_top = 10;
        s.margin_bottom = 20;
        s.margin_left = 99;
        assert_eq!(frame(&s, AREA, (200.0, 0.0)), r(795.0, 35.0, 200.0, 670.0));
        // center는 네 여백으로 줄고, corner는 여백만큼 옮기고, center-sized는 여백을 쓰지 않는다
        let mut s = spec(PanelEdge::Center);
        (s.margin_top, s.margin_left, s.margin_bottom, s.margin_right) = (1, 2, 3, 4);
        assert_eq!(frame(&s, AREA, (0.0, 0.0)), r(2.0, 26.0, 994.0, 696.0));
        let mut s = spec(PanelEdge::Corner);
        (s.margin_top, s.margin_left) = (7, 9);
        assert_eq!(frame(&s, AREA, (200.0, 60.0)), r(9.0, 32.0, 200.0, 60.0));
        let mut s = spec(PanelEdge::CenterSized);
        (s.margin_top, s.margin_left) = (7, 9);
        assert_eq!(frame(&s, AREA, (200.0, 60.0)), r(400.0, 345.0, 200.0, 60.0));
    }

    #[test]
    fn sizes_are_clamped_into_the_area() {
        // 0·음수·NaN은 끝까지, 영역보다 크면 영역까지
        assert_eq!(frame(&spec(PanelEdge::Top), AREA, (0.0, 0.0)).h, 700.0);
        assert_eq!(frame(&spec(PanelEdge::Top), AREA, (0.0, -5.0)).h, 700.0);
        assert_eq!(frame(&spec(PanelEdge::Top), AREA, (0.0, f64::NAN)).h, 700.0);
        assert_eq!(frame(&spec(PanelEdge::Top), AREA, (0.0, 9999.0)).h, 700.0);
        assert_eq!(frame(&spec(PanelEdge::Left), AREA, (9999.0, 0.0)).w, 1000.0);
        assert_eq!(frame(&spec(PanelEdge::Left), AREA, (f64::INFINITY, 0.0)).w, 1000.0);
        assert_eq!(frame(&spec(PanelEdge::CenterSized), AREA, (5000.0, 5000.0)), AREA);
        // 아래 패널이 영역보다 커도 영역 밖으로 나가지 않는다
        let f = frame(&spec(PanelEdge::Bottom), AREA, (0.0, 9999.0));
        assert_eq!((f.y, f.h), (25.0, 700.0));
        // 여백이 영역을 넘어 먹어도 창은 1점 이상으로 남는다
        let mut s = spec(PanelEdge::Top);
        (s.margin_left, s.margin_right) = (900, 900);
        let f = frame(&s, AREA, (0.0, 60.0));
        assert!(f.w >= 1.0 && f.x <= AREA.x + AREA.w, "{f:?}");
        let mut s = spec(PanelEdge::Center);
        (s.margin_top, s.margin_bottom) = (5000, 5000);
        let f = frame(&s, AREA, (0.0, 0.0));
        assert!(f.h >= 1.0 && f.y >= AREA.y && f.y <= AREA.y + AREA.h, "{f:?}");
    }

    #[test]
    fn frames_follow_a_second_screen_with_a_negative_origin() {
        let second = r(1000.0, -200.0, 1600.0, 900.0);
        assert_eq!(
            frame(&spec(PanelEdge::Bottom), second, (0.0, 50.0)),
            r(1000.0, 650.0, 1600.0, 50.0)
        );
        assert_eq!(
            frame(&spec(PanelEdge::Right), second, (300.0, 0.0)),
            r(2300.0, -200.0, 300.0, 900.0)
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn panels_join_all_spaces_and_skip_window_cycling() {
        use objc2_app_kit::NSWindowCollectionBehavior as B;
        assert_eq!(
            collection_behavior(),
            B::CanJoinAllSpaces | B::Stationary | B::IgnoresCycle
        );
    }

    #[test]
    fn layers_map_to_the_window_levels_winit_offers() {
        use winit::window::WindowLevel::{AlwaysOnBottom, AlwaysOnTop};
        assert_eq!(window_level(PanelLayer::Bottom), AlwaysOnBottom);
        assert_eq!(window_level(PanelLayer::Top), AlwaysOnTop);
        assert_eq!(window_level(PanelLayer::Overlay), AlwaysOnTop);
    }
}

/// 앱 연결은 창이 있어야 돌아가므로 소스를 대조해 지킨다(#970). 이 시험이 지키는 것:
/// 패널은 설정·키 묶음·세션 파일로만 열린다, 보통 창 처리에서 빠진다, 포커스를 잃어도 숨지 않는다
#[cfg(test)]
mod wiring {
    const APP: &str = include_str!("app.rs");
    const PANEL_CMD: &str = include_str!("app/panel_cmd.rs");
    const SESSION_SAVE: &str = include_str!("app/session_save.rs");
    const STARTUP_SESSION: &str = include_str!("app/startup_session.rs");
    const SCRIPT: &str = include_str!("app/script.rs");
    const CONTROL: &str = include_str!("control.rs");
    const CTL_CMD: &str = include_str!("app/ctl_cmd.rs");

    fn count(hay: &str, needle: &str) -> usize {
        hay.matches(needle).count()
    }

    /// rustfmt가 줄을 바꿔도 맞게 공백을 모두 지우고 견준다
    fn has(hay: &str, needle: &str) -> bool {
        let squash = |s: &str| s.chars().filter(|c| !c.is_whitespace()).collect::<String>();
        squash(hay).contains(&squash(needle))
    }

    #[test]
    fn panels_are_opened_only_from_user_written_paths() {
        // 열기 함수는 키 동작(toggle_panel)과 세션 계획(open_plan_panels)에서만 부른다
        assert_eq!(count(APP, "self.toggle_panel(event_loop)"), 1, "핸들러의 한 줄");
        assert!(APP.contains("Action::TogglePanel => self.toggle_panel(event_loop),"));
        assert_eq!(count(STARTUP_SESSION, "self.open_plan_panels("), 1);
        for (name, src) in [
            ("app.rs", APP),
            ("session_save.rs", SESSION_SAVE),
            ("script.rs", SCRIPT),
        ] {
            assert_eq!(count(src, "open_plan_panels"), 0, "{name}");
            assert_eq!(count(src, "open_config_panel"), 0, "{name}");
        }
        // 프로그램 출력(OSC)·제어 소켓·btctl은 패널을 모른다
        for (name, src) in [("control.rs", CONTROL), ("ctl_cmd.rs", CTL_CMD)] {
            assert!(!src.contains("panel"), "{name}에 패널 길이 생기면 ADR-108을 다시 본다");
            assert!(!src.contains("Panel"), "{name}");
        }
        // 스크립트에는 닫혀 있다
        assert!(SCRIPT.contains("Ok(crate::keymap::Action::TogglePanel) => {"));
    }

    #[test]
    fn panel_command_runs_as_an_argv_without_a_shell() {
        assert!(PANEL_CMD.contains("crate::cliact::split_command(&cmd)"));
        assert!(PANEL_CMD.contains("opts.program = Some(argv[0].clone());"));
        assert!(PANEL_CMD.contains("opts.args = argv[1..].to_vec();"));
        assert!(
            !PANEL_CMD.contains(concat!("shell", "_command")),
            "셸 문자열로 잇지 않는다"
        );
        assert!(!PANEL_CMD.contains(concat!("/bin", "/sh")));
        // `command` 설정(셸을 거침)을 이어받지 않는다
        assert!(PANEL_CMD.contains("(opts.program, opts.args) = (None, Vec::new());"));
    }

    #[test]
    fn panel_windows_are_left_out_of_normal_window_handling() {
        // 창 상태 복원·세션 저장·세션 열기·탭 떼기·창 순환·꾸밈 바꾸기는 퀵 창과 같이 패널을 건너뛴다
        assert!(has(
            APP,
            "fn is_special(&self) -> bool { self.quick || self.panel.is_some()"
        ));
        assert_eq!(
            count(APP, ".filter(|w| !w.tabs.is_empty() && !w.is_special())"),
            1,
            "window-save-state"
        );
        assert_eq!(
            count(SESSION_SAVE, ".filter(|w| !w.tabs.is_empty() && !w.is_special())"),
            1,
            "save_as_session"
        );
        assert!(SESSION_SAVE.contains("if self.w.is_special() {"), "goto_session");
        assert!(
            has(APP, ".filter(|w| w.gfx.is_some() && !w.is_special())"),
            "goto_window"
        );
        assert!(
            has(
                APP,
                "if self.w.is_special() || !crate::winact::can_detach_tab(self.w.tabs.len())"
            ),
            "탭 떼기"
        );
        assert!(has(APP, "if !w.is_special() { g.window.set_decorations(decorated);"));
        assert!(has(APP, "|| self.w.is_special() ||"), "vt 창 크기 요청");
    }

    #[test]
    fn panels_do_not_hide_when_they_lose_focus() {
        // 숨기는 길은 퀵 창의 포커스 잃음 하나뿐이고 패널 상태를 보지 않는다
        assert_eq!(count(APP, "crate::quick::on_focus_lost("), 1);
        assert!(APP.contains("if !focused && self.w.quick && !just_shown {"));
        for banned in ["on_focus_lost", "hide_quick", "autohide", "quick_anim"] {
            assert!(!PANEL_CMD.contains(banned), "{banned}");
        }
        // 숨기고 보이는 것은 사람이 누른 toggle_panel뿐
        assert_eq!(count(PANEL_CMD, "set_visible(false)"), 1);
    }

    /// 포커스를 받지 않고 열린 패널(세션 파일)에도 달리게, 자리를 잡을 때 그 창에 직접 단다(#987)
    #[test]
    fn panel_gets_all_spaces_behavior_when_placed() {
        let place = PANEL_CMD.split("fn place_panel").nth(1).expect("place_panel");
        let level = place.find("set_window_level").expect("층");
        let behavior = place
            .find("crate::panel::apply_space_behavior(&g.window)")
            .expect("자리를 잡을 때 Space 동작을 단다");
        let shown = place.find("set_visible(true)").expect("보이기");
        assert!(level < behavior && behavior < shown, "보이기 전에 단다");
        // 키 창에 기대지 않는다
        let src = include_str!("panel.rs");
        let body = src.split("pub fn apply_space_behavior").nth(1).expect("함수");
        let body = &body[..body.find("\n}\n").expect("끝")];
        assert!(!body.contains("keyWindow"), "키 창이 아니라 그 창에 단다");
    }

    #[test]
    fn panel_gets_all_spaces_behavior_when_focused() {
        assert!(has(
            APP,
            "if focused && self.w.panel.is_some() && let Some(g) = &self.w.gfx { crate::panel::apply_space_behavior(&g.window);"
        ));
    }
}
