use std::{collections::HashSet, fmt};

use rand::Rng;

pub type Row<T> = [T; 5];
pub type Word = Row<u8>;

pub mod error {
    #[derive(Debug, thiserror::Error)]
    pub enum DictionaryError {
        #[error("Invalid word: {0}")]
        InvalidWord(String),
    }
}

pub struct Dictionary {
    answers: Vec<Word>,
    words: HashSet<Word>,
}

impl fmt::Debug for Dictionary {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Dictionary")
            .field(
                "answer",
                &self.answers.iter().map(fmt_word).collect::<Vec<_>>(),
            )
            .field(
                "words",
                &self.words.iter().map(fmt_word).collect::<Vec<_>>(),
            )
            .finish()
    }
}

impl Dictionary {
    pub fn new() -> Self {
        let words = include_str!("words.txt");
        let answers = include_str!("answers.txt");

        let answers = answers
            .lines()
            .filter(|line| line.len() == 5)
            .map(|line| {
                let word = line.to_ascii_uppercase();
                let bytes = word.as_bytes();
                [bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]]
            })
            .collect();

        let words = words
            .lines()
            .filter(|line| line.len() == 5)
            .map(|line| {
                let word = line.to_ascii_uppercase();
                let bytes = word.as_bytes();
                [bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]]
            })
            .collect();

        Self { answers, words }
    }

    pub fn validate(&self, word: &Word) -> bool {
        self.words.contains(word)
    }

    pub fn pick_word(&self) -> Word {
        let mut rng = rand::rng();
        let index = rng.random_range(0..self.answers.len());

        self.answers[index]
    }
}

pub fn fmt_word(word: &Word) -> String {
    std::str::from_utf8(word).unwrap_or("?????").to_string()
}
