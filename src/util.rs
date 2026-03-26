pub fn split_words(input: &str) -> Vec<&str> {
    let mut tokens = Vec::new();
    let mut word_start: Option<usize> = None;
    let mut chars = input.char_indices().peekable();

    while let Some((idx, ch)) = chars.next() {
        if ch.is_whitespace() {
            if let Some(start) = word_start.take() {
                tokens.push(&input[start..idx]);
            }
            continue;
        }

        if ch == '-' && chars.peek().is_some_and(|(_, next)| *next == '-') {
            if let Some(start) = word_start.take() {
                tokens.push(&input[start..idx]);
            }
            if let Some((next_idx, next_ch)) = chars.next() {
                let end = next_idx + next_ch.len_utf8();
                tokens.push(&input[idx..end]);
            }
            continue;
        }

        if is_python_split_punctuation(ch) {
            if let Some(start) = word_start.take() {
                tokens.push(&input[start..idx]);
            }
            let end = idx + ch.len_utf8();
            tokens.push(&input[idx..end]);
            continue;
        }

        if is_cjk_character(ch) || is_cjk_punctuation(ch) {
            if let Some(start) = word_start.take() {
                tokens.push(&input[start..idx]);
            }
            let end = idx + ch.len_utf8();
            tokens.push(&input[idx..end]);
            continue;
        }

        if word_start.is_none() {
            word_start = Some(idx);
        }
    }

    if let Some(start) = word_start {
        tokens.push(&input[start..]);
    }

    tokens
}

fn is_python_split_punctuation(c: char) -> bool {
    matches!(c, ',' | '.' | ':' | ';' | '?' | '_' | '!' | '"' | '(' | ')' | '\'')
}

fn is_cjk_character(c: char) -> bool {
    matches!(
        c as u32,
        0x3400..=0x4DBF // CJK Unified Ideographs Extension A
            | 0x4E00..=0x9FFF // CJK Unified Ideographs
            | 0xF900..=0xFAFF // CJK Compatibility Ideographs
    )
}

fn is_cjk_punctuation(c: char) -> bool {
    matches!(
        c,
        '，'
            | '。'
            | '！'
            | '？'
            | '；'
            | '：'
            | '、'
            | '（'
            | '）'
            | '【'
            | '】'
            | '《'
            | '》'
            | '「'
            | '」'
            | '『'
            | '』'
            | '“'
            | '”'
            | '‘'
            | '’'
            | '—'
            | '…'
    )
}

#[cfg(test)]
mod tests {
    use super::split_words;

    #[test]
    fn split_by_python_regex_punctuation() {
        let input = "Hello, world! Rust-lang is great.";
        let words = split_words(input);
        assert_eq!(
            words,
            vec!["Hello", ",", "world", "!", "Rust-lang", "is", "great", "."]
        );
    }

    #[test]
    fn split_chinese_chars_and_punctuation() {
        let input = "你好，世界！Rust 很棒。";
        let words = split_words(input);
        assert_eq!(
            words,
            vec!["你", "好", "，", "世", "界", "！", "Rust", "很", "棒", "。"]
        );
    }

    #[test]
    fn skip_empty_segments_for_consecutive_delimiters() {
        let input = "a,,  b...c";
        let words = split_words(input);
        assert_eq!(words, vec!["a", ",", ",", "b", ".", ".", ".", "c"]);
    }

    #[test]
    fn empty_input_returns_empty_vec() {
        let words = split_words("");
        assert!(words.is_empty());
    }

    #[test]
    fn split_mixed_ascii_and_chinese_chars() {
        let input = "Rust语言 model测试";
        let words = split_words(input);
        assert_eq!(words, vec!["Rust", "语", "言", "model", "测", "试"]);
    }

    #[test]
    fn keep_double_hyphen_as_single_symbol() {
        let input = "hello--world --- ok";
        let words = split_words(input);
        assert_eq!(words, vec!["hello", "--", "world", "--", "-", "ok"]);
    }
}
