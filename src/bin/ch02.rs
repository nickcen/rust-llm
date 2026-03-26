#[path = "../util.rs"]
mod util;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;

struct SimpleTokenizer {
    str_to_int: BTreeMap<String, usize>,
    int_to_str: BTreeMap<usize, String>,
}

impl SimpleTokenizer {
    fn new(words: &[&str]) -> Self {
        let mut tokenizer = Self {
            str_to_int: BTreeMap::new(),
            int_to_str: BTreeMap::new(),
        };
        tokenizer.create_vocabulary(words);
        tokenizer
    }

    fn create_vocabulary(&mut self, words: &[&str]) {
        let sorted_unique: BTreeSet<&str> = words.iter().copied().collect();

        self.str_to_int = sorted_unique
            .into_iter()
            .enumerate()
            .map(|(idx, key)| (key.to_string(), idx))
            .collect();

        let size = self.str_to_int.len();
        self.str_to_int.insert("<|endoftext|>".to_string(), size);
        self.str_to_int.insert("<|unk|>".to_string(), size + 1);
        self.int_to_str = self.str_to_int.iter().map(|(s, i)| (*i, s.clone())).collect();
    }

    fn by_code(&self) -> Vec<(String, usize)> {
        let mut by_code: Vec<(String, usize)> =
            self.str_to_int.iter().map(|(k, v)| (k.clone(), *v)).collect();
        by_code.sort_by_key(|(_, code)| *code);
        by_code
    }

    fn encode(&self, text: &str) -> Vec<usize> {
        let preprocessed = util::split_words(text);
        let unk_id = *self
            .str_to_int
            .get("<|unk|>")
            .expect("missing <|unk|> token in vocabulary");
        preprocessed
            .into_iter()
            .map(|s| self.str_to_int.get(s).copied().unwrap_or(unk_id))
            .collect()
    }

    fn decode(&self, ids: &[usize]) -> String {
        let mut text = ids
            .iter()
            .map(|id| {
                self.int_to_str
                    .get(id)
                    .unwrap_or_else(|| panic!("id not found in vocabulary: {id}"))
                    .clone()
            })
            .collect::<Vec<_>>()
            .join(" ");

        for punct in [",", ".", "?", "!", "\"", "(", ")", "'"] {
            let with_space = format!(" {punct}");
            text = text.replace(&with_space, punct);
        }

        text
    }
}

fn main() {
    let content = fs::read_to_string("the-verdict.txt").expect("failed to read the-verdict.txt");
    let words = util::split_words(&content);
    let tokenizer = SimpleTokenizer::new(&words);
    println!("vocabulary size: {}", tokenizer.str_to_int.len());
    for (key, code) in tokenizer.str_to_int.iter().take(5) {
        println!("{key}: {code}");
    }
    println!("last 5 vocabulary items:");
    for code in (0..tokenizer.int_to_str.len()).rev().take(5) {
        if let Some(key) = tokenizer.int_to_str.get(&code) {
            println!("{key}: {code}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{SimpleTokenizer, util};

    #[test]
    fn create_vocabulary_assigns_codes_in_alphabetical_order() {
        let words = vec!["banana", "apple", "apple", "cherry"];
        let tokenizer = SimpleTokenizer::new(&words);
        let by_code = tokenizer.by_code();
        assert_eq!(tokenizer.str_to_int.get("apple"), Some(&0));
        assert_eq!(tokenizer.str_to_int.get("banana"), Some(&1));
        assert_eq!(tokenizer.str_to_int.get("cherry"), Some(&2));
        assert_eq!(tokenizer.str_to_int.get("<|endoftext|>"), Some(&3));
        assert_eq!(tokenizer.str_to_int.get("<|unk|>"), Some(&4));
        assert_eq!(
            by_code.iter().rev().take(2).cloned().collect::<Vec<_>>(),
            vec![("<|unk|>".to_string(), 4), ("<|endoftext|>".to_string(), 3)]
        );
    }

    #[test]
    fn split_words_splits_expected_tokens() {
        let text = "Hello, world! Is this -- a_test?";
        let tokens = util::split_words(text);
        assert_eq!(
            tokens,
            vec![
                "Hello", ",", "world", "!", "Is", "this", "--", "a", "_", "test", "?"
            ]
        );
    }

    #[test]
    fn tokenizer_encode_decode_matches_python_behavior() {
        let words = vec![
            "Hello", ",", "world", "!", "Is", "this", "--", "a", "_", "test", "?",
        ];
        let tokenizer = SimpleTokenizer::new(&words);

        let text = "Hello, world! Is this -- a_test?";
        let ids = tokenizer.encode(text);
        let decoded = tokenizer.decode(&ids);

        assert_eq!(decoded, "Hello, world! Is this -- a _ test?");
    }

    #[test]
    fn tokenizer_sample_sentence_roundtrip_tokens() {
        let content =
            std::fs::read_to_string("the-verdict.txt").expect("failed to read the-verdict.txt");
        let words = util::split_words(&content);
        let tokenizer = SimpleTokenizer::new(&words);

        let sample =
            "\"It's the last he painted, you know,\" Mrs. Gisburn said with pardonable pride.";
        let encoded = tokenizer.encode(sample);
        let decoded = tokenizer.decode(&encoded);

        assert_eq!(util::split_words(sample), util::split_words(&decoded));
    }

    #[test]
    fn tokenizer_encode_uses_unk_for_oov_tokens() {
        let content =
            std::fs::read_to_string("the-verdict.txt").expect("failed to read the-verdict.txt");
        let words = util::split_words(&content);
        let tokenizer = SimpleTokenizer::new(&words);

        let sample = "Hello, do you like tea?";
        let encoded = tokenizer.encode(sample);
        let unk_id = *tokenizer
            .str_to_int
            .get("<|unk|>")
            .expect("missing <|unk|> token in vocabulary");

        assert!(encoded.contains(&unk_id));
    }

    #[test]
    fn tokenizer_encode_matches_expected_ids_for_endoftext_sentence() {
        let content =
            std::fs::read_to_string("the-verdict.txt").expect("failed to read the-verdict.txt");
        let words = util::split_words(&content);
        let tokenizer = SimpleTokenizer::new(&words);

        let sample =
            "Hello, do you like tea? <|endoftext|> In the sunlit terraces of\nthe palace.";
        let encoded = tokenizer.encode(sample);

        assert_eq!(
            encoded,
            vec![1131, 5, 355, 1126, 628, 975, 10, 1130, 55, 988, 956, 984, 722, 988, 1131, 7]
        );
    }

    #[test]
    fn tokenizer_decode_matches_expected_text_for_endoftext_sentence() {
        let content =
            std::fs::read_to_string("the-verdict.txt").expect("failed to read the-verdict.txt");
        let words = util::split_words(&content);
        let tokenizer = SimpleTokenizer::new(&words);

        let sample =
            "Hello, do you like tea? <|endoftext|> In the sunlit terraces of\nthe palace.";
        let encoded = tokenizer.encode(sample);
        let decoded = tokenizer.decode(&encoded);

        assert_eq!(
            decoded,
            "<|unk|>, do you like tea? <|endoftext|> In the sunlit terraces of the <|unk|>."
        );
    }
}
