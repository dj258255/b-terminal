//! # macOS / AppKit
//!
//! Winit has an OS requirement of macOS 10.11 or higher (same as Rust
//! itself), and is regularly tested on macOS 10.14.
//!
//! ## Window initialization
//!
//! A lot of functionality expects the application to be ready before you
//! start doing anything; this includes creating windows, fetching monitors,
//! drawing, and so on, see issues [#2238], [#2051] and [#2087].
//!
//! If you encounter problems, you should try doing your initialization inside
//! [`ApplicationHandler::resumed`].
//!
//! [#2238]: https://github.com/rust-windowing/winit/issues/2238
//! [#2051]: https://github.com/rust-windowing/winit/issues/2051
//! [#2087]: https://github.com/rust-windowing/winit/issues/2087
//! [`ApplicationHandler::resumed`]: crate::application::ApplicationHandler::resumed
//!
//! ## Custom `NSApplicationDelegate`
//!
//! Winit usually handles everything related to the lifecycle events of the application. Sometimes,
//! though, you might want to do more niche stuff, such as [handle when the user re-activates the
//! application][reopen]. Such functionality is not exposed directly in Winit, since it would
//! increase the API surface by quite a lot.
//!
//! [reopen]: https://developer.apple.com/documentation/appkit/nsapplicationdelegate/1428638-applicationshouldhandlereopen?language=objc
//!
//! Instead, Winit guarantees that it will not register an application delegate, so the solution is
//! to register your own application delegate, as outlined in the following example (see
//! `objc2-app-kit` for more detailed information).
#![cfg_attr(target_os = "macos", doc = "```")]
#![cfg_attr(not(target_os = "macos"), doc = "```ignore")]
//! use objc2::rc::Retained;
//! use objc2::runtime::ProtocolObject;
//! use objc2::{declare_class, msg_send_id, mutability, ClassType, DeclaredClass};
//! use objc2_app_kit::{NSApplication, NSApplicationDelegate};
//! use objc2_foundation::{NSArray, NSURL, MainThreadMarker, NSObject, NSObjectProtocol};
//! use winit::event_loop::EventLoop;
//!
//! declare_class!(
//!     struct AppDelegate;
//!
//!     unsafe impl ClassType for AppDelegate {
//!         type Super = NSObject;
//!         type Mutability = mutability::MainThreadOnly;
//!         const NAME: &'static str = "MyAppDelegate";
//!     }
//!
//!     impl DeclaredClass for AppDelegate {}
//!
//!     unsafe impl NSObjectProtocol for AppDelegate {}
//!
//!     unsafe impl NSApplicationDelegate for AppDelegate {
//!         #[method(application:openURLs:)]
//!         fn application_openURLs(&self, application: &NSApplication, urls: &NSArray<NSURL>) {
//!             // Note: To specifically get `application:openURLs:` to work, you _might_
//!             // have to bundle your application. This is not done in this example.
//!             println!("open urls: {application:?}, {urls:?}");
//!         }
//!     }
//! );
//!
//! impl AppDelegate {
//!     fn new(mtm: MainThreadMarker) -> Retained<Self> {
//!         unsafe { msg_send_id![super(mtm.alloc().set_ivars(())), init] }
//!     }
//! }
//!
//! fn main() -> Result<(), Box<dyn std::error::Error>> {
//!     let event_loop = EventLoop::new()?;
//!
//!     let mtm = MainThreadMarker::new().unwrap();
//!     let delegate = AppDelegate::new(mtm);
//!     // Important: Call `sharedApplication` after `EventLoop::new`,
//!     // doing it before is not yet supported.
//!     let app = NSApplication::sharedApplication(mtm);
//!     app.setDelegate(Some(ProtocolObject::from_ref(&*delegate)));
//!
//!     // event_loop.run_app(&mut my_app);
//!     Ok(())
//! }
//! ```

use std::os::raw::c_void;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::event_loop::{ActiveEventLoop, EventLoopBuilder};
use crate::monitor::MonitorHandle;
use crate::window::{Window, WindowAttributes};

/// Additional methods on [`Window`] that are specific to MacOS.
pub trait WindowExtMacOS {
    /// Returns whether or not the window is in simple fullscreen mode.
    fn simple_fullscreen(&self) -> bool;

    /// Toggles a fullscreen mode that doesn't require a new macOS space.
    /// Returns a boolean indicating whether the transition was successful (this
    /// won't work if the window was already in the native fullscreen).
    ///
    /// This is how fullscreen used to work on macOS in versions before Lion.
    /// And allows the user to have a fullscreen window without using another
    /// space or taking control over the entire monitor.
    fn set_simple_fullscreen(&self, fullscreen: bool) -> bool;

    /// Returns whether or not the window has shadow.
    fn has_shadow(&self) -> bool;

    /// Sets whether or not the window has shadow.
    fn set_has_shadow(&self, has_shadow: bool);

    /// Sets the blur radius behind a transparent window (0 turns it off). // b-terminal(#238)
    fn set_blur_radius(&self, radius: i64);

    /// Moves the content view's direct subview of the given Objective-C class (or a subclass of it) out of the content view
    /// and places it in the window's frame view, behind the content view. Returns `false` (and moves
    /// nothing) when there is no such subview or the content view has no superview. b-terminal(#1001)
    fn move_content_subview_behind(&self, class_name: &str) -> bool;

    /// Group windows together by using the same tabbing identifier.
    ///
    /// <https://developer.apple.com/documentation/appkit/nswindow/1644704-tabbingidentifier>
    fn set_tabbing_identifier(&self, identifier: &str);

    /// Returns the window's tabbing identifier.
    fn tabbing_identifier(&self) -> String;

    /// Select next tab.
    fn select_next_tab(&self);

    /// Select previous tab.
    fn select_previous_tab(&self);

    /// Select the tab with the given index.
    ///
    /// Will no-op when the index is out of bounds.
    fn select_tab_at_index(&self, index: usize);

    /// Get the number of tabs in the window tab group.
    fn num_tabs(&self) -> usize;

    /// Get the window's edit state.
    ///
    /// # Examples
    ///
    /// ```ignore
    /// WindowEvent::CloseRequested => {
    ///     if window.is_document_edited() {
    ///         // Show the user a save pop-up or similar
    ///     } else {
    ///         // Close the window
    ///         drop(window);
    ///     }
    /// }
    /// ```
    fn is_document_edited(&self) -> bool;

    /// Put the window in a state which indicates a file save is required.
    fn set_document_edited(&self, edited: bool);

    /// Set option as alt behavior as described in [`OptionAsAlt`].
    ///
    /// This will ignore diacritical marks and accent characters from
    /// being processed as received characters. Instead, the input
    /// device's raw character will be placed in event queues with the
    /// Alt modifier set.
    fn set_option_as_alt(&self, option_as_alt: OptionAsAlt);

    /// Getter for the [`WindowExtMacOS::set_option_as_alt`].
    fn option_as_alt(&self) -> OptionAsAlt;

    /// Disable the Menu Bar and Dock in Simple or Borderless Fullscreen mode. Useful for games.
    /// The effect is applied when [`WindowExtMacOS::set_simple_fullscreen`] or
    /// [`Window::set_fullscreen`] is called.
    fn set_borderless_game(&self, borderless_game: bool);

    /// Getter for the [`WindowExtMacOS::set_borderless_game`].
    fn is_borderless_game(&self) -> bool;
}

impl WindowExtMacOS for Window {
    #[inline]
    fn simple_fullscreen(&self) -> bool {
        self.window.maybe_wait_on_main(|w| w.simple_fullscreen())
    }

    #[inline]
    fn set_simple_fullscreen(&self, fullscreen: bool) -> bool {
        self.window.maybe_wait_on_main(move |w| w.set_simple_fullscreen(fullscreen))
    }

    #[inline]
    fn has_shadow(&self) -> bool {
        self.window.maybe_wait_on_main(|w| w.has_shadow())
    }

    #[inline]
    fn set_has_shadow(&self, has_shadow: bool) {
        self.window.maybe_queue_on_main(move |w| w.set_has_shadow(has_shadow))
    }

    #[inline]
    fn set_blur_radius(&self, radius: i64) {
        // b-terminal(#238)
        self.window.maybe_queue_on_main(move |w| w.set_blur_radius(radius))
    }

    #[inline]
    fn move_content_subview_behind(&self, class_name: &str) -> bool {
        // b-terminal(#1001)
        self.window.maybe_wait_on_main(|w| w.move_content_subview_behind(class_name))
    }

    #[inline]
    fn set_tabbing_identifier(&self, identifier: &str) {
        self.window.maybe_wait_on_main(|w| w.set_tabbing_identifier(identifier))
    }

    #[inline]
    fn tabbing_identifier(&self) -> String {
        self.window.maybe_wait_on_main(|w| w.tabbing_identifier())
    }

    #[inline]
    fn select_next_tab(&self) {
        self.window.maybe_queue_on_main(|w| w.select_next_tab())
    }

    #[inline]
    fn select_previous_tab(&self) {
        self.window.maybe_queue_on_main(|w| w.select_previous_tab())
    }

    #[inline]
    fn select_tab_at_index(&self, index: usize) {
        self.window.maybe_queue_on_main(move |w| w.select_tab_at_index(index))
    }

    #[inline]
    fn num_tabs(&self) -> usize {
        self.window.maybe_wait_on_main(|w| w.num_tabs())
    }

    #[inline]
    fn is_document_edited(&self) -> bool {
        self.window.maybe_wait_on_main(|w| w.is_document_edited())
    }

    #[inline]
    fn set_document_edited(&self, edited: bool) {
        self.window.maybe_queue_on_main(move |w| w.set_document_edited(edited))
    }

    #[inline]
    fn set_option_as_alt(&self, option_as_alt: OptionAsAlt) {
        self.window.maybe_queue_on_main(move |w| w.set_option_as_alt(option_as_alt))
    }

    #[inline]
    fn option_as_alt(&self) -> OptionAsAlt {
        self.window.maybe_wait_on_main(|w| w.option_as_alt())
    }

    #[inline]
    fn set_borderless_game(&self, borderless_game: bool) {
        self.window.maybe_wait_on_main(|w| w.set_borderless_game(borderless_game))
    }

    #[inline]
    fn is_borderless_game(&self) -> bool {
        self.window.maybe_wait_on_main(|w| w.is_borderless_game())
    }
}

/// Corresponds to `NSApplicationActivationPolicy`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ActivationPolicy {
    /// Corresponds to `NSApplicationActivationPolicyRegular`.
    #[default]
    Regular,

    /// Corresponds to `NSApplicationActivationPolicyAccessory`.
    Accessory,

    /// Corresponds to `NSApplicationActivationPolicyProhibited`.
    Prohibited,
}

/// Additional methods on [`WindowAttributes`] that are specific to MacOS.
///
/// **Note:** Properties dealing with the titlebar will be overwritten by the
/// [`WindowAttributes::with_decorations`] method:
/// - `with_titlebar_transparent`
/// - `with_title_hidden`
/// - `with_titlebar_hidden`
/// - `with_titlebar_buttons_hidden`
/// - `with_fullsize_content_view`
pub trait WindowAttributesExtMacOS {
    /// Enables click-and-drag behavior for the entire window, not just the titlebar.
    fn with_movable_by_window_background(self, movable_by_window_background: bool) -> Self;
    /// Makes the titlebar transparent and allows the content to appear behind it.
    fn with_titlebar_transparent(self, titlebar_transparent: bool) -> Self;
    /// Hides the window title.
    fn with_title_hidden(self, title_hidden: bool) -> Self;
    /// Hides the window titlebar.
    fn with_titlebar_hidden(self, titlebar_hidden: bool) -> Self;
    /// Hides the window titlebar buttons.
    fn with_titlebar_buttons_hidden(self, titlebar_buttons_hidden: bool) -> Self;
    /// Makes the window content appear behind the titlebar.
    fn with_fullsize_content_view(self, fullsize_content_view: bool) -> Self;
    fn with_disallow_hidpi(self, disallow_hidpi: bool) -> Self;
    fn with_has_shadow(self, has_shadow: bool) -> Self;
    /// Window accepts click-through mouse events.
    fn with_accepts_first_mouse(self, accepts_first_mouse: bool) -> Self;
    /// Defines the window tabbing identifier.
    ///
    /// <https://developer.apple.com/documentation/appkit/nswindow/1644704-tabbingidentifier>
    fn with_tabbing_identifier(self, identifier: &str) -> Self;
    /// Set how the <kbd>Option</kbd> keys are interpreted.
    ///
    /// See [`WindowExtMacOS::set_option_as_alt`] for details on what this means if set.
    fn with_option_as_alt(self, option_as_alt: OptionAsAlt) -> Self;
    /// See [`WindowExtMacOS::set_borderless_game`] for details on what this means if set.
    fn with_borderless_game(self, borderless_game: bool) -> Self;
}

impl WindowAttributesExtMacOS for WindowAttributes {
    #[inline]
    fn with_movable_by_window_background(mut self, movable_by_window_background: bool) -> Self {
        self.platform_specific.movable_by_window_background = movable_by_window_background;
        self
    }

    #[inline]
    fn with_titlebar_transparent(mut self, titlebar_transparent: bool) -> Self {
        self.platform_specific.titlebar_transparent = titlebar_transparent;
        self
    }

    #[inline]
    fn with_titlebar_hidden(mut self, titlebar_hidden: bool) -> Self {
        self.platform_specific.titlebar_hidden = titlebar_hidden;
        self
    }

    #[inline]
    fn with_titlebar_buttons_hidden(mut self, titlebar_buttons_hidden: bool) -> Self {
        self.platform_specific.titlebar_buttons_hidden = titlebar_buttons_hidden;
        self
    }

    #[inline]
    fn with_title_hidden(mut self, title_hidden: bool) -> Self {
        self.platform_specific.title_hidden = title_hidden;
        self
    }

    #[inline]
    fn with_fullsize_content_view(mut self, fullsize_content_view: bool) -> Self {
        self.platform_specific.fullsize_content_view = fullsize_content_view;
        self
    }

    #[inline]
    fn with_disallow_hidpi(mut self, disallow_hidpi: bool) -> Self {
        self.platform_specific.disallow_hidpi = disallow_hidpi;
        self
    }

    #[inline]
    fn with_has_shadow(mut self, has_shadow: bool) -> Self {
        self.platform_specific.has_shadow = has_shadow;
        self
    }

    #[inline]
    fn with_accepts_first_mouse(mut self, accepts_first_mouse: bool) -> Self {
        self.platform_specific.accepts_first_mouse = accepts_first_mouse;
        self
    }

    #[inline]
    fn with_tabbing_identifier(mut self, tabbing_identifier: &str) -> Self {
        self.platform_specific.tabbing_identifier.replace(tabbing_identifier.to_string());
        self
    }

    #[inline]
    fn with_option_as_alt(mut self, option_as_alt: OptionAsAlt) -> Self {
        self.platform_specific.option_as_alt = option_as_alt;
        self
    }

    #[inline]
    fn with_borderless_game(mut self, borderless_game: bool) -> Self {
        self.platform_specific.borderless_game = borderless_game;
        self
    }
}

pub trait EventLoopBuilderExtMacOS {
    /// Sets the activation policy for the application. If used, this will override
    /// any relevant settings provided in the package manifest.
    /// For instance, `with_activation_policy(ActivationPolicy::Regular)` will prevent
    /// the application from running as an "agent", even if LSUIElement is set to true.
    ///
    /// If unused, the Winit will honor the package manifest.
    ///
    /// # Example
    ///
    /// Set the activation policy to "accessory".
    ///
    /// ```
    /// use winit::event_loop::EventLoopBuilder;
    /// #[cfg(target_os = "macos")]
    /// use winit::platform::macos::{ActivationPolicy, EventLoopBuilderExtMacOS};
    ///
    /// let mut builder = EventLoopBuilder::new();
    /// #[cfg(target_os = "macos")]
    /// builder.with_activation_policy(ActivationPolicy::Accessory);
    /// # if false { // We can't test this part
    /// let event_loop = builder.build();
    /// # }
    /// ```
    fn with_activation_policy(&mut self, activation_policy: ActivationPolicy) -> &mut Self;

    /// Used to control whether a default menubar menu is created.
    ///
    /// Menu creation is enabled by default.
    ///
    /// # Example
    ///
    /// Disable creating a default menubar.
    ///
    /// ```
    /// use winit::event_loop::EventLoopBuilder;
    /// #[cfg(target_os = "macos")]
    /// use winit::platform::macos::EventLoopBuilderExtMacOS;
    ///
    /// let mut builder = EventLoopBuilder::new();
    /// #[cfg(target_os = "macos")]
    /// builder.with_default_menu(false);
    /// # if false { // We can't test this part
    /// let event_loop = builder.build();
    /// # }
    /// ```
    fn with_default_menu(&mut self, enable: bool) -> &mut Self;

    /// Used to prevent the application from automatically activating when launched if
    /// another application is already active.
    ///
    /// The default behavior is to ignore other applications and activate when launched.
    fn with_activate_ignoring_other_apps(&mut self, ignore: bool) -> &mut Self;
}

impl<T> EventLoopBuilderExtMacOS for EventLoopBuilder<T> {
    #[inline]
    fn with_activation_policy(&mut self, activation_policy: ActivationPolicy) -> &mut Self {
        self.platform_specific.activation_policy = Some(activation_policy);
        self
    }

    #[inline]
    fn with_default_menu(&mut self, enable: bool) -> &mut Self {
        self.platform_specific.default_menu = enable;
        self
    }

    #[inline]
    fn with_activate_ignoring_other_apps(&mut self, ignore: bool) -> &mut Self {
        self.platform_specific.activate_ignoring_other_apps = ignore;
        self
    }
}

/// Additional methods on [`MonitorHandle`] that are specific to MacOS.
pub trait MonitorHandleExtMacOS {
    /// Returns the identifier of the monitor for Cocoa.
    fn native_id(&self) -> u32;
    /// Returns a pointer to the NSScreen representing this monitor.
    fn ns_screen(&self) -> Option<*mut c_void>;
}

impl MonitorHandleExtMacOS for MonitorHandle {
    #[inline]
    fn native_id(&self) -> u32 {
        self.inner.native_identifier()
    }

    fn ns_screen(&self) -> Option<*mut c_void> {
        // SAFETY: We only use the marker to get a pointer
        let mtm = unsafe { objc2_foundation::MainThreadMarker::new_unchecked() };
        self.inner.ns_screen(mtm).map(|s| objc2::rc::Retained::as_ptr(&s) as _)
    }
}

/// Additional methods on [`ActiveEventLoop`] that are specific to macOS.
pub trait ActiveEventLoopExtMacOS {
    /// Hide the entire application. In most applications this is typically triggered with
    /// Command-H.
    fn hide_application(&self);
    /// Hide the other applications. In most applications this is typically triggered with
    /// Command+Option-H.
    fn hide_other_applications(&self);
    /// Set whether the system can automatically organize windows into tabs.
    ///
    /// <https://developer.apple.com/documentation/appkit/nswindow/1646657-allowsautomaticwindowtabbing>
    fn set_allows_automatic_window_tabbing(&self, enabled: bool);
    /// Returns whether the system can automatically organize windows into tabs.
    fn allows_automatic_window_tabbing(&self) -> bool;
}

impl ActiveEventLoopExtMacOS for ActiveEventLoop {
    fn hide_application(&self) {
        self.p.hide_application()
    }

    fn hide_other_applications(&self) {
        self.p.hide_other_applications()
    }

    fn set_allows_automatic_window_tabbing(&self, enabled: bool) {
        self.p.set_allows_automatic_window_tabbing(enabled);
    }

    fn allows_automatic_window_tabbing(&self) -> bool {
        self.p.allows_automatic_window_tabbing()
    }
}

/// Option as alt behavior.
///
/// The default is `None`.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub enum OptionAsAlt {
    /// The left `Option` key is treated as `Alt`.
    OnlyLeft,

    /// The right `Option` key is treated as `Alt`.
    OnlyRight,

    /// Both `Option` keys are treated as `Alt`.
    Both,

    /// No special handling is applied for `Option` key.
    #[default]
    None,
}

/// The character the current keyboard layout gives `key` with only Command held: the character macOS matches menu key
/// equivalents with. On layouts whose letter keys are not Latin (2-Set Korean, Russian) this is the Latin letter, while
/// `KeyEventExtKeyboard::key_without_modifiers` gives the layout's own letter (`ㅅ` for T on 2-Set Korean). `None` when
/// the key has no scancode, the layout cannot be read, or the key gives nothing. Call it on the main thread.
/// b-terminal(#709)
pub fn command_layer_char(key: crate::keyboard::PhysicalKey) -> Option<String> {
    crate::platform_impl::command_layer_char(key)
}

/// Turns Secure Event Input (Carbon `EnableSecureEventInput` / `DisableSecureEventInput`) on or off for the whole
/// process. The calls are global and counted, so the caller keeps them balanced. Returns whether the call succeeded
/// (`noErr`). b-terminal(#258)
pub fn set_secure_event_input(enable: bool) -> bool {
    crate::platform_impl::set_secure_event_input(enable)
}

/// The style mask bits `Window::set_decorations` applies, given the window's current mask bits. Exposed so the rule
/// can be tested without a window. A window made with `with_fullsize_content_view(true)` keeps
/// `NSWindowStyleMask::FullSizeContentView` when decorations are turned off and on again. b-terminal(#1031)
pub fn decorations_style_mask(current: usize, decorations: bool, resizable: bool) -> usize {
    crate::platform_impl::decorations_style_mask_bits(current, decorations, resizable)
}

/// The style mask bits a window gets back when it leaves full screen, given the bits saved when it went in. A
/// `set_decorations` call made while in full screen is applied here. Exposed so the rule can be tested without a
/// window. b-terminal(#1038)
pub fn restored_style_mask(saved: usize, decorations: bool, resizable: bool) -> usize {
    crate::platform_impl::restored_style_mask_bits(saved, decorations, resizable)
}

/// Returns the id of the active Space (private `CGSGetActiveSpace` on the main connection), or `None` when it reads 0.
/// Ghostty's quick terminal compares it to tell a Space switch from losing focus to another app. b-terminal(#727)
pub fn active_space() -> Option<u64> {
    crate::platform_impl::active_space()
}

/// Shows an `NSMenu` (for example `muda::ContextMenu::ns_menu()`) at the mouse pointer. The call blocks until the menu is
/// dismissed. `ns_menu` must point to a live `NSMenu` that outlives the call. Call it on the main thread (otherwise it
/// returns `false`). b-terminal(#278)
pub fn popup_context_menu(ns_menu: *mut c_void) -> bool {
    crate::platform_impl::popup_context_menu(ns_menu)
}

/// Sets the title bar proxy icon (the folder icon) of `window` to `path`, or removes it with `None`.
/// b-terminal(#279)
pub fn set_represented_path(window: &Window, path: Option<&std::path::Path>) {
    let path = path.map(|p| p.to_path_buf());
    window.window.maybe_queue_on_main(move |w| w.set_represented_path(path.as_deref()))
}

/// Returns the identifier of the keyboard input source the window's input context has selected (for example
/// `com.apple.inputmethod.Korean.2SetKorean`), or `None` when there is none. b-terminal(#502)
pub fn selected_keyboard_input_source(window: &Window) -> Option<String> {
    window.window.maybe_wait_on_main(|w| w.selected_keyboard_input_source())
}

/// Drops the window's marked (preedit) text without committing it and tells the input method to forget it
/// (`NSTextInputContext.discardMarkedText`). No event is sent: the caller is expected to have taken the preedit text
/// already. If the IME was in the preedit state it goes back to the ground state. b-terminal(#502)
pub fn discard_marked_text(window: &Window) {
    window.window.maybe_wait_on_main(|w| w.discard_marked_text())
}

/// Whether the window is at least partly visible on screen now (`NSWindow.occlusionState` contains `.visible`).
/// winit sends `WindowEvent::Occluded` only when this changes, so a window that starts covered by other windows never
/// gets an event. Read it once when the window is made. b-terminal(#723)
pub fn occlusion_visible(window: &Window) -> bool {
    window.window.maybe_wait_on_main(|w| w.occlusion_visible())
}

/// Height of the window's title bar in points (`NSWindow.frame.height - contentLayoutRect.height`), or `None` when the
/// window has no title bar now (decorations off, full screen) or the value is not finite. For a window made with
/// `with_fullsize_content_view(true)` this is how far the content has to stay clear of the title bar. It is 32 on
/// macOS 26.3.1, not the 28 older systems have. Reads on the main thread; call it when the window is made and after
/// decorations change, not every frame. b-terminal(#1037)
pub fn titlebar_height(window: &Window) -> Option<f64> {
    window.window.maybe_wait_on_main(|w| w.titlebar_height())
}

/// Registers the function that receives the paths macOS asks the app to open (Dock drops, Finder "Open With",
/// `open -a`). Paths that arrived before the call (a drop that launched the app) are passed first. The function runs
/// on the main thread. b-terminal(#279)
pub fn set_open_file_handler(handler: Box<dyn Fn(std::path::PathBuf) + Send + Sync>) {
    crate::platform_impl::set_open_file_handler(handler)
}

/// What the user did with a notification posted by [`post_user_notification`]. b-terminal(#625)
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UserNotificationResponse {
    /// The identifier the notification was posted with.
    pub id: String,
    /// `true` when the notification itself was clicked (the default action).
    pub clicked: bool,
}

/// Whether notifications can go through `UNUserNotificationCenter`: the process must run from an app bundle (have a
/// bundle identifier). When this is `false` the other notification functions do nothing. b-terminal(#625)
pub fn user_notifications_supported() -> bool {
    crate::platform_impl::user_notify::supported()
}

/// Posts a notification with `id` (asks the user for permission the first time). Returns `false` when
/// [`user_notifications_supported`] is `false`. Delivery is asynchronous. b-terminal(#625)
pub fn post_user_notification(id: &str, title: &str, body: &str) -> bool {
    crate::platform_impl::user_notify::post(id, title, body)
}

/// Removes delivered notifications by identifier. b-terminal(#625)
pub fn remove_user_notifications(ids: &[String]) {
    crate::platform_impl::user_notify::remove(ids)
}

/// Removes every delivered notification of the app. b-terminal(#625)
pub fn remove_all_user_notifications() {
    crate::platform_impl::user_notify::remove_all()
}

/// Registers the function that receives clicks on notifications, installs the notification delegate and removes the
/// notifications a previous run left behind. Call it once before the event loop runs. The function may run on any
/// thread. b-terminal(#625)
pub fn set_user_notification_handler(handler: Box<dyn Fn(UserNotificationResponse) + Send + Sync>) {
    crate::platform_impl::user_notify::set_handler(handler)
}

/// Which Finder Service the user picked: "New ... Tab Here" or "New ... Window Here". b-terminal(#631)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceTarget {
    Tab,
    Window,
}

/// Registers the function that receives the paths a Finder Service hands over (the paths are as the sender gave them:
/// absolute, not checked for existence). Requests that arrived earlier are passed first. The function runs on the main
/// thread. Does nothing without a bundle identifier (the system cannot offer the services then). b-terminal(#631)
pub fn set_services_handler(handler: Box<dyn Fn(ServiceTarget, Vec<std::path::PathBuf>) + Send + Sync>) {
    crate::platform_impl::services::set_handler(handler)
}

/// Writes `text` to the pasteboard called `name` (an app-private pasteboard, never a system one: names starting with
/// `Apple ` are refused) and returns its change count afterwards, `None` if refused or the write failed. b-terminal(#629)
pub fn set_named_pasteboard_string(name: &str, text: &str) -> Option<isize> {
    crate::platform_impl::system_prefs::set_named_pasteboard_string(name, text)
}

/// The text on the pasteboard called `name`, `None` if it holds none, holds more than `max_len` UTF-16 units (checked
/// before copying), or `name` is a system pasteboard. b-terminal(#629)
pub fn named_pasteboard_string(name: &str, max_len: usize) -> Option<String> {
    crate::platform_impl::system_prefs::named_pasteboard_string(name, max_len)
}

/// The change count of the pasteboard called `name` (any process writing to it raises it), `None` for a system name.
/// b-terminal(#629)
pub fn named_pasteboard_change_count(name: &str) -> Option<isize> {
    crate::platform_impl::system_prefs::named_pasteboard_change_count(name)
}

/// Frees the named pasteboard and what it holds for every process (`releaseGlobally`). b-terminal(#629)
pub fn release_named_pasteboard(name: &str) {
    crate::platform_impl::system_prefs::release_named_pasteboard(name)
}

/// The system scroll bar settings as `(always_visible, jump_to_click)`: "Show scroll bars" is "Always" (the preferred
/// scroller style is legacy), and "Click in the scroll bar to" is "Jump to the spot that's clicked"
/// (`AppleScrollerPagingBehavior`). Reads only. `None` when not called on the main thread. b-terminal(#630)
pub fn scroller_preferences() -> Option<(bool, bool)> {
    crate::platform_impl::system_prefs::scroller_preferences()
}

/// Sets the color space of the window's `CAMetalLayer` (created by wgpu or raw-window-metal under the window's view,
/// possibly as a sublayer of the root layer) to sRGB, so a renderer that draws sRGB values can leave its surface color
/// space alone and let the compositor convert to the display. `Surface::configure` in wgpu resets the layer color space,
/// so call this after every configure. Returns `false` (and changes nothing) when there is no metal layer yet, off the
/// main thread, or for a non-AppKit handle. b-terminal(#632)
#[cfg(feature = "rwh_06")]
pub fn set_metal_layer_srgb(window: &crate::window::Window) -> bool {
    use rwh_06::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = window.window_handle() else {
        return false;
    };
    let RawWindowHandle::AppKit(handle) = handle.as_raw() else {
        return false;
    };
    crate::platform_impl::layer_colorspace::set_metal_layer_srgb(handle.ns_view.as_ptr().cast())
}

pub use crate::platform_impl::scripting::{
    input_action_is_release as script_input_action_is_release, ScriptCommand, ScriptConfig, ScriptMomentum, ScriptMouseButton,
    ScriptRefresh, ScriptReply, ScriptSnapshot, ScriptSplit, ScriptTab, ScriptTarget, ScriptTerminal, ScriptTicket, ScriptWindow,
};

/// The size limits of a `surface configuration` record the scripting layer checks before copying a value (#666): the most
/// bytes of a text value (`command`, folder, one environment variable), of `initial input`, and the most environment variables.
pub const SCRIPT_CONFIG_LIMITS: (usize, usize, usize) = (
    crate::platform_impl::scripting::MAX_CONFIG_TEXT_BYTES,
    crate::platform_impl::scripting::MAX_CONFIG_INPUT_BYTES,
    crate::platform_impl::scripting::MAX_CONFIG_ENV_COUNT,
);

/// The most UTF-8 bytes of a `name override` the scripting layer copies (#672); a longer text is refused.
pub const SCRIPT_TITLE_MAX_BYTES: usize = crate::platform_impl::scripting::MAX_TITLE_BYTES;

/// The selectors of the scripting object classes (window, tab, terminal) that `NSObject` already implements. Empty when
/// the names are chosen well (a name `NSObject` has would be overridden for every object). b-terminal(#650)
pub fn scripting_object_key_conflicts() -> Vec<&'static str> {
    crate::platform_impl::scripting::object_key_conflicts()
}

/// The selectors the scripting object classes answer for the sdef's commands (see [`scripting_object_key_conflicts`]).
pub fn scripting_object_keys() -> &'static [&'static str] {
    &crate::platform_impl::scripting::OBJECT_KEYS
}

/// The selectors scripting adds to `NSApplication` for the application-level keys and commands of the sdef.
/// b-terminal(#645)
pub fn scripting_app_keys() -> &'static [&'static str] {
    &crate::platform_impl::scripting::APP_KEYS
}

/// The selectors of [`scripting_app_keys`] that `NSApplication` already implements (such a key would run AppKit's
/// method, not the scripting one). Empty when the keys are chosen well. b-terminal(#645)
pub fn scripting_app_key_conflicts() -> Vec<&'static str> {
    crate::platform_impl::scripting::app_key_conflicts()
}

/// Whether AppleScript can be served: the process must run from an app bundle (have a bundle identifier), because
/// the scripting dictionary is read from the bundle. b-terminal(#634)
pub fn scripting_supported() -> bool {
    crate::platform_impl::scripting::supported()
}

/// Turns AppleScript on or off (the `macos-applescript` setting). While off, every scripting command and object lookup
/// fails with a script error. May be called from any thread at any time. b-terminal(#634)
pub fn set_scripting_enabled(enabled: bool) {
    crate::platform_impl::scripting::set_enabled(enabled)
}

/// Replaces the state AppleScript reads (windows, tabs, terminals). The app calls it when it answers a
/// [`ScriptCommand::Snapshot`] and after every command that changes the state. b-terminal(#634)
pub fn set_scripting_snapshot(snapshot: ScriptSnapshot) {
    crate::platform_impl::scripting::set_snapshot(snapshot)
}

/// Registers the function that receives scripting commands (`new window`, `input text`, ...) and installs the scripting
/// classes. The function runs on the main thread, so it must not block: it queues the request for the app's event loop
/// and later sends the answer through the channel; the caller spins the run loop until the answer arrives (5 seconds at
/// most). The [`ScriptTicket`] says whether the caller already gave up: the app must call `take()` on it right before
/// running the command and drop the command when that returns `false`. Does nothing but store the function when [`scripting_supported`] is `false`. b-terminal(#634)
pub fn set_scripting_handler(
    handler: Box<dyn Fn(ScriptCommand, ScriptTicket, std::sync::mpsc::Sender<ScriptReply>) + Send + Sync>,
) {
    crate::platform_impl::scripting::set_handler(handler)
}
