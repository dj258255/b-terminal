//! 사용자 설정 파일의 글을 키 하나만 고치는 순수 함수(#1080). 설정 창이 `kkaebi +set-config`로 부른다.
//! 주석·빈 줄·다른 키의 글과 순서는 한 글자도 바꾸지 않는다. 파일 입출력은 부르는 쪽(bt-app)이 맡는다

/// 여러 줄을 쌓아 목록이 되는 키. 앞 줄을 지우면 사용자가 적은 대체 목록이 사라지므로 첫 줄(주 글꼴)만 바꾼다
const LIST_KEYS: &[&str] = &["font-family"];

/// `키 = 값` 줄인가(주석·빈 줄이 아니고, 첫 `=` 앞이 키와 같다). 설정 로더(`read_entries`)와 같은 규칙
fn is_key_line(line: &str, key: &str) -> bool {
    let t = line.trim();
    if t.is_empty() || t.starts_with('#') {
        return false;
    }
    t.split_once('=').is_some_and(|(k, _)| k.trim() == key)
}

/// 줄 끝의 줄바꿈 글(`\n`, `\r\n`, 없으면 빈 글)
fn line_ending(line: &str) -> &str {
    if line.ends_with("\r\n") {
        "\r\n"
    } else if line.ends_with('\n') {
        "\n"
    } else {
        ""
    }
}

/// 값을 설정 파일에 넣어도 되는지 본다: 줄바꿈·제어 문자가 있으면 거부(줄을 끼워 넣는 길을 막는다)
pub fn check_text_safe(key: &str, value: &str) -> Result<(), String> {
    if key.is_empty() || key.starts_with('#') || key.chars().any(|c| c.is_whitespace() || c == '=' || c.is_control()) {
        return Err(format!("키 이름이 올바르지 않습니다: {key}"));
    }
    if value.chars().any(char::is_control) {
        return Err("값에 줄바꿈이나 제어 문자를 넣을 수 없습니다".into());
    }
    Ok(())
}

/// 키와 값을 깨비의 설정 해석기로 검사한다. 모르는 키나 읽지 못하는 값이면 한국어 이유를 돌려준다.
/// `config-file`은 다른 파일을 끌어오는 키라 설정 창이 고치지 않는다
pub fn check_value(key: &str, value: &str) -> Result<(), String> {
    check_text_safe(key, value)?;
    if key == "config-file" {
        return Err("config-file은 이 길로 고치지 않습니다".into());
    }
    let cfg = crate::Config::from_text(&format!("{key} = {}\n", value.trim()), true);
    match cfg.warnings.first() {
        None => Ok(()),
        Some(w) => {
            // `<글>:1: ` 앞붙이를 떼고 이유만 남긴다
            let msg = w.strip_prefix("<글>:1: ").unwrap_or(w);
            Err(msg.to_string())
        }
    }
}

/// `키 = 값`을 반영한다. 같은 키가 여러 줄이면 마지막 줄을 고치고 앞 줄은 지운다(마지막이 이기는 문법이라 화면과 파일이 같게).
/// `font-family`처럼 쌓는 키는 첫 줄만 고치고 나머지는 둔다. 없으면 끝에 줄을 더한다(끝 줄바꿈 보장)
pub fn set_key(text: &str, key: &str, value: &str) -> String {
    let value = value.trim();
    let lines: Vec<&str> = text.split_inclusive('\n').collect();
    let hits: Vec<usize> = (0..lines.len()).filter(|&i| is_key_line(lines[i], key)).collect();
    let list = LIST_KEYS.contains(&key);
    let Some(&target) = (if list { hits.first() } else { hits.last() }) else {
        let mut out = text.to_string();
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&format!("{key} = {value}\n"));
        return out;
    };
    let mut out = String::with_capacity(text.len() + value.len());
    for (i, l) in lines.iter().enumerate() {
        if i == target {
            out.push_str(&format!("{key} = {value}{}", line_ending(l)));
        } else if hits.contains(&i) && !list {
            // 앞 줄은 지운다
        } else {
            out.push_str(l);
        }
    }
    out
}

/// 그 키의 줄을 모두 지워 기본값으로 돌린다. 주석 처리된 줄은 건드리지 않는다
pub fn reset_key(text: &str, key: &str) -> String {
    text.split_inclusive('\n').filter(|l| !is_key_line(l, key)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn 없는_키는_끝에_줄을_더한다() {
        assert_eq!(set_key("a = 1\n", "font-size", "14"), "a = 1\nfont-size = 14\n");
        assert_eq!(set_key("", "font-size", "14"), "font-size = 14\n");
    }

    #[test]
    fn 끝_줄바꿈이_없으면_보태고_더한다() {
        assert_eq!(set_key("a = 1", "b", "2"), "a = 1\nb = 2\n");
    }

    #[test]
    fn 있는_키는_그_줄만_고치고_나머지는_그대로() {
        let t = "# 머리말\n\nfont-size = 12\n  # 들여쓴 주석\ntheme = X\n";
        assert_eq!(
            set_key(t, "font-size", "15"),
            "# 머리말\n\nfont-size = 15\n  # 들여쓴 주석\ntheme = X\n"
        );
    }

    #[test]
    fn 같은_키가_여러_줄이면_마지막을_고치고_앞은_지운다() {
        let t = "font-size = 1\n# c\nfont-size=2\nx = y\nfont-size = 3\nz = w\n";
        assert_eq!(set_key(t, "font-size", "9"), "# c\nx = y\nfont-size = 9\nz = w\n");
    }

    #[test]
    fn 주석_처리된_키는_건드리지_않고_끝에_더한다() {
        let t = "# font-size = 12\n";
        assert_eq!(set_key(t, "font-size", "15"), "# font-size = 12\nfont-size = 15\n");
    }

    #[test]
    fn 키_이름이_앞부분만_같으면_다른_키다() {
        let t = "font-size-adjust = 1\n";
        assert_eq!(set_key(t, "font-size", "15"), "font-size-adjust = 1\nfont-size = 15\n");
        assert_eq!(reset_key(t, "font-size"), t);
    }

    #[test]
    fn 줄바꿈_모양과_끝_줄_없음을_지킨다() {
        assert_eq!(
            set_key("a = 1\r\nfont-size = 2\r\nb = 3\r\n", "font-size", "7"),
            "a = 1\r\nfont-size = 7\r\nb = 3\r\n"
        );
        assert_eq!(
            set_key("a = 1\nfont-size = 2", "font-size", "7"),
            "a = 1\nfont-size = 7"
        );
    }

    #[test]
    fn 글꼴_집안은_첫_줄만_고치고_대체_목록은_둔다() {
        let t = "font-family = A\nfont-family = B\nfont-family = C\n";
        assert_eq!(
            set_key(t, "font-family", "Z"),
            "font-family = Z\nfont-family = B\nfont-family = C\n"
        );
    }

    #[test]
    fn 초기화는_그_키의_줄을_모두_지운다() {
        let t = "# font-size = 9\nfont-size = 1\nx = y\nfont-size = 2\n";
        assert_eq!(reset_key(t, "font-size"), "# font-size = 9\nx = y\n");
        assert_eq!(reset_key("x = y\n", "font-size"), "x = y\n");
    }

    #[test]
    fn 값의_앞뒤_공백은_다듬는다() {
        assert_eq!(set_key("", "theme", "  Nord  "), "theme = Nord\n");
    }

    #[test]
    fn 줄바꿈과_제어_문자가_든_값은_거부한다() {
        assert!(check_value("font-size", "13\nkeybind = a=b").is_err());
        assert!(check_value("font-size", "13\r").is_err());
        assert!(check_value("theme", "a\u{1b}b").is_err());
        assert!(check_value("font\nsize", "13").is_err());
        assert!(check_value("", "13").is_err());
    }

    #[test]
    fn 해석기가_받는_값만_통과한다() {
        assert!(check_value("font-size", "14").is_ok());
        assert!(check_value("cursor-style", "bar").is_ok());
        assert!(check_value("font-size", "abc").is_err());
        assert!(check_value("font-size", "9999").is_err());
        assert!(check_value("cursor-style", "triangle").is_err());
        assert!(check_value("no-such-key", "1").is_err());
        assert!(check_value("config-file", "/etc/passwd").is_err());
    }
}
