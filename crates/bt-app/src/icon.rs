//! 앱 아이콘(Ghostty `macos-icon = custom`·`macos-custom-icon`, #196. 내장 이름의 색 변형, #1002).
//!
//! `NSApplication.setApplicationIconImage`는 objc2에서 `unsafe fn`이라(작업 공간은 unsafe 금지) 쓰지 않는다.
//! 대신 Dock 아이콘(`NSDockTile`)에 그림 뷰를 올린다. 그래서 바뀌는 곳은 Dock 아이콘뿐이고
//! Cmd-Tab 전환기·Finder의 아이콘은 앱 꾸러미의 것 그대로다

use std::path::Path;

use bt_core::config::{BuiltinIcon, MacosIcon};

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
/// 그림을 바꿔야 하는 파일. `custom`이고 경로가 있을 때만 있다(Ghostty처럼 `custom`이 아니면 `macos-custom-icon`은 쓰지 않는다)
pub fn custom_icon_file(icon: MacosIcon, path: Option<&Path>) -> Option<&Path> {
    if icon == MacosIcon::Custom { path } else { None }
}

/// 내장 이름의 그림(256px PNG). `scripts/make-icon.swift`가 우리 아이콘을 이름마다 다른 색 조합으로 그린 것이다(#1002)
#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn builtin_png(icon: BuiltinIcon) -> &'static [u8] {
    macro_rules! png {
        ($name:literal) => {
            include_bytes!(concat!("../../../assets/icon/variants/", $name, ".png"))
        };
    }
    match icon {
        BuiltinIcon::Blueprint => png!("blueprint"),
        BuiltinIcon::Chalkboard => png!("chalkboard"),
        BuiltinIcon::Microchip => png!("microchip"),
        BuiltinIcon::Glass => png!("glass"),
        BuiltinIcon::Holographic => png!("holographic"),
        BuiltinIcon::Paper => png!("paper"),
        BuiltinIcon::Retro => png!("retro"),
        BuiltinIcon::Xray => png!("xray"),
    }
}

#[cfg(target_os = "macos")]
thread_local! {
    /// 지금 Dock에 올린 사용자 그림(없으면 앱 꾸러미의 아이콘). 진행 막대(`dock`)가 같은 그림 위에 막대를 얹는다
    static CUSTOM: std::cell::RefCell<Option<objc2::rc::Retained<objc2_app_kit::NSImage>>> =
        const { std::cell::RefCell::new(None) };
}

/// 지금 Dock에 올린 그림(사용자 파일이나 내장 변형). 앱 꾸러미의 아이콘 그대로면 없다
#[cfg(target_os = "macos")]
pub fn custom_image() -> Option<objc2::rc::Retained<objc2_app_kit::NSImage>> {
    CUSTOM.with(|c| c.borrow().clone())
}

/// 설정대로 Dock 아이콘을 정한다. 바꿨던 것을 되돌릴 때는 앱 꾸러미의 아이콘으로 돌아간다. macOS 밖에서는 하는 일이 없다
#[cfg(target_os = "macos")]
pub fn apply(icon: MacosIcon, path: Option<&Path>) {
    use objc2::AnyThread;
    use objc2_app_kit::{NSApplication, NSImage, NSImageScaling, NSImageView};
    use std::sync::atomic::{AtomicBool, Ordering};
    // 우리가 올린 그림이 있는가(없는데 비우기를 되풀이하지 않는다)
    static SET: AtomicBool = AtomicBool::new(false);
    let Some(mtm) = objc2::MainThreadMarker::new() else {
        return;
    };
    let tile = NSApplication::sharedApplication(mtm).dockTile();
    // Dock에 올릴 그림: 내장 이름이면 앱에 든 변형, `custom`이면 파일. 둘 다 아니면 앱 꾸러미의 아이콘
    let image = match icon {
        MacosIcon::Builtin(b) => {
            let image = NSImage::initWithData(NSImage::alloc(), &objc2_foundation::NSData::with_bytes(builtin_png(b)));
            if image.is_none() {
                log::warn!("내장 아이콘 그림을 읽지 못했습니다: {}", b.name());
            }
            image
        }
        _ => match custom_icon_file(icon, path) {
            Some(file) => {
                let Some(name) = file.to_str().map(objc2_foundation::NSString::from_str) else {
                    log::warn!("macos-custom-icon 경로를 읽을 수 없습니다: {}", file.display());
                    return;
                };
                let Some(image) = NSImage::initWithContentsOfFile(NSImage::alloc(), &name) else {
                    log::warn!(
                        "macos-custom-icon을 읽지 못했습니다(그림 파일이 아니거나 없습니다): {}",
                        file.display()
                    );
                    return;
                };
                Some(image)
            }
            None => None,
        },
    };
    match image {
        Some(image) => {
            let view = NSImageView::imageViewWithImage(&image, mtm);
            view.setImageScaling(NSImageScaling::ScaleProportionallyUpOrDown);
            tile.setContentView(Some(&view));
            tile.display();
            CUSTOM.with(|c| *c.borrow_mut() = Some(image));
            SET.store(true, Ordering::Relaxed);
        }
        None => {
            CUSTOM.with(|c| *c.borrow_mut() = None);
            if SET.swap(false, Ordering::Relaxed) {
                tile.setContentView(None);
                tile.display();
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
pub fn apply(_icon: MacosIcon, _path: Option<&Path>) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_custom_icon_with_a_path_changes_the_image() {
        let p = Path::new("/tmp/i.icns");
        assert_eq!(custom_icon_file(MacosIcon::Custom, Some(p)), Some(p));
        assert_eq!(custom_icon_file(MacosIcon::Custom, None), None);
        for icon in [
            MacosIcon::Official,
            MacosIcon::Builtin(BuiltinIcon::Paper),
            MacosIcon::CustomStyle,
        ] {
            assert_eq!(custom_icon_file(icon, Some(p)), None, "{icon:?}");
        }
    }

    #[test]
    fn every_builtin_name_has_its_own_picture() {
        let mut seen = std::collections::HashSet::new();
        for b in BuiltinIcon::ALL {
            let png = builtin_png(b);
            assert!(png.starts_with(b"\x89PNG\r\n\x1a\n"), "{b:?}: PNG가 아니다");
            // IHDR의 폭·높이(빅 엔디언 4바이트씩): 256x256
            assert_eq!(&png[16..24], &[0, 0, 1, 0, 0, 0, 1, 0], "{b:?}");
            assert!(seen.insert(png), "{b:?}: 다른 이름과 같은 그림이다");
        }
        assert_eq!(seen.len(), 8);
    }
}
