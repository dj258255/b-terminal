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

/// 창의 유리를 `glass`대로 맞춘다: 없으면 달고, 있으면 고치고, `None`이면 뗀다.
/// 맞췄으면 `true`. 창을 찾지 못했거나 제목 막대 단추가 없는 창(테두리 없는 창)이면 `false`이고 아무것도 바꾸지 않는다
#[cfg(target_os = "macos")]
pub fn apply(window: &winit::window::Window, glass: Option<Glass>) -> bool {
    use objc2_app_kit::{
        NSApplication, NSAutoresizingMaskOptions, NSColor, NSGlassEffectView, NSGlassEffectViewStyle, NSWindowButton,
        NSWindowOrderingMode,
    };

    let Some(mtm) = objc2::MainThreadMarker::new() else {
        return false;
    };
    // winit의 창 id는 `NSWindow`의 주소다. winit이 `NSWindow`를 safe하게 내주지 않아 앱의 창 목록에서 같은 주소를 찾는다
    let id = u64::from(window.id());
    let windows = NSApplication::sharedApplication(mtm).windows();
    let Some(ns_window) = windows
        .iter()
        .find(|w| objc2::rc::Retained::as_ptr(w) as usize as u64 == id)
    else {
        return false;
    };
    let Some(content) = ns_window.contentView() else {
        return false;
    };
    // 내용 뷰와 닫기 단추의 공통 조상이 창의 틀 뷰다. 유리는 제목 막대 밑까지 덮도록 그 틀에 단다
    let Some(frame_view) = ns_window
        .standardWindowButton(NSWindowButton::CloseButton)
        .and_then(|b| content.ancestorSharedWithView(&b))
    else {
        return false;
    };
    let existing = frame_view
        .subviews()
        .iter()
        .find_map(|v| v.downcast::<NSGlassEffectView>().ok());
    let Some(glass) = glass else {
        if let Some(view) = existing {
            view.removeFromSuperview();
        }
        return true;
    };
    let view = existing.unwrap_or_else(|| {
        let view = NSGlassEffectView::new(mtm);
        view.setFrame(frame_view.bounds());
        view.setAutoresizingMask(
            NSAutoresizingMaskOptions::ViewWidthSizable | NSAutoresizingMaskOptions::ViewHeightSizable,
        );
        frame_view.addSubview_positioned_relativeTo(&view, NSWindowOrderingMode::Below, Some(&content));
        view
    });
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
pub fn apply(_window: &winit::window::Window, _glass: Option<Glass>) -> bool {
    false
}

/// 창 하나의 유리 상태
#[derive(Debug, Default)]
pub struct Slot {
    /// 지금 창에 달려 있는 유리
    applied: Option<Glass>,
    /// 달지 못한 요청. 같은 요청은 프레임마다 다시 해 보지 않는다
    refused: Option<Glass>,
}

impl Slot {
    /// 유리가 달려 있는가. 달려 있을 때만 기본 바탕을 알파 0으로 그린다(달지 못한 창이 통째로 비치지 않게)
    pub fn on(&self) -> bool {
        self.applied.is_some()
    }

    /// 창의 유리를 `want`에 맞춘다. 달린 것과 같거나 이미 달지 못한 요청이면 아무것도 하지 않는다
    pub fn sync(&mut self, window: &winit::window::Window, want: Option<Glass>) {
        self.settle(want, |g| apply(window, g));
    }

    fn settle(&mut self, want: Option<Glass>, apply: impl FnOnce(Option<Glass>) -> bool) {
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
    fn slot_applies_once_and_remembers_a_refusal() {
        let g = wanted(Some(GlassStyle::Regular), BG, 0.5);
        let mut calls = 0;
        let mut s = Slot::default();
        assert!(!s.on());
        // 달 수 없는 창(테두리 없는 창): 한 번만 해 보고, 유리가 달린 것으로 치지 않는다
        for _ in 0..3 {
            s.settle(g, |_| {
                calls += 1;
                false
            });
        }
        assert_eq!((calls, s.on()), (1, false));
        // 요청이 바뀌면 다시 해 본다
        let g2 = wanted(Some(GlassStyle::Clear), BG, 0.5);
        for _ in 0..3 {
            s.settle(g2, |_| {
                calls += 1;
                true
            });
        }
        assert_eq!((calls, s.on()), (2, true));
        // 끄면 뗀다
        s.settle(None, |w| {
            calls += 1;
            w.is_none()
        });
        assert_eq!((calls, s.on()), (3, false));
        // 꺼진 채로는 부르지 않는다
        s.settle(None, |_| {
            calls += 1;
            true
        });
        assert_eq!(calls, 3);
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
