//! 붙여넣기 기록(#961, iTerm2 Paste History): 사람이 복사하고 붙여넣은 글을 앱 메모리에만 남겨 목록에서 다시 고르게 한다.
//! 디스크에 쓰지 않고(앱이 끝나면 사라진다), 프로그램이 OSC 52로 쓴 글·스크립트가 넣은 글·보안 입력 중의 글은 넣지 않는다.
//! 여기는 창과 상관없는 순수 모델이다. 고른 글을 붙이는 일은 사람의 붙여넣기(`App::paste`)가 한다

use std::collections::VecDeque;

/// 글 하나의 상한(바이트). 넘는 글은 기록하지 않는다
pub const MAX_ENTRY_BYTES: usize = 1024 * 1024;
/// 기록 전체의 상한(바이트). 넘으면 오래된 글부터 버린다. 글 수(`paste-history-size`)가 최대여도 메모리가 이를 넘지 않게 한다
pub const MAX_TOTAL_BYTES: usize = 32 * 1024 * 1024;
/// 목록에 보이는 한 줄의 글자 수
pub const PREVIEW_CHARS: usize = 120;

/// 기록한 글 하나. 목록에 쓸 값은 기록할 때 한 번만 만든다(목록은 프레임마다 다시 그려지고, 글은 1MiB까지다)
#[derive(Debug, Clone, PartialEq)]
pub struct Item {
    /// 기록할 때마다 하나씩 늘어나는 번호. 목록을 연 사이에 기록이 바뀌어도 고른 글을 번호로 다시 찾는다
    pub id: u64,
    pub text: String,
    /// 목록에 보이는 한 줄(제어 문자·방향 글자를 지우고 공백을 하나로 줄여 앞부분만)
    pub preview: String,
    pub lines: usize,
    pub chars: usize,
}

#[derive(Debug, Default)]
pub struct PasteHistory {
    items: VecDeque<Item>,
    limit: usize,
    total: usize,
    next_id: u64,
}

/// 이 상황에서 기록해도 되는가. 암호 입력 중이거나 보안 입력이 켜져 있거나 스크립트(AppleScript·제어 소켓)가 한 일이면 안 된다
pub fn recordable(password: bool, secure: bool, scripted: bool) -> bool {
    !(password || secure || scripted)
}

/// 목록의 한 줄: `printable`(제어 문자는 공백, 방향·숨김 글자는 삭제)을 지나 공백을 하나로 줄이고 `PREVIEW_CHARS`까지만.
/// 글이 1MiB여도 앞부분만 보므로 먼저 앞쪽만 떼어 쓴다
pub fn preview_line(text: &str) -> String {
    let head: String = text.chars().take(PREVIEW_CHARS * 4).collect();
    let clean = bt_core::proto::printable(&head);
    let one: String = clean.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut out: String = one.chars().take(PREVIEW_CHARS).collect();
    if one.chars().count() > PREVIEW_CHARS || text.chars().nth(PREVIEW_CHARS * 4).is_some() {
        out.push('…');
    }
    out
}

/// 목록의 부제: 줄 수와 글자 수
pub fn subtitle(lines: usize, chars: usize) -> String {
    if lines > 1 {
        format!("{lines}줄 · {chars}자")
    } else {
        format!("{chars}자")
    }
}

impl PasteHistory {
    pub fn new(limit: usize) -> Self {
        Self {
            limit,
            ..Self::default()
        }
    }

    pub fn limit(&self) -> usize {
        self.limit
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// 글 수 상한을 바꾼다. 0이면 모두 지우고 끈다. 줄이면 오래된 글부터 버린다
    pub fn set_limit(&mut self, limit: usize) {
        self.limit = limit;
        self.trim();
    }

    /// 글 수와 총량 상한을 지킬 때까지 오래된 글부터 버린다
    fn trim(&mut self) {
        while self.items.len() > self.limit || self.total > MAX_TOTAL_BYTES {
            let Some(old) = self.items.pop_back() else { break };
            self.total -= old.text.len();
        }
    }

    /// 글을 기록한다. 기록했으면 참. 꺼져 있거나(상한 0), 빈 글·공백뿐인 글이거나, 1MiB를 넘으면 하지 않는다.
    /// 이미 있는 글이면 새로 더하지 않고 맨 앞으로 옮긴다
    pub fn record(&mut self, text: &str) -> bool {
        if self.limit == 0 || text.len() > MAX_ENTRY_BYTES || text.trim().is_empty() {
            return false;
        }
        if let Some(at) = self.items.iter().position(|i| i.text == text) {
            let id = self.items[at].id;
            return self.touch(id);
        }
        let id = self.next_id;
        self.next_id += 1;
        self.total += text.len();
        self.items.push_front(Item {
            id,
            text: text.to_string(),
            preview: preview_line(text),
            lines: text.lines().count().max(1),
            chars: text.chars().count(),
        });
        self.trim();
        true
    }

    /// 고른 글을 맨 앞으로 옮긴다(쓴 글이 가장 최근이 되게). 없으면 거짓
    pub fn touch(&mut self, id: u64) -> bool {
        let Some(at) = self.items.iter().position(|i| i.id == id) else {
            return false;
        };
        if let Some(item) = self.items.remove(at) {
            self.items.push_front(item);
        }
        true
    }

    /// 번호로 글을 찾는다
    pub fn get(&self, id: u64) -> Option<&Item> {
        self.items.iter().find(|i| i.id == id)
    }

    /// 최근 것부터
    pub fn iter(&self) -> impl Iterator<Item = &Item> {
        self.items.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn texts(h: &PasteHistory) -> Vec<&str> {
        h.iter().map(|i| i.text.as_str()).collect()
    }

    #[test]
    fn newest_first_and_capped_by_count() {
        let mut h = PasteHistory::new(3);
        for t in ["a", "b", "c", "d"] {
            assert!(h.record(t));
        }
        assert_eq!(texts(&h), ["d", "c", "b"], "넘으면 가장 오래된 글부터 버린다");
        assert_eq!(h.len(), 3);
    }

    #[test]
    fn duplicate_moves_to_front_without_growing() {
        let mut h = PasteHistory::new(5);
        for t in ["a", "b", "c"] {
            h.record(t);
        }
        assert!(h.record("a"));
        assert_eq!(texts(&h), ["a", "c", "b"]);
        assert_eq!(h.len(), 3);
        // 앞뒤 공백이나 줄바꿈이 다르면 다른 글이다(붙이는 글은 원래 글이다)
        h.record("a\n");
        assert_eq!(texts(&h), ["a\n", "a", "c", "b"]);
    }

    #[test]
    fn zero_limit_turns_it_off_and_clears() {
        let mut h = PasteHistory::new(0);
        assert!(!h.record("x"), "상한 0이면 기록하지 않는다");
        assert_eq!(h.len(), 0);
        h.set_limit(2);
        h.record("x");
        h.record("y");
        assert_eq!(h.len(), 2);
        h.set_limit(0);
        assert_eq!((h.len(), h.limit()), (0, 0), "끄면 지금까지의 글도 지운다");
        assert!(!h.record("z"));
    }

    #[test]
    fn shrinking_the_limit_drops_the_oldest() {
        let mut h = PasteHistory::new(4);
        for t in ["a", "b", "c", "d"] {
            h.record(t);
        }
        h.set_limit(2);
        assert_eq!(texts(&h), ["d", "c"]);
        h.set_limit(10);
        assert_eq!(texts(&h), ["d", "c"], "늘려도 버린 글은 돌아오지 않는다");
    }

    #[test]
    fn empty_blank_and_oversized_text_is_not_recorded() {
        let mut h = PasteHistory::new(5);
        assert!(!h.record(""));
        assert!(!h.record(" \n\t "));
        let big = "x".repeat(MAX_ENTRY_BYTES + 1);
        assert!(!h.record(&big), "1MiB를 넘는 글은 넣지 않는다");
        let edge = "x".repeat(MAX_ENTRY_BYTES);
        assert!(h.record(&edge), "정확히 1MiB는 넣는다");
        assert_eq!(h.len(), 1);
    }

    #[test]
    fn total_bytes_are_capped_by_dropping_the_oldest() {
        let mut h = PasteHistory::new(100);
        let chunk = MAX_ENTRY_BYTES;
        for i in 0..(MAX_TOTAL_BYTES / chunk + 5) {
            // 모두 다른 글이어야 한다(같으면 앞으로 옮기기만 한다)
            let mut t = format!("{i:08}");
            t.push_str(&"y".repeat(chunk - t.len()));
            h.record(&t);
        }
        assert!(
            h.len() <= MAX_TOTAL_BYTES / chunk,
            "글 수가 {} 이하여야 한다",
            MAX_TOTAL_BYTES / chunk
        );
        let sum: usize = h.iter().map(|i| i.text.len()).sum();
        assert!(sum <= MAX_TOTAL_BYTES);
        assert!(
            h.iter()
                .next()
                .unwrap()
                .text
                .starts_with(&format!("{:08}", MAX_TOTAL_BYTES / chunk + 4))
        );
    }

    #[test]
    fn ids_find_the_same_text_even_after_the_list_changes() {
        let mut h = PasteHistory::new(3);
        h.record("one");
        h.record("two");
        let id = h.iter().find(|i| i.text == "one").unwrap().id;
        h.record("three");
        h.record("four");
        h.record("five");
        assert!(
            h.get(id).is_none(),
            "밀려난 글은 번호로도 찾지 못한다(다른 글을 가리키지 않는다)"
        );
        let id = h.iter().next().unwrap().id;
        h.record("six");
        assert_eq!(h.get(id).map(|i| i.text.as_str()), Some("five"));
    }

    #[test]
    fn touch_moves_to_front() {
        let mut h = PasteHistory::new(3);
        for t in ["a", "b", "c"] {
            h.record(t);
        }
        let a = h.iter().find(|i| i.text == "a").unwrap().id;
        assert!(h.touch(a));
        assert_eq!(texts(&h), ["a", "c", "b"]);
        assert!(!h.touch(9999));
    }

    #[test]
    fn who_may_record() {
        assert!(recordable(false, false, false));
        assert!(!recordable(true, false, false), "암호 입력 중");
        assert!(!recordable(false, true, false), "보안 입력 켜짐");
        assert!(!recordable(false, false, true), "스크립트가 한 일");
    }

    #[test]
    fn preview_is_one_clean_line() {
        assert_eq!(preview_line("ls -la\n\tcd /tmp\r\n"), "ls -la cd /tmp");
        // 제어 문자는 공백이 되어 글자가 이어 붙지 않고, 방향·숨김 글자는 지워진다
        assert_eq!(preview_line("a\x1b[2Jb"), "a [2Jb");
        assert_eq!(preview_line("ok\u{202E}gnp.sh"), "okgnp.sh");
        assert_eq!(preview_line("한글  글자"), "한글 글자");
        assert!(!preview_line("x\x07y\x00z\x7f").chars().any(char::is_control));
    }

    #[test]
    fn preview_is_cut_and_marked() {
        let long = "가".repeat(PREVIEW_CHARS + 50);
        let p = preview_line(&long);
        assert_eq!(p.chars().count(), PREVIEW_CHARS + 1);
        assert!(p.ends_with('…'));
        assert_eq!(preview_line("짧다"), "짧다");
        // 앞쪽이 모두 공백이어도 뒤의 글이 1MiB 밖이면 보이지 않을 뿐 한 줄이다
        let spaced = format!("{}끝", " ".repeat(PREVIEW_CHARS * 4 + 10));
        assert!(!preview_line(&spaced).contains('\n'));
    }

    #[test]
    fn the_item_keeps_the_original_text_and_counts() {
        let mut h = PasteHistory::new(2);
        h.record("a\x1b[201~\nb");
        let i = h.iter().next().unwrap();
        assert_eq!(
            i.text, "a\x1b[201~\nb",
            "붙이는 글은 원래 글이다. 거르기는 붙여넣기 길이 한다"
        );
        assert!(!i.preview.contains('\x1b') && !i.preview.contains('\n'));
        assert_eq!((i.lines, i.chars), (2, 9));
        assert_eq!(subtitle(2, 8), "2줄 · 8자");
        assert_eq!(subtitle(1, 8), "8자");
    }
}
