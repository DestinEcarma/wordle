use eframe::egui::Color32;

pub const CORRECT: Color32 = Color32::from_rgb(76, 132, 80);
pub const PRESENT: Color32 = Color32::from_rgb(169, 154, 68);
pub const ABSENT: Color32 = Color32::from_rgb(61, 67, 72);
pub const EMPTY: Color32 = Color32::from_rgb(18, 21, 26);
pub const ACTIVE_BORDER: Color32 = Color32::from_rgb(84, 91, 95);
pub const INACTIVE_BORDER: Color32 = Color32::from_rgb(56, 60, 66);
pub const PRIMARY: Color32 = Color32::from_rgb(120, 129, 133);

pub const SQUARE_SIZE: f32 = 50.0;
pub const SQUARE_FONT_SIZE: f32 = 30.0;
pub const KEY_WIDTH: f32 = SQUARE_SIZE - 10.0;
pub const SPECIAL_KEY_WIDTH: f32 = SQUARE_SIZE * 1.5;
