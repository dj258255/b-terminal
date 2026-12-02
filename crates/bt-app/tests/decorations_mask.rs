//! 제목 막대를 껐다 켤 때 winit이 쓰는 style mask(#1031). vendor/winit은 작업 공간 밖이라 그 안의 시험이 돌지 않으므로
//! 순수 함수를 `winit::platform::macos`로 내놓고 여기서 부른다(iosurface_pool과 같은 방식)
#![cfg(target_os = "macos")]

use winit::platform::macos::{decorations_style_mask, restored_style_mask};

// AppKit `NSWindowStyleMask` 비트
const TITLED: usize = 1 << 0;
const CLOSABLE: usize = 1 << 1;
const MINIATURIZABLE: usize = 1 << 2;
const RESIZABLE: usize = 1 << 3;
const FULL_SIZE_CONTENT_VIEW: usize = 1 << 15;
const DECORATED: usize = TITLED | CLOSABLE | MINIATURIZABLE | RESIZABLE;

/// 투명 제목 막대 창(콘텐츠를 제목 막대 밑까지 늘림)은 껐다 켜도 처음과 같은 mask다.
/// 전에는 다시 켤 때 `FullSizeContentView`가 빠져 창이 32pt 커지고 빈 띠가 남았다
#[test]
fn turning_decorations_off_and_on_keeps_full_size_content() {
    let start = DECORATED | FULL_SIZE_CONTENT_VIEW;
    let off = decorations_style_mask(start, false, true);
    assert_eq!(off & TITLED, 0, "끈 창에 제목 막대가 남음: {off:#x}");
    let on = decorations_style_mask(off, true, true);
    assert_eq!(on, start, "다시 켠 mask {on:#x}, 처음 {start:#x}");
}

/// native 제목 막대 창에는 그 표시가 생기지 않는다
#[test]
fn native_titlebar_stays_native() {
    let off = decorations_style_mask(DECORATED, false, true);
    assert_eq!(decorations_style_mask(off, true, true), DECORATED);
}

/// 크기를 바꿀 수 없는 창은 켜도 `Resizable`이 생기지 않는다
#[test]
fn decorations_follow_resizable() {
    let on = decorations_style_mask(0, true, false);
    assert_eq!(on & TITLED, TITLED);
    assert_eq!(on & RESIZABLE, 0);
}

/// 전체 화면 중에 꾸밈을 끄면 나올 때 제목 막대 없는 mask가 된다(#1038). 전에는 들어가기 전 mask를 그대로 되돌려
/// 제목 막대가 남고, 앱은 꾸밈이 꺼졌다고 보아 첫 줄이 투명 제목 막대 밑에 깔렸다
#[test]
fn decorations_changed_in_full_screen_apply_when_leaving() {
    let saved = DECORATED | FULL_SIZE_CONTENT_VIEW;
    let off = restored_style_mask(saved, false, true);
    assert_eq!(off & TITLED, 0, "나온 창에 제목 막대가 남음: {off:#x}");
    // 다시 켜면 처음과 같다(콘텐츠 늘림을 지킴)
    assert_eq!(decorations_style_mask(off, true, true), saved);
    // 꺼진 채 들어가 켜고 나오면 제목 막대가 생긴다
    let on = restored_style_mask(RESIZABLE, true, true);
    assert_eq!(on & TITLED, TITLED, "{on:#x}");
}

/// 전체 화면 중에 꾸밈을 바꾸지 않았으면 저장한 mask를 그대로 되돌린다(다른 비트를 건드리지 않음)
#[test]
fn unchanged_decorations_restore_the_saved_mask() {
    let saved = DECORATED | FULL_SIZE_CONTENT_VIEW | (1 << 12);
    assert_eq!(restored_style_mask(saved, true, true), saved);
    assert_eq!(restored_style_mask(RESIZABLE, false, true), RESIZABLE);
}
