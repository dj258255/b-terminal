//! winit 창에 해당하는 `NSWindow` 찾기(macOS). winit이 `NSWindow`를 safe하게 내주지 않아, 앱의 창 목록에서
//! winit 창 id(창 객체의 주소)와 같은 창을 찾는다. 키 창이 아니어도 찾는다(#985, #987)

/// `window`의 `NSWindow`. 주 스레드가 아니거나 창 목록에 없으면 없다
pub fn find(window: &winit::window::Window) -> Option<objc2::rc::Retained<objc2_app_kit::NSWindow>> {
    let mtm = objc2::MainThreadMarker::new()?;
    let id = u64::from(window.id());
    objc2_app_kit::NSApplication::sharedApplication(mtm)
        .windows()
        .iter()
        .find(|w| objc2::rc::Retained::as_ptr(w) as usize as u64 == id)
}

/// 창에 달린 Space 동작 값(확인용 로그에 쓴다)
pub fn collection_behavior_bits(window: &winit::window::Window) -> Option<usize> {
    find(window).map(|w| w.collectionBehavior().0)
}
