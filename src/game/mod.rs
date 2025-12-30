use crate::game::dictionary::error::DictionaryError;
use crate::game::dictionary::{Dictionary, Word, fmt_word};
use std::collections::HashMap;
use std::fmt;

pub mod dictionary;

pub type Row<T> = [T; 5];

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum LetterState {
    Correct,
    Present,
    #[default]
    Absent,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum GameState {
    #[default]
    Playing,
    Won,
    Lost,
}

#[derive(Debug)]
pub struct Guess {
    pub word: Word,
    pub state: Row<LetterState>,
}

pub struct Game {
    answer: Word,
    state: GameState,
    guesses: Vec<Guess>,
}

impl fmt::Debug for Game {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Game")
            .field("guesses", &self.guesses)
            .field("answer", &fmt_word(&self.answer))
            .finish()
    }
}

impl Game {
    pub const MAX_ATTEMPTS: usize = 6;

    pub fn new(dictionary: &Dictionary) -> Self {
        Self {
            guesses: Vec::with_capacity(Self::MAX_ATTEMPTS),
            answer: dictionary.pick_word(),
            state: GameState::default(),
        }
    }

    pub fn answer(&self) -> &Word {
        &self.answer
    }

    pub fn state(&self) -> GameState {
        self.state
    }

    pub fn guesses(&self) -> &[Guess] {
        &self.guesses
    }

    pub fn guess(
        &mut self,
        guess: &Word,
        dictionary: &Dictionary,
    ) -> Result<GameState, DictionaryError> {
        if self.state != GameState::Playing {
            return Ok(self.state);
        }

        if !dictionary.validate(guess) {
            return Err(DictionaryError::InvalidWord(fmt_word(guess)));
        }

        let feedback = self.calculate_feedback(guess);

        self.guesses.push(Guess {
            word: *guess,
            state: feedback,
        });

        if guess == &self.answer {
            self.state = GameState::Won;
        } else if self.guesses.len() >= Self::MAX_ATTEMPTS {
            self.state = GameState::Lost;
        }

        Ok(self.state)
    }
}

impl Game {
    fn calculate_feedback(&self, guess: &Word) -> Row<LetterState> {
        let mut leftovers = [0u8; 256];

        guess
            .iter()
            .zip(&self.answer)
            .filter(|&(&a, &b)| a != b)
            .for_each(|(_, &a)| leftovers[a as usize] += 1);

        let mut result = Row::<LetterState>::default();

        for (i, (&a, &b)) in guess.iter().zip(&self.answer).enumerate() {
            if a == b {
                result[i] = LetterState::Correct;
            } else if leftovers[a as usize] > 0 {
                leftovers[a as usize] -= 1;
                result[i] = LetterState::Present;
            }
        }

        result
    }
}

pub fn update_keyboard_state(guesses: &[Guess], keyboard: &mut HashMap<u8, LetterState>) {
    for guess in guesses {
        for (i, &byte) in guess.word.iter().enumerate() {
            let state = guess.state[i];
            keyboard
                .entry(byte)
                .and_modify(|current| {
                    if state == LetterState::Correct {
                        *current = LetterState::Correct;
                    } else if state == LetterState::Present && *current == LetterState::Absent {
                        *current = LetterState::Present;
                    }
                })
                .or_insert(state);
        }
    }
}
