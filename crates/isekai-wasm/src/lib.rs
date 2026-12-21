use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    isekai_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn playlist_summary_json(ids_csv: &str) -> String {
    isekai_core::playlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn categories_json() -> String {
    isekai_core::categories_json()
}

#[wasm_bindgen]
pub fn quiz_json(index: usize) -> String {
    isekai_core::quiz_json(index)
}

#[wasm_bindgen]
pub fn check_quiz_json(index: usize, choice: usize) -> String {
    isekai_core::check_quiz_json(index, choice)
}

#[wasm_bindgen]
pub fn viewport_tier(width: u32) -> String {
    isekai_core::viewport_tier(width).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    isekai_core::channel_meta_json()
}
