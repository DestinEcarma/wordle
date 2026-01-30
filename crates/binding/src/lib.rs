use game::{
    Game, GameState, LetterState,
    dictionary::{Dictionary, Row, Word},
};
use pyo3::prelude::*;

#[pyclass]
pub struct WordleSession {
    game: Game,
    dictionary: Dictionary,
    candidates: Vec<Word>,
}

#[pymethods]
impl WordleSession {
    #[new]
    fn new(answers: Option<&str>, vocab_size: Option<usize>) -> Self {
        let dictionary = Dictionary::from((
            answers.unwrap_or(include_str!("../../game/src/answers.txt")),
            vocab_size.unwrap_or(usize::MAX),
        ));
        let candidates = dictionary.words().iter().copied().collect::<_>();
        let game = Game::new(&dictionary);

        WordleSession {
            game,
            dictionary,
            candidates,
        }
    }

    fn reset(&mut self) -> Vec<Vec<i32>> {
        self.game = Game::new(&self.dictionary);
        self.candidates = self.dictionary.words().iter().copied().collect::<_>();
        self.get_observation()
    }

    fn guess(&mut self, guess: &str) -> PyResult<(Vec<Vec<i32>>, f32, bool, String)> {
        let bytes = guess.as_bytes();
        if bytes.len() != 5 {
            return Err(pyo3::exceptions::PyValueError::new_err(
                "Guess must be 5 letters long",
            ));
        }
        let word = [bytes[0], bytes[1], bytes[2], bytes[3], bytes[4]];

        let prev_n = self.candidates.len().max(1);
        let prev_phi = -(prev_n as f32).ln();

        match self.game.guess(&word, &self.dictionary) {
            Ok(state) => {
                let last_guess = self.game.guesses().last().unwrap();
                let target_pattern = last_guess.state;

                self.candidates.retain(|cand| {
                    Self::feedback_pattern(cand, &last_guess.word) == target_pattern
                });

                let new_n = self.candidates.len().max(1);
                let new_phi = -(new_n as f32).ln();

                let shaping = new_phi - prev_phi;

                let mut reward = shaping;

                match state {
                    GameState::Won => reward += 1.0,
                    GameState::Lost => reward -= 1.0,
                    GameState::Playing => {}
                }

                Ok((
                    self.get_observation(),
                    reward,
                    state != GameState::Playing,
                    format!("{:?}", state),
                ))
            }
            Err(e) => Err(pyo3::exceptions::PyValueError::new_err(format!("{:?}", e))),
        }
    }

    fn get_observation(&self) -> Vec<Vec<i32>> {
        let mut board_colors = vec![-1; Game::MAX_ATTEMPTS * 5];
        let mut board_letters = vec![-1; Game::MAX_ATTEMPTS * 5];
        let mut alphabet = vec![-1; 26];

        for (i, guess) in self.game.guesses().iter().enumerate() {
            for (j, &state) in guess.state.iter().enumerate() {
                let board_idx = i * 5 + j;
                let letter_idx = (guess.word[j] - b'A') as usize;

                board_colors[board_idx] = match state {
                    LetterState::Absent => 0,
                    LetterState::Present => 1,
                    LetterState::Correct => 2,
                };
                board_letters[board_idx] = letter_idx as i32;

                alphabet[letter_idx] = match state {
                    LetterState::Absent => alphabet[letter_idx].max(0),
                    LetterState::Present => alphabet[letter_idx].max(1),
                    LetterState::Correct => 2,
                };
            }
        }

        vec![board_colors, board_letters, alphabet]
    }
}

impl WordleSession {
    fn feedback_pattern(answer: &[u8; 5], guess: &[u8; 5]) -> Row<LetterState> {
        let mut out = [LetterState::Absent; 5];
        let mut used = [false; 5];

        for i in 0..5 {
            if guess[i] == answer[i] {
                out[i] = LetterState::Correct;
                used[i] = true;
            }
        }

        for i in 0..5 {
            if out[i] == LetterState::Correct {
                continue;
            }
            for j in 0..5 {
                if !used[j] && guess[i] == answer[j] {
                    out[i] = LetterState::Present;
                    used[j] = true;
                    break;
                }
            }
        }

        out
    }
}

#[pymodule]
fn wordle_py(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_class::<WordleSession>()?;
    Ok(())
}
