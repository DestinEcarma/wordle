use std::collections::HashMap;

use eframe::egui;
use egui_toast::{Toast, ToastKind, ToastOptions, Toasts};
use game::{
    Game, GameState, Guess, LetterState,
    dictionary::{Dictionary, fmt_word},
    update_keyboard_state,
};

use crate::miscs;

#[derive(Debug)]
pub struct App {
    game: Game,
    dictionary: Dictionary,
    current_guess: String,
}

impl Default for App {
    fn default() -> Self {
        let dictionary = Dictionary::default();
        let game = Game::new(&dictionary);

        Self {
            dictionary,
            game,
            current_guess: String::with_capacity(5),
        }
    }
}

impl eframe::App for App {
    fn update(&mut self, ctx: &eframe::egui::Context, _frame: &mut eframe::Frame) {
        let mut toasts = Toasts::new()
            .anchor(egui::Align2::CENTER_TOP, (-10.0, -10.0))
            .direction(egui::Direction::TopDown);

        egui::CentralPanel::default().show(ctx, |ui| {
            ui.vertical_centered(|ui| {
                ui.heading("WORDLE");
                ui.add_space(10.0);

                for guess in self.game.guesses() {
                    self.draw_row(ui, guess);
                    ui.add_space(5.0);
                }

                let remaining_rows = Game::MAX_ATTEMPTS - self.game.guesses().len();

                for i in 0..remaining_rows {
                    self.draw_empty_row(ui, i == 0);
                    ui.add_space(5.0);
                }

                self.draw_keyboard(ui, &mut toasts);
                self.handle_inputs(ctx, &mut toasts);
            });
        });

        if self.game.state() != GameState::Playing {
            self.draw_game_over_modal(ctx);
        }

        toasts.show(ctx);
    }
}

impl App {
    pub fn reset_game(&mut self) {
        self.game = Game::new(&self.dictionary);
        self.current_guess.clear();
    }
}

impl App {
    fn handle_inputs(&mut self, ctx: &egui::Context, toasts: &mut Toasts) {
        for event in &ctx.input(|i| i.events.clone()) {
            match event {
                egui::Event::Key { key, pressed, .. } => match key {
                    egui::Key::Backspace if *pressed => self.handle_backspace(),
                    egui::Key::Enter if *pressed => self.handle_enter(toasts),
                    _ => {}
                },
                egui::Event::Text(t) => {
                    for ch in t.chars() {
                        self.handle_input_char(ch);
                    }
                }
                _ => {}
            }
        }
    }

    fn handle_input_char(&mut self, ch: char) {
        if self.current_guess.len() < 5 && ch.is_ascii_alphabetic() {
            self.current_guess.push(ch.to_ascii_uppercase());
        }
    }

    fn handle_backspace(&mut self) {
        self.current_guess.pop();
    }

    fn handle_enter(&mut self, toasts: &mut Toasts) {
        if self.current_guess.len() == 5 {
            let guess_bytes = self.current_guess.as_bytes();
            match self.game.guess(
                &[
                    guess_bytes[0],
                    guess_bytes[1],
                    guess_bytes[2],
                    guess_bytes[3],
                    guess_bytes[4],
                ],
                &self.dictionary,
            ) {
                Ok(_) => {
                    self.current_guess.clear();
                }
                Err(_err) => {
                    toasts.add(Toast {
                        text: "Not in word list".into(),
                        kind: ToastKind::Error,
                        options: ToastOptions::default()
                            .duration_in_seconds(2.0)
                            .show_progress(false),
                        ..Default::default()
                    });
                }
            }
        }
    }

    fn draw_game_over_modal(&mut self, ctx: &egui::Context) {
        egui::Area::new(egui::Id::new("dimmed"))
            .interactable(true)
            .fixed_pos(egui::Pos2::ZERO)
            .show(ctx, |ui| {
                let screen_rect = ui.ctx().content_rect();
                ui.painter()
                    .rect_filled(screen_rect, 0.0, egui::Color32::from_black_alpha(180));
            });

        egui::Area::new(egui::Id::new("result"))
            .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
            .show(ctx, |ui| {
                egui::Frame::window(ui.style())
                    .fill(miscs::EMPTY)
                    .corner_radius(10.0)
                    .inner_margin(20.0)
                    .show(ui, |ui| {
                        ui.style_mut().visuals.override_text_color = Some(egui::Color32::WHITE);
                        ui.spacing_mut().button_padding = egui::vec2(40.0, 10.0);

                        ui.vertical_centered(|ui| {
                            if self.game.state() == GameState::Won {
                                ui.heading(egui::RichText::new("GENIUS!").strong().size(20.0));
                                ui.add_space(10.0);
                                ui.label("You guessed the word!");
                            } else {
                                ui.heading(egui::RichText::new("GAME OVER").strong().size(20.0));
                                ui.add_space(10.0);
                                ui.label(
                                    egui::RichText::new(format!(
                                        "The word was: {}",
                                        fmt_word(self.game.answer())
                                    ))
                                    .size(16.0),
                                );
                            }

                            ui.add_space(20.0);

                            if ui
                                .add(
                                    egui::Button::new(
                                        egui::RichText::new("NEW GAME")
                                            .strong()
                                            .size(16.0)
                                            .color(egui::Color32::WHITE),
                                    )
                                    .corner_radius(5)
                                    .fill(miscs::CORRECT),
                                )
                                .clicked()
                            {
                                self.reset_game();
                            }
                        });
                    });
            });
    }

    fn draw_row(&self, ui: &mut egui::Ui, guess: &Guess) {
        let gap = ui.spacing().item_spacing.x;
        let total_width = (miscs::SQUARE_SIZE * 5.0) + (4.0 * gap);

        ui.allocate_ui_with_layout(
            egui::vec2(total_width, miscs::SQUARE_SIZE),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                for (i, &byte) in guess.word.iter().enumerate() {
                    let char_str = (byte as char).to_string();

                    let color = match guess.state[i] {
                        LetterState::Correct => miscs::CORRECT,
                        LetterState::Present => miscs::PRESENT,
                        LetterState::Absent => miscs::ABSENT,
                    };

                    let (rect, _response) = ui.allocate_exact_size(
                        egui::vec2(miscs::SQUARE_SIZE, miscs::SQUARE_SIZE),
                        egui::Sense::hover(),
                    );

                    ui.painter().rect_filled(rect, 0.0, color);

                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        char_str,
                        egui::FontId::proportional(miscs::SQUARE_FONT_SIZE),
                        egui::Color32::WHITE,
                    );
                }
            },
        );
    }

    fn draw_empty_row(&self, ui: &mut egui::Ui, active: bool) {
        let gap = ui.spacing().item_spacing.x;
        let total_width = (miscs::SQUARE_SIZE * 5.0) + (4.0 * gap);

        ui.allocate_ui_with_layout(
            egui::vec2(total_width, miscs::SQUARE_SIZE),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                for i in 0..5 {
                    let (rect, _response) = ui.allocate_exact_size(
                        egui::vec2(miscs::SQUARE_SIZE, miscs::SQUARE_SIZE),
                        egui::Sense::hover(),
                    );

                    let active = active && i < self.current_guess.len();

                    ui.painter().rect_stroke(
                        rect,
                        0.0,
                        egui::Stroke::new(
                            2.0,
                            if active {
                                miscs::ACTIVE_BORDER
                            } else {
                                miscs::INACTIVE_BORDER
                            },
                        ),
                        egui::StrokeKind::Inside,
                    );

                    if active {
                        ui.painter().text(
                            rect.center(),
                            egui::Align2::CENTER_CENTER,
                            self.current_guess.chars().nth(i).unwrap().to_string(),
                            egui::FontId::proportional(miscs::SQUARE_FONT_SIZE),
                            egui::Color32::WHITE,
                        );
                    }
                }
            },
        );
    }

    fn draw_keyboard(&mut self, ui: &mut egui::Ui, toasts: &mut Toasts) {
        let gap = ui.spacing().item_spacing.x;

        let mut key_colors = HashMap::new();
        update_keyboard_state(self.game.guesses(), &mut key_colors);

        self.draw_keyboard_row(ui, "QWERTYUIOP", &key_colors);
        ui.add_space(5.0);

        self.draw_keyboard_row(ui, "ASDFGHJKL", &key_colors);
        ui.add_space(5.0);

        ui.allocate_ui_with_layout(
            egui::vec2(
                (miscs::KEY_WIDTH * 7.0) + (gap * 8.0) + (miscs::SPECIAL_KEY_WIDTH * 2.0),
                miscs::SQUARE_SIZE,
            ),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                if self
                    .draw_special_key(
                        ui,
                        "ENTER",
                        egui::vec2(miscs::SPECIAL_KEY_WIDTH, miscs::SQUARE_SIZE),
                    )
                    .clicked()
                {
                    self.handle_enter(toasts);
                }

                self.draw_keyboard_row(ui, "ZXCVBNM", &key_colors);

                if self
                    .draw_special_key(
                        ui,
                        "BACK",
                        egui::vec2(miscs::SPECIAL_KEY_WIDTH, miscs::SQUARE_SIZE),
                    )
                    .clicked()
                {
                    self.handle_backspace();
                }
            },
        );
    }

    fn draw_keyboard_row(
        &mut self,
        ui: &mut egui::Ui,
        keys: &str,
        key_colors: &HashMap<u8, LetterState>,
    ) {
        let gap = ui.spacing().item_spacing.x;
        let total_width =
            (miscs::KEY_WIDTH * keys.len() as f32) + (gap * (keys.len() as f32 - 1.0));

        ui.allocate_ui_with_layout(
            egui::vec2(total_width, miscs::SQUARE_SIZE),
            egui::Layout::left_to_right(egui::Align::Min),
            |ui| {
                for ch in keys.chars() {
                    let (rect, response) = ui.allocate_exact_size(
                        egui::vec2(miscs::KEY_WIDTH, miscs::SQUARE_SIZE),
                        egui::Sense::click(),
                    );

                    ui.painter().rect_filled(
                        rect,
                        5.0,
                        match key_colors.get(&(ch as u8)) {
                            Some(LetterState::Correct) => miscs::CORRECT,
                            Some(LetterState::Present) => miscs::PRESENT,
                            Some(LetterState::Absent) => miscs::ABSENT,
                            None => miscs::PRIMARY,
                        },
                    );

                    ui.painter().text(
                        rect.center(),
                        egui::Align2::CENTER_CENTER,
                        ch.to_string(),
                        egui::FontId::proportional(miscs::SQUARE_FONT_SIZE - 10.0),
                        egui::Color32::WHITE,
                    );

                    if response.clicked() {
                        self.handle_input_char(ch);
                    }
                }
            },
        );
    }

    fn draw_special_key(
        &mut self,
        ui: &mut egui::Ui,
        text: impl ToString,
        desired_size: egui::Vec2,
    ) -> egui::Response {
        let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

        ui.painter().rect_filled(rect, 5.0, miscs::PRIMARY);
        ui.painter().text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            text,
            egui::FontId::proportional(miscs::SQUARE_FONT_SIZE - 10.0),
            egui::Color32::WHITE,
        );

        response
    }
}
