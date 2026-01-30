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

impl Default for Dictionary {
    fn default() -> Self {
        Self::from(include_str!("answers.txt"))
    }
}

impl From<&str> for Dictionary {
    fn from(value: &str) -> Self {
        Self::from((value, usize::MAX))
    }
}

impl From<(&str, usize)> for Dictionary {
    fn from(value: (&str, usize)) -> Self {
        let words = include_str!("words.txt");

        let answers = value
            .0
            .lines()
            .filter(|line| line.len() == 5)
            .take(value.1)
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
}

impl Dictionary {
    pub fn words(&self) -> &HashSet<Word> {
        &self.words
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
