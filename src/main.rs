mod util;

use std::fs;

fn main() {
    let content = fs::read_to_string("the-verdict.txt").expect("failed to read the-verdict.txt");
    let words = util::split_words(&content);

    for word in words.iter().take(20) {
        println!("{word}");
    }
}
