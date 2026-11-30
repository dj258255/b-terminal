//! 유니코드 글자 넣기(#969, kitty `unicode_input` kitten): 코드 포인트(16진)나 이름의 낱말로 글자를 찾아 목록에 보인다.
//! 여기는 창과 상관없는 순수 모델이다. 고른 글자를 칸에 넣는 일은 사람이 친 글의 길(`App::commit_text`)이 한다

use std::cell::RefCell;
use std::sync::OnceLock;

/// 목록에 보이는 글자 수 상한. 이름 낱말 하나(`a` 같은)가 수만 개에 맞아도 목록·프레임 비용이 늘지 않게 한다
pub const MAX_HITS: usize = 100;

/// 코드 포인트 입력의 16진수 자리 수 상한(`U+10FFFF`는 6자리). 더 길면 숫자가 아니다
const MAX_HEX_DIGITS: usize = 8;

/// 글자 하나의 검색 결과
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Hit {
    pub ch: char,
    /// 유니코드 이름(소문자). 이름이 없는 글자(할당 안 됨·사설 영역 등)는 빈 글
    pub name: String,
}

/// 넣을 수 있는 글자인가. kitty(`codepoint_ok`)처럼 U+0020 이하·DEL·C1 제어 문자를 막고, 서로게이트(Rust `char`로 만들 수 없다)와
/// 범위 밖(`char`로 만들 수 없다)도 막는다. kitty가 막지 않는 비문자(U+FDD0~FDEF, 각 면의 U+xxFFFE·U+xxFFFF)도 여기서는 막는다
pub fn insertable(c: char) -> bool {
    let n = c as u32;
    if n <= 0x20 || (0x7F..=0x9F).contains(&n) {
        return false;
    }
    !is_noncharacter(n)
}

fn is_noncharacter(n: u32) -> bool {
    (0xFDD0..=0xFDEF).contains(&n) || (n & 0xFFFE) == 0xFFFE
}

/// 코드 포인트 입력을 읽는다: `2192`, `U+2192`, `u+2192`, `0x2192`. 16진수 한 개만이고, 넣을 수 없는 값이면 없음.
/// 앞뒤 공백은 무시한다. 여러 코드 포인트나 다른 글이 섞이면 없음(이름 검색으로 넘어간다)
pub fn parse_code(query: &str) -> Option<char> {
    let q = query.trim();
    let digits = q
        .strip_prefix("U+")
        .or_else(|| q.strip_prefix("u+"))
        .or_else(|| q.strip_prefix("0x"))
        .or_else(|| q.strip_prefix("0X"))
        .unwrap_or(q);
    if digits.is_empty() || digits.len() > MAX_HEX_DIGITS || !digits.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let c = char::from_u32(u32::from_str_radix(digits, 16).ok()?)?;
    insertable(c).then_some(c)
}

/// 글자의 이름(소문자). 없으면 빈 글
pub fn name_of(c: char) -> String {
    unicode_names2::name(c)
        .map(|n| n.to_string().to_lowercase())
        .unwrap_or_default()
}

/// 이름 낱말 검색에 쓰는 표: (글자, 소문자 이름). 처음 찾을 때 한 번 만든다.
/// CJK 통합 한자와 한글 음절은 이름이 규칙으로 만들어지는 글자(수만 개)라 표에서 빼고, 코드 포인트 입력으로 넣는다
fn table() -> &'static [(char, String)] {
    static TABLE: OnceLock<Vec<(char, String)>> = OnceLock::new();
    TABLE.get_or_init(|| {
        (0x21..=0x10FFFFu32)
            .filter_map(char::from_u32)
            .filter(|&c| insertable(c) && !algorithmic_name(c))
            .filter_map(|c| unicode_names2::name(c).map(|n| (c, n.to_string().to_lowercase())))
            .collect()
    })
}

/// 이름이 규칙으로 만들어지는 글자(CJK 통합 한자·호환 한자, 한글 음절, 서하·거란 글자 등 큰 묶음)
fn algorithmic_name(c: char) -> bool {
    let n = c as u32;
    matches!(n,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0xAC00..=0xD7A3 | 0x17000..=0x187FF
        | 0x18B00..=0x18CFF | 0x1B170..=0x1B2FF | 0x20000..=0x323AF | 0xF900..=0xFAFF)
}

/// 이름 표를 미리 만든다(목록을 열 때 다른 스레드에서 부른다)
pub fn warm_up() {
    let _ = table();
}

/// 이름 낱말로 찾는다(kitty와 같은 규칙): 검색어의 낱말마다 이름의 어느 낱말의 앞부분이어야 하고, 모든 낱말이 맞아야 한다.
/// 이름 전체가 같은 글자(별칭 포함)는 맨 앞에 둔다. 나머지는 이름이 짧은 것부터, 같으면 코드 포인트 차례
pub fn search_name(query: &str) -> Vec<Hit> {
    let q = query.trim().to_lowercase();
    let words: Vec<&str> = q.split_whitespace().collect();
    if words.is_empty() {
        return Vec::new();
    }
    let mut out: Vec<Hit> = Vec::new();
    if let Some(c) = unicode_names2::character(&q).filter(|&c| insertable(c)) {
        out.push(Hit {
            ch: c,
            name: name_of(c),
        });
    }
    let mut found: Vec<&(char, String)> = table()
        .iter()
        .filter(|(_, name)| words.iter().all(|w| name.split(' ').any(|nw| nw.starts_with(w))))
        .collect();
    found.sort_by_key(|(c, name)| (name.len(), *c as u32));
    for (c, name) in found {
        if out.len() >= MAX_HITS {
            break;
        }
        if out.iter().all(|h| h.ch != *c) {
            out.push(Hit {
                ch: *c,
                name: name.clone(),
            });
        }
    }
    out
}

/// 빈 검색어일 때 보이는 자주 쓰는 글자(화살표·수학·따옴표·상자 그리기)
const COMMON: &str = "→←↑↓↔⇒⇐⇔✓✗✔✖•·…—–°±×÷≠≤≥≈∞√∑π©®™€£¥§¶†‡“”‘’«»─│┌┐└┘├┤┬┴┼█▀▄░▒▓●○■□▲▼◆★☆♥";

/// 검색어 하나의 결과: 코드 포인트로 읽히면 그 글자가 맨 앞, 이어서 이름 낱말에 맞는 글자.
/// 검색어가 비면 자주 쓰는 글자. 목록을 프레임마다 다시 만들지 않게 마지막 검색 하나는 기억한다
pub fn search(query: &str) -> Vec<Hit> {
    thread_local! {
        static LAST: RefCell<Option<(String, Vec<Hit>)>> = const { RefCell::new(None) };
    }
    if let Some(hits) = LAST.with(|l| l.borrow().as_ref().filter(|(q, _)| q == query).map(|(_, h)| h.clone())) {
        return hits;
    }
    let hits = search_uncached(query);
    LAST.with(|l| *l.borrow_mut() = Some((query.to_string(), hits.clone())));
    hits
}

fn search_uncached(query: &str) -> Vec<Hit> {
    if query.trim().is_empty() {
        return COMMON
            .chars()
            .filter(|&c| insertable(c))
            .map(|ch| Hit { ch, name: name_of(ch) })
            .collect();
    }
    let mut out: Vec<Hit> = Vec::new();
    if let Some(c) = parse_code(query) {
        out.push(Hit {
            ch: c,
            name: name_of(c),
        });
    }
    for h in search_name(query) {
        if out.len() >= MAX_HITS {
            break;
        }
        if out.iter().all(|o| o.ch != h.ch) {
            out.push(h);
        }
    }
    out
}

/// 목록의 글자 칸: 방향·숨김 글자는 그리지 않고 자리표(□)로, 앞 글자에 붙는 결합 글자는 점선 원(◌) 위에 얹어 보인다.
/// 터미널 출력이 아니라 사용자가 고른 글자이지만, 방향을 뒤집는 글자(U+202E 등)가 목록 줄을 망가뜨리면 안 된다
pub fn glyph_for_list(c: char) -> String {
    let s = c.to_string();
    if bt_core::proto::printable(&s) != s {
        return "□".to_string();
    }
    if name_of(c).starts_with("combining ") {
        return format!("◌{c}");
    }
    s
}

/// 목록의 한 줄 이름: `→  U+2192`
pub fn label(c: char) -> String {
    format!("{}  U+{:04X}", glyph_for_list(c), c as u32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_forms_are_read() {
        for q in ["2192", "U+2192", "u+2192", "0x2192", " 2192 ", "0X2192"] {
            assert_eq!(parse_code(q), Some('→'), "{q}");
        }
        assert_eq!(parse_code("1F600"), Some('😀'));
        assert_eq!(parse_code("10FFFF"), None, "비문자");
        assert_eq!(parse_code("10FFFD"), Some('\u{10FFFD}'));
    }

    #[test]
    fn code_input_rejects_what_cannot_be_inserted() {
        for q in [
            "0",
            "7",
            "1b",
            "1f",
            "20",
            "7f",
            "80",
            "9f", // C0·공백·DEL·C1
            "d800",
            "dfff",
            "DBFF", // 서로게이트
            "fffe",
            "ffff",
            "1fffe",
            "10ffff",
            "fdd0",
            "fdef", // 비문자
            "110000",
            "ffffffff",
            "100000000", // 범위 밖
            "",
            "u+",
            "0x",
            "zz",
            "12 34",
            "-1",
            "+41",
            "2192x",     // 숫자가 아님
            "000002192", // 9자리는 앞이 0이어도 코드 포인트로 읽지 않는다
        ] {
            assert_eq!(parse_code(q), None, "{q}");
        }
    }

    #[test]
    fn insertable_boundaries() {
        for n in [
            0u32, 0x08, 0x0A, 0x1B, 0x1F, 0x20, 0x7F, 0x80, 0x85, 0x9F, 0xFDD0, 0xFDEF, 0xFFFE, 0xFFFF, 0x1FFFE,
            0x10FFFF,
        ] {
            assert!(!insertable(char::from_u32(n).unwrap()), "U+{n:04X}");
        }
        for n in [
            0x21u32, 0x41, 0xA0, 0xA1, 0x2192, 0xFDCF, 0xFDF0, 0xFFFD, 0x1F600, 0x10FFFD,
        ] {
            assert!(insertable(char::from_u32(n).unwrap()), "U+{n:04X}");
        }
    }

    #[test]
    fn bidi_controls_are_insertable_but_never_drawn_raw() {
        // 방향 제어 글자는 kitty처럼 넣을 수 있다. 목록 줄에는 그대로 그리지 않는다
        for c in ['\u{202E}', '\u{202A}', '\u{2066}', '\u{200F}', '\u{200B}', '\u{FEFF}'] {
            assert!(insertable(c), "{c:?}");
            assert_eq!(glyph_for_list(c), "□", "{c:?}");
            assert!(!label(c).contains(c), "{c:?}");
        }
        assert_eq!(label('\u{202E}'), "□  U+202E");
        assert_eq!(glyph_for_list('→'), "→");
        assert_eq!(glyph_for_list('\u{0301}'), "◌\u{0301}", "결합 글자");
    }

    #[test]
    fn alias_names_find_their_char_first() {
        // 별칭(NameAliases)은 이름 낱말이 아니므로 이름 전체가 같을 때만 찾는다
        let h = search_name("ZWJ");
        assert_eq!(h.first().map(|x| x.ch), Some('\u{200D}'), "{h:?}");
        assert_eq!(search("zwj")[0].ch, '\u{200D}');
    }

    #[test]
    fn name_words_are_prefixes_and_all_must_match() {
        let h = search_name("right arrow");
        assert!(h.iter().any(|x| x.ch == '→'), "{h:?}");
        assert!(h.iter().all(|x| x.name.contains("right") && x.name.contains("arrow")));
        let h = search_name("rightw arr");
        assert!(h.iter().any(|x| x.ch == '→'));
        assert!(search_name("rightwards zzzzqq").is_empty());
        assert!(search_name("   ").is_empty());
    }

    #[test]
    fn full_name_comes_first_and_shorter_names_next() {
        let h = search_name("RIGHTWARDS ARROW");
        assert_eq!(h[0].ch, '→');
        assert_eq!(h[0].name, "rightwards arrow");
        let h = search_name("snowman");
        assert_eq!(h[0].ch, '☃');
    }

    #[test]
    fn results_never_include_uninsertable_and_are_capped() {
        let h = search_name("a");
        assert_eq!(h.len(), MAX_HITS);
        assert!(h.iter().all(|x| insertable(x.ch)));
        for q in ["control", "nul", "delete", "surrogate", "private", "start of"] {
            assert!(search_name(q).iter().all(|x| insertable(x.ch)), "{q}");
        }
    }

    #[test]
    fn search_puts_the_code_match_first_without_duplicates() {
        let h = search("2192");
        assert_eq!(h[0].ch, '→');
        assert_eq!(h[0].name, "rightwards arrow");
        let h = search("bad"); // 16진수이면서 이름 낱말(BAD…)이기도 하다
        assert_eq!(h[0].ch, '\u{BAD}');
        let mut seen = std::collections::HashSet::new();
        assert!(h.iter().all(|x| seen.insert(x.ch)));
        // 같은 검색어를 다시 해도 같다(기억한 결과)
        assert_eq!(search("bad"), h);
    }

    #[test]
    fn empty_query_shows_common_characters() {
        let h = search("");
        assert!(h.len() > 20 && h.iter().any(|x| x.ch == '→') && h.iter().all(|x| insertable(x.ch)));
        assert_eq!(search("  "), h);
    }

    #[test]
    fn unnamed_assigned_ranges_do_not_panic() {
        assert_eq!(name_of('\u{E000}'), "", "사설 영역은 이름이 없다");
        assert_eq!(search("e000")[0].name, "");
    }
}
