//! macOS 26 유리 효과(`background-blur = macos-glass-regular`·`macos-glass-clear`, #985).
//! Ghostty 1.3처럼 유리 뷰를 내용 뷰 아래에 깔고, 기본 바탕은 알파 0으로 그려 유리가 바탕을 맡는다.
//! 창을 띄우지 않고 시험하려고 판단은 순수 함수로 뺐다

use bt_core::config::GlassStyle;
use bt_core::theme::Rgb;

/// 창에 달 유리의 모양. 같으면 다시 달지 않는다
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Glass {
    pub style: GlassStyle,
    /// 유리를 물들일 색(창의 기본 바탕색)과 그 알파(`background-opacity`)
    pub tint: Rgb,
    pub alpha: u8,
}

/// 이 실행에서 유리를 쓰는가: 설정이 유리이고 OS에 유리 뷰가 있을 때만.
/// Ghostty `BackgroundBlur.init(fromCValue:)`처럼 macOS 26 미만에서는 꺼짐이다
pub fn active(configured: Option<GlassStyle>, supported: bool) -> Option<GlassStyle> {
    configured.filter(|_| supported)
}

/// 창을 투명으로 만들지. Ghostty `syncAppearance`: `background-opacity`가 1보다 작거나 유리일 때
pub fn window_transparent(opacity: f32, glass: bool) -> bool {
    opacity < 1.0 || glass
}

/// 기본 바탕을 칠할 불투명도. 유리면 0이다(Ghostty `generic.zig`: 유리가 투명도를 맡으므로 `bg_color`의 알파를 0으로).
/// `solid`는 이 창이 지금 불투명하게 그려야 하는가(`toggle_background_opacity`, 네이티브 전체 화면)
pub fn default_bg_opacity(config: f32, solid: bool, glass: bool) -> f32 {
    if solid {
        1.0
    } else if glass {
        0.0
    } else {
        config
    }
}

/// 창에 달려 있어야 할 유리. 유리를 쓰지 않으면 없다
pub fn wanted(style: Option<GlassStyle>, tint: Rgb, opacity: f32) -> Option<Glass> {
    style.map(|style| Glass {
        style,
        tint,
        alpha: (opacity.clamp(0.0, 1.0) * 255.0).round() as u8,
    })
}

/// OS에 유리 뷰(`NSGlassEffectView`, macOS 26)가 있는가
#[cfg(target_os = "macos")]
pub fn supported() -> bool {
    objc2::runtime::AnyClass::get(c"NSGlassEffectView").is_some()
}

#[cfg(not(target_os = "macos"))]
pub fn supported() -> bool {
    false
}

/// 유리 뷰를 어디서 찾고 어디에 달지. 제목 막대가 있는 창은 닫기 단추로 틀 뷰를 찾고(#985),
/// 없는 창(퀵 터미널·패널·테두리 없는 창)은 들고 있던 뷰로 찾거나 새로 옮겨 넣는다(#1001)
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Route {
    /// 닫기 단추와 내용 뷰의 공통 조상에 단다
    Titled,
    /// 전에 옮겨 넣은 뷰가 살아 있다: 그 뷰를 고치거나 뗀다
    Held,
    /// 새 뷰를 내용 뷰에 넣고 내용 뷰 밑으로 옮긴다
    MoveIn,
    /// 달린 것도 달 것도 없다
    Nothing,
}

/// `titled`: 닫기 단추가 있는가, `held`: 옮겨 넣은 뷰를 들고 있고 아직 창에 달려 있는가, `want`: 유리를 달라는 요청인가
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn route(titled: bool, held: bool, want: bool) -> Route {
    match (titled, held, want) {
        (true, ..) => Route::Titled,
        (false, true, _) => Route::Held,
        (false, false, true) => Route::MoveIn,
        (false, false, false) => Route::Nothing,
    }
}

/// 유리 뷰의 모서리 반지름. `None`이면 건드리지 않는다(AppKit 기본값).
/// 제목 막대가 없는 창은 네모라, 유리의 기본 둥근 모서리를 두면 귀퉁이에 창 바탕이 드러난다(#1013).
/// Ghostty도 창의 모서리 반지름에 맞추고 없으면 0으로 둔다
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn corner_radius(route: Route) -> Option<f64> {
    match route {
        Route::Titled | Route::Nothing => None,
        Route::Held | Route::MoveIn => Some(0.0),
    }
}

/// 테두리 없는 창에 옮겨 넣은 유리 뷰. 틀 뷰에 닿을 길이 이 뷰뿐이라 창 상태가 들고 있는다
#[cfg(target_os = "macos")]
pub type Held = Option<objc2::rc::Retained<objc2_app_kit::NSGlassEffectView>>;
#[cfg(not(target_os = "macos"))]
pub type Held = Option<()>;

/// 창의 유리를 `glass`대로 맞춘다: 없으면 달고, 있으면 고치고, `None`이면 뗀다.
/// 맞췄으면 `true`. 창을 찾지 못했거나 달지 못했으면 `false`이고 아무것도 남기지 않는다
#[cfg(target_os = "macos")]
pub fn apply(window: &winit::window::Window, glass: Option<Glass>, held: &mut Held) -> bool {
    use objc2_app_kit::{
        NSAutoresizingMaskOptions, NSColor, NSGlassEffectView, NSGlassEffectViewStyle, NSWindowButton,
        NSWindowOrderingMode,
    };
    use winit::platform::macos::WindowExtMacOS;

    let Some(mtm) = objc2::MainThreadMarker::new() else {
        return false;
    };
    let Some(ns_window) = crate::nswin::find(window) else {
        return false;
    };
    let Some(content) = ns_window.contentView() else {
        return false;
    };
    let sizing = NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable;
    // 내용 뷰와 닫기 단추의 공통 조상이 창의 틀 뷰다. 유리는 제목 막대 밑까지 덮도록 그 틀에 단다
    let titled = ns_window
        .standardWindowButton(NSWindowButton::CloseButton)
        .and_then(|b| content.ancestorSharedWithView(&b));
    // 들고 있던 뷰가 다른 계층에 있으면(틀이 바뀜) 버린다
    if held
        .as_ref()
        .is_some_and(|v| content.ancestorSharedWithView(v).is_none())
    {
        *held = None;
    }
    log::debug!(
        "유리 길: 제목 막대={} 든 뷰={} 요청={}",
        titled.is_some(),
        held.is_some(),
        glass.is_some()
    );
    let route = route(titled.is_some(), held.is_some(), glass.is_some());
    let view = match route {
        Route::Nothing => return glass.is_none(),
        Route::Titled => {
            let Some(frame_view) = titled else { return false };
            let existing = frame_view
                .subviews()
                .iter()
                .find_map(|v| v.downcast::<NSGlassEffectView>().ok());
            if glass.is_none() {
                if let Some(view) = existing {
                    view.removeFromSuperview();
                }
                return true;
            }
            existing.unwrap_or_else(|| {
                let view = NSGlassEffectView::new(mtm);
                view.setFrame(frame_view.bounds());
                view.setAutoresizingMask(sizing);
                frame_view.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, Some(&content));
                view
            })
        }
        Route::Held => {
            let Some(view) = held.clone() else { return false };
            if glass.is_none() {
                view.removeFromSuperview();
                *held = None;
                return true;
            }
            view
        }
        Route::MoveIn => {
            let view = NSGlassEffectView::new(mtm);
            view.setAutoresizingMask(sizing);
            // 내용 뷰에 잠깐 넣고, 창 쪽 함수가 그것을 내용 뷰 밑(틀 뷰)으로 옮긴다
            content.addSubview(&view);
            let moved = window.move_content_subview_behind("NSGlassEffectView");
            let inside = view.isDescendantOf(&content);
            let shared = content.ancestorSharedWithView(&view);
            log::debug!(
                "유리 옮겨 넣기: 옮김={moved} 아직 안쪽={inside} 공통 조상={}",
                shared.is_some()
            );
            let Some(frame_view) = shared.filter(|_| moved && !inside) else {
                view.removeFromSuperview();
                return false;
            };
            view.setFrame(frame_view.bounds());
            *held = Some(view.clone());
            view
        }
    };
    let Some(glass) = glass else { return true };
    if let Some(radius) = corner_radius(route) {
        view.setCornerRadius(radius);
    }
    view.setStyle(match glass.style {
        GlassStyle::Regular => NSGlassEffectViewStyle::Regular,
        GlassStyle::Clear => NSGlassEffectViewStyle::Clear,
    });
    let part = |v: u8| f64::from(v) / 255.0;
    view.setTintColor(Some(&NSColor::colorWithSRGBRed_green_blue_alpha(
        part(glass.tint.r),
        part(glass.tint.g),
        part(glass.tint.b),
        part(glass.alpha),
    )));
    true
}

#[cfg(not(target_os = "macos"))]
pub fn apply(_window: &winit::window::Window, _glass: Option<Glass>, _held: &mut Held) -> bool {
    false
}

/// 창 하나의 유리 상태
#[derive(Debug, Default)]
pub struct Slot {
    /// 지금 창에 달려 있는 유리
    applied: Option<Glass>,
    /// 달지 못한 요청. 같은 요청은 프레임마다 다시 해 보지 않는다
    refused: Option<Glass>,
    /// 테두리 없는 창에 옮겨 넣은 유리 뷰(#1001)
    held: Held,
    /// 마지막으로 맞췄을 때 창이 꾸밈(제목 막대·테두리) 상태였는가. 꾸밈이 바뀌면 AppKit이 틀 뷰를 바꿔
    /// 달아 둔 유리가 사라지므로, 다르면 다시 단다(#1018)
    decorated: Option<bool>,
}

impl Slot {
    /// 유리가 달려 있는가. 달려 있을 때만 기본 바탕을 알파 0으로 그린다(달지 못한 창이 통째로 비치지 않게)
    pub fn on(&self) -> bool {
        self.applied.is_some()
    }

    /// 창의 유리를 `want`에 맞춘다. 달린 것과 같거나 이미 달지 못한 요청이면 아무것도 하지 않는다
    pub fn sync(&mut self, window: &winit::window::Window, want: Option<Glass>) {
        let mut held = self.held.take();
        self.settle(want, window.is_decorated(), |g| apply(window, g, &mut held));
        self.held = held;
    }

    fn settle(&mut self, want: Option<Glass>, decorated: bool, apply: impl FnOnce(Option<Glass>) -> bool) {
        // 꾸밈이 바뀌었으면 달린 유리와 거절을 잊는다: 틀 뷰가 바뀌어 유리가 없어졌고, 거절한 창이 이제는 달 수 있다
        if self.decorated.is_some_and(|d| d != decorated) {
            self.applied = None;
            self.refused = None;
        }
        self.decorated = Some(decorated);
        if want == self.applied || (want.is_some() && want == self.refused) {
            return;
        }
        if apply(want) {
            self.applied = want;
            self.refused = None;
        } else if want.is_some() {
            self.refused = want;
        } else {
            // 떼지 못했으면(창이 이미 닫힘 등) 달린 것이 없다고 본다
            self.applied = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const BG: Rgb = Rgb { r: 40, g: 44, b: 52 };

    #[test]
    fn glass_is_off_without_os_support() {
        assert_eq!(active(Some(GlassStyle::Regular), true), Some(GlassStyle::Regular));
        assert_eq!(active(Some(GlassStyle::Clear), true), Some(GlassStyle::Clear));
        // macOS 26 미만과 다른 OS: Ghostty처럼 꺼짐
        assert_eq!(active(Some(GlassStyle::Regular), false), None);
        assert_eq!(active(None, true), None);
    }

    #[test]
    fn glass_makes_the_window_transparent_even_at_full_opacity() {
        assert!(window_transparent(1.0, true));
        assert!(window_transparent(0.5, true));
        assert!(window_transparent(0.5, false));
        assert!(
            !window_transparent(1.0, false),
            "유리도 투명도도 없으면 지금처럼 불투명 창"
        );
    }

    #[test]
    fn glass_takes_over_the_default_background() {
        // 유리면 기본 바탕은 알파 0(유리가 바탕색과 투명도를 맡는다)
        assert_eq!(default_bg_opacity(1.0, false, true), 0.0);
        assert_eq!(default_bg_opacity(0.7, false, true), 0.0);
        // 불투명으로 바꿨거나 네이티브 전체 화면이면 유리여도 불투명하게 덮는다
        assert_eq!(default_bg_opacity(0.7, true, true), 1.0);
        assert_eq!(default_bg_opacity(1.0, true, true), 1.0);
        // 유리가 아니면 지금과 같다
        assert_eq!(default_bg_opacity(0.7, false, false), 0.7);
        assert_eq!(default_bg_opacity(0.7, true, false), 1.0);
        assert_eq!(default_bg_opacity(1.0, false, false), 1.0);
    }

    #[test]
    fn slot_reapplies_when_the_window_decorations_change() {
        // 제목 막대를 켜고 끄면 틀 뷰가 바뀌어 유리가 사라진다: 같은 요청이라도 다시 단다(#1018)
        let g = wanted(Some(GlassStyle::Regular), BG, 0.5);
        let mut calls = 0;
        let mut s = Slot::default();
        s.settle(g, true, |_| {
            calls += 1;
            true
        });
        s.settle(g, true, |_| {
            calls += 1;
            true
        });
        assert_eq!(calls, 1, "꾸밈이 그대로면 다시 달지 않는다");
        s.settle(g, false, |_| {
            calls += 1;
            true
        });
        assert_eq!((calls, s.on()), (2, true), "꾸밈을 없애면 다시 단다");
        s.settle(g, true, |_| {
            calls += 1;
            true
        });
        assert_eq!(calls, 3, "꾸밈을 되살려도 다시 단다");
        // 테두리 없는 창에서 달지 못한 요청도 꾸밈이 바뀌면 다시 해 본다
        let mut s = Slot::default();
        s.settle(g, false, |_| false);
        s.settle(g, true, |_| {
            calls += 1;
            true
        });
        assert_eq!((calls, s.on()), (4, true), "거절을 잊고 다시 해 본다");
    }

    #[test]
    fn slot_applies_once_and_remembers_a_refusal() {
        let g = wanted(Some(GlassStyle::Regular), BG, 0.5);
        let mut calls = 0;
        let mut s = Slot::default();
        assert!(!s.on());
        // 달 수 없는 창(테두리 없는 창): 한 번만 해 보고, 유리가 달린 것으로 치지 않는다
        for _ in 0..3 {
            s.settle(g, true, |_| {
                calls += 1;
                false
            });
        }
        assert_eq!((calls, s.on()), (1, false));
        // 요청이 바뀌면 다시 해 본다
        let g2 = wanted(Some(GlassStyle::Clear), BG, 0.5);
        for _ in 0..3 {
            s.settle(g2, true, |_| {
                calls += 1;
                true
            });
        }
        assert_eq!((calls, s.on()), (2, true));
        // 끄면 뗀다
        s.settle(None, true, |w| {
            calls += 1;
            w.is_none()
        });
        assert_eq!((calls, s.on()), (3, false));
        // 꺼진 채로는 부르지 않는다
        s.settle(None, true, |_| {
            calls += 1;
            true
        });
        assert_eq!(calls, 3);
    }

    #[test]
    fn glass_on_a_square_window_has_square_corners() {
        // 제목 막대가 없는 창은 네모다: 유리도 네모여야 귀퉁이에 창 바탕이 드러나지 않는다(#1013)
        assert_eq!(corner_radius(Route::MoveIn), Some(0.0));
        assert_eq!(corner_radius(Route::Held), Some(0.0));
        // 제목 막대가 있는 창은 건드리지 않는다(0.118.0에서 본 모양 그대로)
        assert_eq!(corner_radius(Route::Titled), None);
        assert_eq!(corner_radius(Route::Nothing), None);
    }

    #[test]
    fn borderless_windows_get_glass_by_moving_a_view_in() {
        // 제목 막대가 있으면 늘 닫기 단추 길(#985 그대로)
        for held in [false, true] {
            for want in [false, true] {
                assert_eq!(route(true, held, want), Route::Titled);
            }
        }
        // 퀵 터미널·패널·테두리 없는 창: 처음에는 옮겨 넣고, 그 뒤에는 든 뷰를 고치거나 뗀다
        assert_eq!(route(false, false, true), Route::MoveIn);
        assert_eq!(route(false, true, true), Route::Held);
        assert_eq!(route(false, true, false), Route::Held);
        assert_eq!(route(false, false, false), Route::Nothing);
    }

    #[test]
    fn wanted_glass_carries_tint_and_opacity() {
        assert_eq!(wanted(None, BG, 0.5), None);
        assert_eq!(
            wanted(Some(GlassStyle::Clear), BG, 0.5),
            Some(Glass {
                style: GlassStyle::Clear,
                tint: BG,
                alpha: 128
            })
        );
        assert_eq!(wanted(Some(GlassStyle::Regular), BG, 1.0).map(|g| g.alpha), Some(255));
        assert_eq!(wanted(Some(GlassStyle::Regular), BG, 0.0).map(|g| g.alpha), Some(0));
        // 색이나 투명도가 바뀌면 다른 값이라 다시 단다
        assert_ne!(
            wanted(Some(GlassStyle::Regular), BG, 0.5),
            wanted(Some(GlassStyle::Regular), BG, 0.6)
        );
    }
}
