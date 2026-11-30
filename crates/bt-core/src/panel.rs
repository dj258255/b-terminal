//! kitty `panel` kitten·`launch --type=os-panel`의 옵션을 macOS에서 뜻이 있는 만큼 읽는다(#970).
//! 값은 설정(`panel-*`)과 세션 파일의 `--os-panel 옵션=값` 두 곳에서 같은 함수로 읽는다. 창을 모른다

/// 패널이 붙는 가장자리(kitty `--edge`). `background`(바탕 화면 뒤 위젯)는 받지 않는다
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelEdge {
    Top,
    Bottom,
    Left,
    Right,
    /// 보이는 영역 전체(메뉴 막대·Dock 제외). 크기 값은 쓰지 않고 여백으로만 줄인다
    Center,
    /// 보이는 영역의 왼쪽 위. 크기는 줄·칸, 자리는 여백으로 옮긴다
    Corner,
    /// 보이는 영역의 가운데. 여백은 쓰지 않는다
    CenterSized,
}

/// 창 층(kitty `--layer`). `background`는 받지 않는다
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelLayer {
    /// 보통 창들 바로 아래(winit `AlwaysOnBottom`)
    Bottom,
    /// 보통 창 위(winit `AlwaysOnTop`)
    Top,
    /// kitty는 메뉴 층 가까이까지 올리지만 winit은 `Top`과 같은 층까지만 준다
    Overlay,
}

/// 크기의 한 축: 글자 칸 수 또는 점(px). 0은 그 축을 끝까지
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanelDim {
    Cells(u32),
    Px(u32),
}

/// 패널 하나의 모양
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PanelSpec {
    pub edge: PanelEdge,
    pub layer: PanelLayer,
    pub lines: PanelDim,
    pub columns: PanelDim,
    pub margin_top: u32,
    pub margin_left: u32,
    pub margin_bottom: u32,
    pub margin_right: u32,
}

/// 칸 수 상한(실수로 화면을 넘기지 않게)
pub const MAX_CELLS: u32 = 1000;
/// 점·여백 상한
pub const MAX_PX: u32 = 20_000;

impl Default for PanelSpec {
    fn default() -> Self {
        Self {
            edge: PanelEdge::Top,
            // kitty의 기본은 `bottom`(보통 창 아래)이지만 macOS에서는 모든 앱 창에 가려 터미널 패널로는 쓸 수 없어 `top`이다
            layer: PanelLayer::Top,
            lines: PanelDim::Cells(1),
            columns: PanelDim::Cells(1),
            margin_top: 0,
            margin_left: 0,
            margin_bottom: 0,
            margin_right: 0,
        }
    }
}

/// `2`·`2c`(칸), `30px`(점) 하나. 빈 글·음수·소수·단위 오타·상한 초과는 `None`
pub fn parse_dim(s: &str) -> Option<PanelDim> {
    let s = s.trim();
    let digits = |t: &str| {
        (!t.is_empty() && t.bytes().all(|b| b.is_ascii_digit()))
            .then(|| t.parse::<u32>().ok())
            .flatten()
    };
    if let Some(n) = s.strip_suffix("px") {
        return digits(n).filter(|n| *n <= MAX_PX).map(PanelDim::Px);
    }
    let n = s.strip_suffix('c').unwrap_or(s);
    digits(n).filter(|n| *n <= MAX_CELLS).map(PanelDim::Cells)
}

fn parse_margin(v: Option<&str>) -> Result<u32, String> {
    let v = v.ok_or("값이 없습니다")?.trim();
    let n = (!v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
        .then(|| v.parse::<u32>().ok())
        .flatten()
        .filter(|n| *n <= MAX_PX);
    n.ok_or_else(|| format!("여백은 0~{MAX_PX} 사이의 정수(점)여야 합니다: {v:?}"))
}

impl PanelSpec {
    /// 옵션 하나를 적용한다. 이름은 kitty처럼 `-`(`_`도 받음)이고 앞의 `--`는 있어도 없어도 된다.
    /// 값이 틀리거나, macOS에서 뜻이 없거나 이 앱이 하지 않는 옵션이면 이유를 돌려주고 아무것도 바꾸지 않는다
    pub fn set(&mut self, name: &str, value: Option<&str>) -> Result<(), String> {
        let name = name.strip_prefix("--").unwrap_or(name).replace('_', "-");
        let need = || value.map(str::trim).ok_or_else(|| format!("{name}에 값이 없습니다"));
        match name.as_str() {
            "edge" => {
                self.edge = match need()? {
                    "top" => PanelEdge::Top,
                    "bottom" => PanelEdge::Bottom,
                    "left" => PanelEdge::Left,
                    "right" => PanelEdge::Right,
                    "center" => PanelEdge::Center,
                    "none" => PanelEdge::Corner,
                    "center-sized" => PanelEdge::CenterSized,
                    "background" => {
                        return Err("edge=background(바탕 화면 뒤 위젯)는 하지 않습니다".into());
                    }
                    other => return Err(format!("모르는 edge 값입니다: {other:?}")),
                }
            }
            "layer" => {
                self.layer = match need()? {
                    "bottom" => PanelLayer::Bottom,
                    "top" => PanelLayer::Top,
                    "overlay" => PanelLayer::Overlay,
                    "background" => {
                        return Err("layer=background(바탕 화면 뒤 위젯)는 하지 않습니다".into());
                    }
                    other => return Err(format!("모르는 layer 값입니다: {other:?}")),
                }
            }
            "lines" => {
                let v = need()?;
                self.lines = parse_dim(v).ok_or_else(|| format!("lines는 `2`·`2c`(줄)나 `30px`여야 합니다: {v:?}"))?;
            }
            "columns" => {
                let v = need()?;
                self.columns =
                    parse_dim(v).ok_or_else(|| format!("columns는 `2`·`2c`(칸)나 `30px`여야 합니다: {v:?}"))?;
            }
            "margin-top" => self.margin_top = parse_margin(value)?,
            "margin-left" => self.margin_left = parse_margin(value)?,
            "margin-bottom" => self.margin_bottom = parse_margin(value)?,
            "margin-right" => self.margin_right = parse_margin(value)?,
            // kitty 문서가 Wayland 전용이거나 macOS에서 무시한다고 적은 것, macOS에서 되지만 이 앱이 하지 않는 것, 패널 창 하나와 상관없는 kitten 옵션
            "focus-policy"
            | "hide-on-focus-loss"
            | "grab-keyboard"
            | "exclusive-zone"
            | "override-exclusive-zone"
            | "output-name"
            | "class"
            | "app-id"
            | "name"
            | "os-window-tag"
            | "override"
            | "config"
            | "single-instance"
            | "instance-group"
            | "toggle-visibility"
            | "if-running"
            | "hold"
            | "move-to-active-monitor"
            | "start-as-hidden"
            | "detach"
            | "detached-log"
            | "listen-on"
            | "wait-for-single-instance-window-close"
            | "debug-rendering"
            | "debug-input" => {
                return Err(format!(
                    "{name}은 지원하지 않습니다(Wayland 전용이거나 이 앱이 하지 않는 옵션)"
                ));
            }
            other => return Err(format!("모르는 패널 옵션입니다: {other:?}")),
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_one_cell_top_panel_above_windows() {
        let s = PanelSpec::default();
        assert_eq!(s.edge, PanelEdge::Top);
        assert_eq!(s.layer, PanelLayer::Top);
        assert_eq!((s.lines, s.columns), (PanelDim::Cells(1), PanelDim::Cells(1)));
        assert_eq!(
            (s.margin_top, s.margin_left, s.margin_bottom, s.margin_right),
            (0, 0, 0, 0)
        );
    }

    #[test]
    fn dims_follow_kitty_dual_distance_and_reject_junk() {
        assert_eq!(parse_dim("2"), Some(PanelDim::Cells(2)));
        assert_eq!(parse_dim("2c"), Some(PanelDim::Cells(2)));
        assert_eq!(parse_dim(" 30px "), Some(PanelDim::Px(30)));
        assert_eq!(parse_dim("0"), Some(PanelDim::Cells(0)), "0은 그 축을 끝까지");
        assert_eq!(parse_dim("1000"), Some(PanelDim::Cells(1000)));
        for bad in [
            "",
            "px",
            "c",
            "-1",
            "-1px",
            "1.5",
            "2x",
            "2 px",
            "1001",
            "20001px",
            "99999999999",
            "0x10",
            "+3",
        ] {
            assert_eq!(parse_dim(bad), None, "{bad:?}");
        }
        assert_eq!(parse_dim("20000px"), Some(PanelDim::Px(20_000)));
    }

    #[test]
    fn set_reads_the_supported_options_with_kitty_spelling() {
        let mut s = PanelSpec::default();
        s.set("edge", Some("bottom")).unwrap();
        s.set("--lines", Some("3")).unwrap();
        s.set("columns", Some("40px")).unwrap();
        s.set("margin-top", Some("5")).unwrap();
        s.set("margin_left", Some("6")).unwrap();
        s.set("margin-bottom", Some("7")).unwrap();
        s.set("margin-right", Some("8")).unwrap();
        s.set("layer", Some("bottom")).unwrap();
        assert_eq!(
            s,
            PanelSpec {
                edge: PanelEdge::Bottom,
                layer: PanelLayer::Bottom,
                lines: PanelDim::Cells(3),
                columns: PanelDim::Px(40),
                margin_top: 5,
                margin_left: 6,
                margin_bottom: 7,
                margin_right: 8,
            }
        );
        for (v, e) in [
            ("top", PanelEdge::Top),
            ("left", PanelEdge::Left),
            ("right", PanelEdge::Right),
            ("center", PanelEdge::Center),
            ("none", PanelEdge::Corner),
            ("center-sized", PanelEdge::CenterSized),
        ] {
            s.set("edge", Some(v)).unwrap();
            assert_eq!(s.edge, e);
        }
        s.set("layer", Some("overlay")).unwrap();
        assert_eq!(s.layer, PanelLayer::Overlay);
        s.set("layer", Some("top")).unwrap();
        assert_eq!(s.layer, PanelLayer::Top);
    }

    #[test]
    fn bad_values_and_options_without_a_macos_meaning_change_nothing() {
        let before = PanelSpec::default();
        let mut s = before;
        for (name, value) in [
            ("edge", Some("background")),
            ("edge", Some("middle")),
            ("edge", None),
            ("layer", Some("background")),
            ("layer", Some("floating")),
            ("lines", Some("-1")),
            ("lines", Some("")),
            ("columns", Some("abc")),
            ("margin-top", Some("-3")),
            ("margin-top", Some("20001")),
            ("margin-left", Some("1px")),
            // Wayland 전용이거나 macOS에서 뜻이 없다고 kitty 문서가 적은 것, 이 앱이 하지 않는 것
            ("focus-policy", Some("exclusive")),
            ("hide-on-focus-loss", None),
            ("grab-keyboard", None),
            ("exclusive-zone", Some("3")),
            ("override-exclusive-zone", None),
            ("output-name", Some("DP-1")),
            ("class", Some("x")),
            ("app-id", Some("x")),
            ("name", Some("x")),
            ("override", Some("font_size=20")),
            ("config", Some("/tmp/x.conf")),
            ("single-instance", None),
            ("toggle-visibility", None),
            ("detach", None),
            ("listen-on", Some("unix:/tmp/x")),
            ("no-such-option", Some("1")),
            ("", Some("1")),
        ] {
            let e = s.set(name, value).expect_err(name);
            assert!(!e.is_empty(), "{name}: 이유가 있어야 한다");
            assert_eq!(s, before, "{name}={value:?}는 아무것도 바꾸지 않는다");
        }
    }

    #[test]
    fn unsupported_option_messages_say_why() {
        let mut s = PanelSpec::default();
        let e = s.set("focus-policy", Some("exclusive")).unwrap_err();
        assert!(e.contains("지원하지 않"), "{e}");
        let e = s.set("edge", Some("background")).unwrap_err();
        assert!(e.contains("background"), "{e}");
    }
}
