//! macOS 메뉴 막대(#34). 항목을 누르면 키 묶음과 같은 동작을 부른다.
//! 우리 항목에는 단축키를 걸지 않는다: 메뉴가 키를 먼저 가져가면 설정의 keybind로 바꿀 수 없다

use crate::keymap::{Action, SplitTarget};
use crate::split::Direction;

/// 메뉴 항목 id → 동작. "settings"는 설정 창(없으면 파일 열기), "settings_file"은 설정 파일 열기
pub fn action_for(id: &str) -> Option<MenuCommand> {
    Some(match id {
        "settings" => MenuCommand::Action(Action::OpenConfig),
        "settings_file" => MenuCommand::OpenSettings,
        "reload_config" => MenuCommand::Action(Action::ReloadConfig),
        "new_tab" => MenuCommand::Action(Action::NewTab),
        "new_window" => MenuCommand::Action(Action::NewWindow),
        "close_surface" => MenuCommand::Action(Action::CloseSurface),
        "close_tab" => MenuCommand::Action(Action::CloseTab),
        "split_right" => MenuCommand::Action(Action::NewSplit(Some(Direction::Right))),
        "split_down" => MenuCommand::Action(Action::NewSplit(Some(Direction::Down))),
        "split_prev" => MenuCommand::Action(Action::GotoSplit(SplitTarget::Previous)),
        "split_next" => MenuCommand::Action(Action::GotoSplit(SplitTarget::Next)),
        "split_zoom" => MenuCommand::Action(Action::ToggleSplitZoom),
        "split_equalize" => MenuCommand::Action(Action::EqualizeSplits),
        "quick_terminal" => MenuCommand::Action(Action::ToggleQuickTerminal),
        "surface_title" => MenuCommand::Action(Action::PromptSurfaceTitle),
        "tab_title" => MenuCommand::Action(Action::PromptTabTitle),
        "window_title" => MenuCommand::Action(Action::PromptWindowTitle),
        "save_session" => MenuCommand::Action(Action::SaveAsSession(None)),
        "copy" => MenuCommand::Action(Action::Copy(bt_term::CopyFormat::Mixed)),
        "paste" => MenuCommand::Action(Action::Paste),
        "paste_selection" => MenuCommand::Action(Action::PasteSelection),
        "paste_history" => MenuCommand::Action(Action::PasteFromHistory),
        "unicode_input" => MenuCommand::Action(Action::UnicodeInput),
        "select_all" => MenuCommand::Action(Action::SelectAll),
        "clear_screen" => MenuCommand::Action(Action::ClearScreen),
        "bigger" => MenuCommand::Action(Action::FontBigger(1.0)),
        "smaller" => MenuCommand::Action(Action::FontSmaller(1.0)),
        "reset_font" => MenuCommand::Action(Action::FontReset),
        "prompt_up" => MenuCommand::Action(Action::JumpToPrompt(-1)),
        "prompt_down" => MenuCommand::Action(Action::JumpToPrompt(1)),
        "next_tab" => MenuCommand::Action(Action::NextTab),
        "prev_tab" => MenuCommand::Action(Action::PrevTab),
        "quit" => MenuCommand::Action(Action::Quit),
        // 앱 전체의 보안 키보드 입력(#258). 키 묶음 `toggle_secure_input`(초점 칸 하나)과 다르다
        "secure_input" => MenuCommand::ToggleSecureKeyboardEntry,
        "default_terminal" => MenuCommand::SetDefaultTerminal,
        // 오른쪽 클릭 메뉴(#278)만 쓰는 항목
        "split_left" => MenuCommand::Action(Action::NewSplit(Some(Direction::Left))),
        "split_up" => MenuCommand::Action(Action::NewSplit(Some(Direction::Up))),
        "reset_terminal" => MenuCommand::Action(Action::Reset),
        // 창 메뉴의 "항상 위에 띄우기"(#853, Ghostty `floatOnTop`). 키 묶음 `toggle_window_float_on_top`과 같은 동작이다
        "float_on_top" => MenuCommand::Action(Action::ToggleFloatOnTop),
        "toggle_readonly" => MenuCommand::Action(Action::ToggleReadonly),
        // 탭 오른쪽 단추 메뉴의 색(#852)
        other => MenuCommand::Action(match group_action(other) {
            Some(a) => a,
            None => Action::SetTabColor(crate::tabcolor::TabColor::from_menu_id(other)?),
        }),
    })
}

/// 탭 묶음 항목(#933)의 id → 동작. 탭 메뉴의 `tab_group_*`는 지금 탭의 묶음에, 머리표 메뉴의 `chip_<번호>_*`는 그 번호의 묶음에 한다
fn group_action(id: &str) -> Option<Action> {
    use crate::tabbundle::BundleOp;
    use crate::tabcolor::TabColor;
    let color = |key: &str| TabColor::from_key(key).map(BundleOp::Color);
    match id {
        "tab_group_new" => return Some(Action::NewTabGroup),
        "tab_group_leave" => return Some(Action::LeaveTabGroup),
        "tab_group_join" => return Some(Action::JoinTabGroup),
        "tab_group_rename" => return Some(Action::TabGroup(None, BundleOp::Rename)),
        "tab_group_toggle" => return Some(Action::TabGroup(None, BundleOp::Toggle)),
        _ => {}
    }
    if let Some(key) = id.strip_prefix("tab_group_color_") {
        return Some(Action::TabGroup(None, color(key)?));
    }
    let (num, op) = id.strip_prefix("chip_")?.split_once('_')?;
    let bundle: crate::tabbundle::Id = num.parse().ok()?;
    let op = match op {
        "toggle" => BundleOp::Toggle,
        "rename" => BundleOp::Rename,
        "dissolve" => BundleOp::Dissolve,
        other => color(other.strip_prefix("color_")?)?,
    };
    Some(Action::TabGroup(Some(bundle), op))
}

#[derive(Debug, Clone, PartialEq)]
pub enum MenuCommand {
    Action(Action),
    OpenSettings,
    /// 앱 메뉴의 보안 키보드 입력(앱 전체로 켜고 끈다)
    ToggleSecureKeyboardEntry,
    /// 앱 메뉴의 "기본 터미널로 지정"(#859)
    SetDefaultTerminal,
}

#[cfg(target_os = "macos")]
/// 메뉴와, 상태를 맞추려고 따로 들고 있을 보안 키보드 입력 항목·항상 위에 띄우기 항목·"기본 터미널로 지정" 항목
pub fn build(secure_on: bool) -> (muda::Menu, muda::CheckMenuItem, muda::CheckMenuItem, muda::MenuItem) {
    use muda::{AboutMetadata, CheckMenuItem, Menu, MenuItem, PredefinedMenuItem, Submenu};
    let secure = CheckMenuItem::with_id("secure_input", "보안 키보드 입력", true, secure_on, None);
    let float = CheckMenuItem::with_id("float_on_top", "항상 위에 띄우기", true, false, None);
    let default_terminal = MenuItem::with_id("default_terminal", "Kkaebi를 기본 터미널로 지정", true, None);
    let item = |id: &str, text: &str| MenuItem::with_id(id, text, true, None);
    let menu = Menu::new();
    let about = AboutMetadata {
        name: Some("Kkaebi".into()),
        version: Some(env!("CARGO_PKG_VERSION").into()),
        comments: Some("AI 에이전트 시대를 위한 나만의 Rust 터미널".into()),
        ..Default::default()
    };
    let app = Submenu::with_items(
        "Kkaebi",
        true,
        &[
            &PredefinedMenuItem::about(Some("Kkaebi에 관하여"), Some(about)),
            &PredefinedMenuItem::separator(),
            &item("settings", "설정…"),
            &item("settings_file", "설정 파일 열기…"),
            &item("reload_config", "설정 다시 읽기"),
            &secure,
            &default_terminal,
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::services(Some("서비스")),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::hide(Some("Kkaebi 가리기")),
            &PredefinedMenuItem::hide_others(Some("기타 가리기")),
            &PredefinedMenuItem::show_all(Some("모두 보기")),
            &PredefinedMenuItem::separator(),
            // 미리 정한 종료 항목은 NSApp이 바로 끝내 닫기 확인을 건너뛴다. 우리 quit 동작으로(⌘Q는 키 묶음)
            &item("quit", "Kkaebi 종료"),
        ],
    );
    let shell = Submenu::with_items(
        "셸",
        true,
        &[
            &item("new_window", "새 창"),
            &item("new_tab", "새 탭"),
            &item("split_right", "오른쪽으로 나누기"),
            &item("split_down", "아래로 나누기"),
            &PredefinedMenuItem::separator(),
            &item("close_surface", "닫기"),
            &item("close_tab", "탭 닫기"),
            &PredefinedMenuItem::separator(),
            &item("surface_title", "제목 바꾸기…"),
            &item("tab_title", "탭 제목 바꾸기…"),
            &item("window_title", "창 제목 바꾸기…"),
            &PredefinedMenuItem::separator(),
            &item("save_session", "세션 파일로 저장…"),
        ],
    );
    let edit = Submenu::with_items(
        "편집",
        true,
        &[
            &item("copy", "복사"),
            &item("paste", "붙여넣기"),
            &item("paste_selection", "선택 붙여넣기"),
            &item("paste_history", "붙여넣기 기록…"),
            &item("unicode_input", "유니코드 글자 넣기…"),
            &item("select_all", "모두 고르기"),
            &PredefinedMenuItem::separator(),
            &item("clear_screen", "화면 지우기"),
        ],
    );
    let view = Submenu::with_items(
        "보기",
        true,
        &[
            &item("bigger", "글자 크게"),
            &item("smaller", "글자 작게"),
            &item("reset_font", "글자 크기 처음대로"),
            &PredefinedMenuItem::separator(),
            &item("prompt_up", "앞 프롬프트로"),
            &item("prompt_down", "뒤 프롬프트로"),
            &PredefinedMenuItem::separator(),
            &PredefinedMenuItem::fullscreen(Some("전체 화면")),
        ],
    );
    let window = Submenu::with_items(
        "윈도우",
        true,
        &[
            &PredefinedMenuItem::minimize(Some("최소화")),
            &PredefinedMenuItem::separator(),
            &item("next_tab", "다음 탭"),
            &item("prev_tab", "앞 탭"),
            &PredefinedMenuItem::separator(),
            &item("split_next", "다음 칸"),
            &item("split_prev", "앞 칸"),
            &item("split_zoom", "칸 크게 보기"),
            &item("split_equalize", "칸 크기 고르게"),
            &PredefinedMenuItem::separator(),
            &item("quick_terminal", "퀵 터미널"),
            &PredefinedMenuItem::separator(),
            &float,
        ],
    );
    for sub in [&app, &shell, &edit, &view, &window] {
        let _ = sub.as_ref().map(|s| menu.append(s));
    }
    (menu, secure, float, default_terminal)
}

/// 설정 파일이 없으면 예시가 담긴 파일을 만들고 그 경로를 돌려준다
pub fn ensure_config_file() -> std::io::Result<std::path::PathBuf> {
    let path = bt_core::config::kkaebi_config_path();
    if !path.exists() {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(&path, TEMPLATE)?;
    }
    Ok(path)
}

const TEMPLATE: &str = "# Kkaebi 설정(Ghostty와 같은 문법). 고친 뒤 Cmd-Shift-, 로 다시 읽습니다.
# 지원하는 키: https://github.com/dj258255/kkaebi/blob/main/docs/configuration.md
# 테마 목록: kkaebi --list-themes

# theme = Catppuccin Mocha
# font-family = JetBrains Mono
# font-size = 13
# cursor-style = block
# window-padding-x = 4
# window-padding-y = 4
# macos-option-as-alt = true
# keybind = super+shift+n=new_tab
";

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_ids_map_to_actions() {
        assert_eq!(action_for("new_tab"), Some(MenuCommand::Action(Action::NewTab)));
        assert_eq!(action_for("settings"), Some(MenuCommand::Action(Action::OpenConfig)));
        assert_eq!(action_for("settings_file"), Some(MenuCommand::OpenSettings));
        assert_eq!(
            action_for("split_down"),
            Some(MenuCommand::Action(Action::NewSplit(Some(Direction::Down))))
        );
        assert_eq!(action_for("quit"), Some(MenuCommand::Action(Action::Quit)));
        assert_eq!(action_for("secure_input"), Some(MenuCommand::ToggleSecureKeyboardEntry));
        assert_eq!(action_for("default_terminal"), Some(MenuCommand::SetDefaultTerminal));
        assert_eq!(
            action_for("paste_selection"),
            Some(MenuCommand::Action(Action::PasteSelection))
        );
        assert_eq!(
            action_for("float_on_top"),
            Some(MenuCommand::Action(Action::ToggleFloatOnTop))
        );
        assert_eq!(
            action_for("paste_history"),
            Some(MenuCommand::Action(Action::PasteFromHistory))
        );
        assert_eq!(
            action_for("unicode_input"),
            Some(MenuCommand::Action(Action::UnicodeInput))
        );
        assert_eq!(action_for("nope"), None);
    }
}
