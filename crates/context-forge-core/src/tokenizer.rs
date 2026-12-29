use crate::model::TokenizerMode;

/// Fast heuristic token estimate used during directory scans and rapid previews.
/// Clearly labeled as approximate (not exact for any specific model).
pub fn estimate_tokens_heuristic(text: &str) -> usize {
    let chars = text.chars().count();
    if chars == 0 { 0 } else { chars.div_ceil(4) }
}

/// Fast heuristic from UTF-8 byte count without decoding (used on scan metadata).
pub fn estimate_tokens_from_bytes(bytes: u64) -> usize {
    if bytes == 0 {
        0
    } else {
        bytes.div_ceil(4) as usize
    }
}

/// Count tokens using the user-selected offline tokenizer mode.
/// - `Cl100kBase`: uses bundled offline `tiktoken-rs` `cl100k_base` BPE vocabulary (zero network).
/// - `O200kBase`: uses bundled offline `tiktoken-rs` `o200k_base` BPE vocabulary (zero network).
/// - `HeuristicCharsDiv4`: fast deterministic `ceil(chars / 4)` approximation.
pub fn count_tokens(text: &str, mode: TokenizerMode) -> usize {
    if text.is_empty() {
        return 0;
    }
    match mode {
        TokenizerMode::HeuristicCharsDiv4 => estimate_tokens_heuristic(text),
        TokenizerMode::Cl100kBase => {
            let bpe = tiktoken_rs::cl100k_base_singleton();
            bpe.encode_ordinary(text).len()
        }
        TokenizerMode::O200kBase => {
            let bpe = tiktoken_rs::o200k_base_singleton();
            bpe.encode_ordinary(text).len()
        }
    }
}
