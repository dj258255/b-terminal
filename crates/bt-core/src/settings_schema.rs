//! 설정 창이 그리는 항목 목록(#1080). `kkaebi +settings-schema`가 JSON으로 내보낸다.
//! 어떤 키를 어떤 모양으로 보일지는 여기에만 있고, 값을 받을지는 설정 해석기(`config_edit::check_value`)가 정한다

use std::path::Path;

use serde_json::{Value, json};

/// 항목의 입력 모양
pub enum Kind {
    Bool,
    Number {
        min: f64,
        max: f64,
        step: f64,
    },
    /// `(값, 한국어 이름)`
    Enum(&'static [(&'static str, &'static str)]),
    Color,
    /// 설치된 고정폭 글꼴(밖에서 채운다)
    Font,
    /// 테마 이름(밖에서 채운다)
    Theme,
}

pub struct Item {
    pub key: &'static str,
    pub title: &'static str,
    pub help: &'static str,
    pub kind: Kind,
    pub default: &'static str,
}

pub struct Group {
    pub id: &'static str,
    pub title: &'static str,
    /// SF Symbols 이름
    pub symbol: &'static str,
    pub items: &'static [Item],
}

const fn num(min: f64, max: f64, step: f64) -> Kind {
    Kind::Number { min, max, step }
}

/// 설정 창의 탭과 항목. 깨비가 실제로 아는 키만 둔다(시험이 지킨다)
pub const GROUPS: &[Group] = &[
    Group {
        id: "font",
        title: "글꼴",
        symbol: "textformat",
        items: &[
            Item {
                key: "font-family",
                title: "글꼴",
                help: "터미널 글자에 쓸 고정폭 글꼴입니다. 비우면 넣어 둔 JetBrains Mono를 씁니다",
                kind: Kind::Font,
                default: "",
            },
            Item {
                key: "font-size",
                title: "글꼴 크기",
                help: "새 창의 처음 글자 크기(포인트)입니다",
                kind: num(6.0, 72.0, 0.5),
                default: "13",
            },
            Item {
                key: "font-thicken",
                title: "글자 두껍게",
                help: "글자의 윤곽을 부풀려 조금 더 굵게 그립니다",
                kind: Kind::Bool,
                default: "false",
            },
        ],
    },
    Group {
        id: "appearance",
        title: "모양",
        symbol: "paintpalette",
        items: &[
            Item {
                key: "theme",
                title: "테마",
                help: "색 구성입니다. 비우면 기본 색을 씁니다",
                kind: Kind::Theme,
                default: "",
            },
            Item {
                key: "background-opacity",
                title: "배경 불투명도",
                help: "1이면 불투명, 낮추면 창 뒤가 비칩니다. 새 창부터 따릅니다",
                kind: num(0.0, 1.0, 0.05),
                default: "1",
            },
            Item {
                key: "background-blur",
                title: "배경 흐림",
                help: "배경이 투명할 때 창 뒤를 흐립니다(macOS). 유리 값은 macOS 26부터입니다",
                kind: Kind::Enum(&[
                    ("false", "끔"),
                    ("true", "켬"),
                    ("macos-glass-regular", "보통 유리"),
                    ("macos-glass-clear", "맑은 유리"),
                ]),
                default: "false",
            },
            Item {
                key: "window-padding-x",
                title: "가로 여백",
                help: "창 안쪽 왼쪽·오른쪽 여백(포인트)입니다",
                kind: num(0.0, 100.0, 1.0),
                default: "10",
            },
            Item {
                key: "window-padding-y",
                title: "세로 여백",
                help: "창 안쪽 위·아래 여백(포인트)입니다",
                kind: num(0.0, 100.0, 1.0),
                default: "8",
            },
            Item {
                key: "unfocused-split-opacity",
                title: "고르지 않은 칸 불투명도",
                help: "화면을 나눴을 때 고르지 않은 칸의 불투명도입니다. 낮을수록 흐립니다",
                kind: num(0.15, 1.0, 0.05),
                default: "0.7",
            },
        ],
    },
    Group {
        id: "cursor",
        title: "커서",
        symbol: "cursorarrow.rays",
        items: &[
            Item {
                key: "cursor-style",
                title: "커서 모양",
                help: "프로그램이 바꾸면 그쪽이 이깁니다",
                kind: Kind::Enum(&[
                    ("block", "블록"),
                    ("bar", "막대"),
                    ("underline", "밑줄"),
                    ("block_hollow", "속 빈 블록"),
                ]),
                default: "block",
            },
            Item {
                key: "cursor-style-blink",
                title: "커서 깜빡임",
                help: "비워 두면 프로그램이 정한 대로 따르고, 정하지 않았으면 깜빡이지 않습니다",
                kind: Kind::Enum(&[("", "기본"), ("true", "깜빡임"), ("false", "깜빡이지 않음")]),
                default: "",
            },
            Item {
                key: "cursor-color",
                title: "커서 색",
                help: "비우면 지금 글자색을 따릅니다",
                kind: Kind::Color,
                default: "",
            },
            Item {
                key: "cursor-opacity",
                title: "커서 불투명도",
                help: "1보다 작으면 칸 위에 섞어 그립니다",
                kind: num(0.0, 1.0, 0.05),
                default: "1",
            },
        ],
    },
    Group {
        id: "window",
        title: "창",
        symbol: "macwindow",
        items: &[
            Item {
                key: "window-decoration",
                title: "창 꾸밈",
                help: "없음이면 제목 막대와 테두리가 없는 창을 만듭니다",
                kind: Kind::Enum(&[
                    ("auto", "자동"),
                    ("client", "앱이 그림"),
                    ("server", "시스템이 그림"),
                    ("none", "없음"),
                ]),
                default: "auto",
            },
            Item {
                key: "macos-titlebar-style",
                title: "제목 막대 모양",
                help: "새 창부터 적용합니다. 숨김은 제목 막대와 신호등 단추를 감춥니다",
                kind: Kind::Enum(&[
                    ("native", "기본"),
                    ("transparent", "투명"),
                    ("tabs", "탭"),
                    ("hidden", "숨김"),
                ]),
                default: "transparent",
            },
            Item {
                key: "window-save-state",
                title: "창 상태 저장",
                help: "앱을 끌 때 창·탭·분할 배치를 적어 두고 다음에 켤 때 되살립니다",
                kind: Kind::Enum(&[("default", "기본"), ("always", "항상"), ("never", "저장하지 않음")]),
                default: "default",
            },
            Item {
                key: "confirm-close-surface",
                title: "닫기 확인",
                help: "프로그램이 도는 칸·탭·창을 닫을 때 먼저 묻습니다. 항상은 셸이 살아 있으면 늘 묻습니다",
                kind: Kind::Enum(&[
                    ("true", "실행 중일 때 묻기"),
                    ("false", "묻지 않기"),
                    ("always", "항상 묻기"),
                ]),
                default: "true",
            },
            Item {
                key: "quit-after-last-window-closed",
                title: "마지막 창을 닫으면 종료",
                help: "끄면 마지막 창을 닫아도 앱이 남고, 메뉴로 새 창을 엽니다",
                kind: Kind::Bool,
                default: if cfg!(target_os = "macos") { "false" } else { "true" },
            },
        ],
    },
    Group {
        id: "input",
        title: "입력",
        symbol: "keyboard",
        items: &[
            Item {
                key: "macos-option-as-alt",
                title: "Option 키를 Alt로",
                help: "Option이 만든 글자 대신 Alt 글자(ESC 앞붙이기)를 보냅니다",
                kind: Kind::Enum(&[
                    ("false", "쓰지 않음"),
                    ("true", "양쪽"),
                    ("left", "왼쪽만"),
                    ("right", "오른쪽만"),
                ]),
                default: "false",
            },
            Item {
                key: "copy-on-select",
                title: "고르면 복사",
                help: "글을 고르는 것을 마치면 자동으로 복사합니다. 선택 클립보드는 시스템 클립보드와 따로입니다",
                kind: Kind::Enum(&[
                    ("none", "복사하지 않음"),
                    ("primary", "선택 클립보드"),
                    ("clipboard", "시스템 클립보드"),
                    ("both", "둘 다"),
                ]),
                default: "primary",
            },
            Item {
                key: "mouse-hide-while-typing",
                title: "입력 중 마우스 포인터 숨김",
                help: "글을 치는 동안 마우스 포인터를 감춥니다",
                kind: Kind::Bool,
                default: "false",
            },
            Item {
                key: "clipboard-paste-protection",
                title: "붙여넣기 보호",
                help: "줄바꿈이 든 글을 괄호 붙여넣기 없이 붙이면 먼저 묻습니다",
                kind: Kind::Bool,
                default: "true",
            },
        ],
    },
];

/// 사용자 설정에서 읽은 `키 = 값` 줄(적힌 차례대로)
pub type UserEntries<'a> = &'a [(String, String)];

/// 지금 값: 사용자 파일에 적혀 있으면 그 값(같은 키가 여럿이면 마지막 줄이 이김, 쌓는 `font-family`는 첫 줄), 아니면 기본값
fn current<'a>(key: &str, user: UserEntries<'a>) -> Option<&'a str> {
    let mut hits = user.iter().filter(|(k, _)| k == key).map(|(_, v)| v.as_str());
    if key == "font-family" {
        hits.next()
    } else {
        hits.next_back()
    }
}

/// 설정 창에 줄 JSON. `fonts`는 `(값, 이름)` 목록 뒤쪽(첫 항목 "기본"은 여기서 붙임), `themes`는 테마 이름
pub fn schema_json(config_path: &Path, user: UserEntries, fonts: &[String], themes: &[String]) -> Value {
    let groups: Vec<Value> = GROUPS
        .iter()
        .map(|g| {
            let items: Vec<Value> = g
                .items
                .iter()
                .map(|it| {
                    let cur = current(it.key, user);
                    let mut o = json!({
                        "key": it.key,
                        "title": it.title,
                        "help": it.help,
                        "default": it.default,
                        "value": cur.unwrap_or(it.default),
                        "set": cur.is_some(),
                    });
                    let m = o.as_object_mut().expect("객체");
                    match &it.kind {
                        Kind::Bool => {
                            m.insert("type".into(), "bool".into());
                        }
                        Kind::Number { min, max, step } => {
                            m.insert("type".into(), "number".into());
                            m.insert("min".into(), json!(min));
                            m.insert("max".into(), json!(max));
                            m.insert("step".into(), json!(step));
                        }
                        Kind::Enum(opts) => {
                            m.insert("type".into(), "enum".into());
                            let v: Vec<Value> = opts.iter().map(|(v, t)| json!({"value": v, "title": t})).collect();
                            m.insert("options".into(), v.into());
                        }
                        Kind::Color => {
                            m.insert("type".into(), "color".into());
                        }
                        Kind::Font => {
                            m.insert("type".into(), "font".into());
                            let mut v = vec![json!({"value": "", "title": "기본(JetBrains Mono)"})];
                            v.extend(fonts.iter().map(|f| json!({"value": f, "title": f})));
                            m.insert("options".into(), v.into());
                        }
                        Kind::Theme => {
                            m.insert("type".into(), "theme".into());
                            let mut v = vec![json!({"value": "", "title": "기본"})];
                            v.extend(themes.iter().map(|t| json!({"value": t, "title": t})));
                            m.insert("options".into(), v.into());
                        }
                    }
                    o
                })
                .collect();
            json!({"id": g.id, "title": g.title, "symbol": g.symbol, "items": items})
        })
        .collect();
    json!({
        "version": 1,
        "config_path": config_path.to_string_lossy(),
        "groups": groups,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Value {
        schema_json(
            Path::new("/x/kkaebi/config"),
            &[],
            &["Menlo".to_string()],
            &["Nord".to_string()],
        )
    }

    fn all_items(v: &Value) -> Vec<&Value> {
        v["groups"]
            .as_array()
            .unwrap()
            .iter()
            .flat_map(|g| g["items"].as_array().unwrap())
            .collect()
    }

    #[test]
    fn 최상위_필드와_탭이_계약대로다() {
        let v = sample();
        assert_eq!(v["version"], 1);
        assert_eq!(v["config_path"], "/x/kkaebi/config");
        let ids: Vec<_> = v["groups"]
            .as_array()
            .unwrap()
            .iter()
            .map(|g| g["id"].as_str().unwrap())
            .collect();
        assert_eq!(ids, ["font", "appearance", "cursor", "window", "input"]);
        for g in v["groups"].as_array().unwrap() {
            for f in ["id", "title", "symbol", "items"] {
                assert!(g.get(f).is_some(), "{f}");
            }
        }
    }

    #[test]
    fn 항목마다_공통_필드가_있고_종류마다_필수_필드가_있다() {
        let v = sample();
        let items = all_items(&v);
        assert!(items.len() >= 20, "{}", items.len());
        for it in items {
            for f in ["key", "title", "help", "type", "default", "value"] {
                assert!(it[f].is_string(), "{} {f}", it["key"]);
            }
            assert!(it["set"].is_boolean());
            match it["type"].as_str().unwrap() {
                "number" => {
                    let (mn, mx, st) = (it["min"].as_f64(), it["max"].as_f64(), it["step"].as_f64());
                    assert!(mn.is_some() && mx.is_some() && st.is_some(), "{}", it["key"]);
                    assert!(mn < mx && st.unwrap() > 0.0);
                }
                "enum" | "font" | "theme" => {
                    let o = it["options"].as_array().unwrap();
                    assert!(!o.is_empty());
                    for e in o {
                        assert!(e["value"].is_string() && e["title"].is_string());
                    }
                }
                "bool" | "string" | "color" => {}
                t => panic!("모르는 type {t}"),
            }
        }
    }

    #[test]
    fn 글꼴과_테마_목록_첫_항목은_기본이다() {
        let v = sample();
        let items = all_items(&v);
        let font = items.iter().find(|i| i["type"] == "font").unwrap();
        assert_eq!(
            font["options"][0],
            json!({"value": "", "title": "기본(JetBrains Mono)"})
        );
        assert_eq!(font["options"][1]["value"], "Menlo");
        let theme = items.iter().find(|i| i["type"] == "theme").unwrap();
        assert_eq!(theme["options"][0], json!({"value": "", "title": "기본"}));
        assert_eq!(theme["options"][1]["value"], "Nord");
    }

    #[test]
    fn 키는_겹치지_않고_모두_깨비가_아는_키이며_기본값이_해석기를_통과한다() {
        let mut seen = std::collections::HashSet::new();
        for g in GROUPS {
            for it in g.items {
                assert!(seen.insert(it.key), "겹침 {}", it.key);
                crate::config_edit::check_value(it.key, it.default)
                    .unwrap_or_else(|e| panic!("{} 기본값 {:?}: {e}", it.key, it.default));
                // 고를 수 있는 값도 모두 해석기를 통과한다
                if let Kind::Enum(opts) = &it.kind {
                    assert!(
                        opts.iter().any(|(v, _)| *v == it.default),
                        "{} 기본값이 목록에 없음",
                        it.key
                    );
                    for (v, _) in *opts {
                        crate::config_edit::check_value(it.key, v).unwrap_or_else(|e| panic!("{} {v:?}: {e}", it.key));
                    }
                }
                if let Kind::Number { min, max, .. } = it.kind {
                    for n in [min, max] {
                        crate::config_edit::check_value(it.key, &n.to_string())
                            .unwrap_or_else(|e| panic!("{} {n}: {e}", it.key));
                    }
                }
            }
        }
    }

    #[test]
    fn 기본값은_깨비의_실제_기본값과_같다() {
        let shown = crate::Config::default().render();
        for g in GROUPS {
            for it in g.items {
                // 글꼴은 빈 값이 넣어 둔 글꼴을 뜻한다(render가 설명 주석을 붙임)
                if matches!(it.kind, Kind::Font) {
                    continue;
                }
                let Some(line) = shown.lines().find(|l| l.starts_with(&format!("{} = ", it.key))) else {
                    continue;
                };
                let actual = line.split_once(" = ").unwrap().1.split("  #").next().unwrap().trim();
                let expect = match &it.kind {
                    // `10,10` 꼴이면 첫 값
                    Kind::Number { .. } => actual.split(',').next().unwrap(),
                    _ => actual,
                };
                let same = match (&it.kind, expect.parse::<f64>(), it.default.parse::<f64>()) {
                    (Kind::Number { .. }, Ok(a), Ok(b)) => (a - b).abs() < 1e-6,
                    _ => expect == it.default,
                };
                assert!(same, "{}: 기본 {:?}, 실제 {:?}", it.key, it.default, actual);
            }
        }
    }

    #[test]
    fn 적힌_값은_value와_set에_나온다() {
        let user = vec![
            ("font-size".to_string(), "18".to_string()),
            ("font-size".to_string(), "20".to_string()),
            ("font-family".to_string(), "Menlo".to_string()),
            ("font-family".to_string(), "Courier".to_string()),
        ];
        let v = schema_json(Path::new("/c"), &user, &[], &[]);
        let items = all_items(&v);
        let size = items.iter().find(|i| i["key"] == "font-size").unwrap();
        assert_eq!(
            (size["value"].as_str(), size["set"].as_bool()),
            (Some("20"), Some(true))
        );
        let fam = items.iter().find(|i| i["key"] == "font-family").unwrap();
        assert_eq!(fam["value"], "Menlo");
        let th = items.iter().find(|i| i["key"] == "font-thicken").unwrap();
        assert_eq!(
            (th["value"].as_str(), th["set"].as_bool()),
            (Some("false"), Some(false))
        );
    }
}
