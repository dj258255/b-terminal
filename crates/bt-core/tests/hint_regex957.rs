//! #957: `hint-regex`(힌트 `hints:regex`가 찾는 사용자 정규식). `link-url-regex`(#929)와 같은 상한·같은 되풀이 규칙

use bt_core::Config;

#[test]
fn default_has_no_hint_regex() {
    assert!(Config::default().hint_regex.is_empty());
}

#[test]
fn config_reads_hint_regex_and_drops_bad_ones() {
    let c = Config::from_text(
        "hint-regex = JIRA-[0-9]+\nhint-regex = (unclosed\nhint-regex = (?P<hint>[0-9a-f]{7,40})\nhint-regex = (?<=a)b\n",
        true,
    );
    assert_eq!(
        c.hint_regex,
        vec!["JIRA-[0-9]+".to_string(), "(?P<hint>[0-9a-f]{7,40})".to_string()]
    );
    assert_eq!(
        c.warnings.iter().filter(|w| w.contains("hint-regex")).count(),
        2,
        "{:?}",
        c.warnings
    );
    assert!(c.warnings.iter().any(|w| w.contains("(unclosed")));
}

#[test]
fn empty_value_clears_and_count_is_capped() {
    let c = Config::from_text("hint-regex = a+\nhint-regex =\nhint-regex = b+\n", true);
    assert_eq!(c.hint_regex, vec!["b+".to_string()]);
    let many: String = (0..40).map(|i| format!("hint-regex = x{i}\n")).collect();
    let c = Config::from_text(&many, true);
    assert_eq!(c.hint_regex.len(), bt_core::user_regex::MAX_PATTERNS);
    assert!(c.warnings.iter().any(|w| w.contains("hint-regex")));
}

#[test]
fn show_config_lists_each_hint_regex() {
    let c = Config::from_text("hint-regex = JIRA-[0-9]+\nhint-regex = v[0-9]+\\.[0-9]+\n", true);
    let shown = c.render();
    assert!(shown.contains("hint-regex = JIRA-[0-9]+"), "{shown}");
    assert!(shown.contains("hint-regex = v[0-9]+\\.[0-9]+"), "{shown}");
}
