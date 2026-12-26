use leptos::wasm_bindgen::prelude::*;

/// Lightweight client-side fuzzy scorer compiled to WebAssembly.
/// Returns `Some(score)` when `query` fuzzy-matches `target`, where higher is better.
#[wasm_bindgen]
pub fn fuzzy_match_score(query: &str, target: &str) -> Option<i32> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Some(0);
    }
    let t = target.to_lowercase();

    // Fast path: exact substring match gets highest priority
    if let Some(idx) = t.find(&q) {
        let bonus = if idx == 0 { 120 } else { 80 };
        return Some(bonus + (q.len() as i32 * 4));
    }

    // Token-based partial match (e.g. "dec 2023", "cs algo")
    let tokens: Vec<&str> = q.split_whitespace().collect();
    if tokens.len() > 1 && tokens.iter().all(|tok| t.contains(tok)) {
        return Some(75 + (q.len() as i32 * 2));
    }

    // Subsequence fuzzy match (e.g. "toc" -> "Theory of Computation", "algo" -> "Algorithms")
    let mut q_chars = q.chars().filter(|c| !c.is_whitespace());
    let mut current = q_chars.next()?;
    let mut score = 0_i32;
    let mut consecutive = 0_i32;

    for tc in t.chars() {
        if tc == current {
            consecutive += 1;
            score += 5 + consecutive * 3;
            match q_chars.next() {
                Some(next_c) => current = next_c,
                None => return Some(score),
            }
        } else {
            consecutive = 0;
        }
    }

    None
}

/// Splits `text` into `(segment, is_highlighted)` pairs for matching query tokens.
pub fn highlight_segments(text: &str, query: &str) -> Vec<(String, bool)> {
    let q = query.trim();
    if q.is_empty() {
        return vec![(text.to_string(), false)];
    }

    let lower_text = text.to_lowercase();
    let lower_q = q.to_lowercase();

    if let Some(pos) = lower_text.find(&lower_q) {
        let end = pos + lower_q.len();
        if end <= text.len() && text.is_char_boundary(pos) && text.is_char_boundary(end) {
            let mut out = Vec::new();
            if pos > 0 {
                out.push((text[..pos].to_string(), false));
            }
            out.push((text[pos..end].to_string(), true));
            if end < text.len() {
                out.push((text[end..].to_string(), false));
            }
            return out;
        }
    }

    // Fallback: highlight first matching whitespace token
    for tok in lower_q.split_whitespace() {
        if tok.len() >= 2 {
            if let Some(pos) = lower_text.find(tok) {
                let end = pos + tok.len();
                if end <= text.len() && text.is_char_boundary(pos) && text.is_char_boundary(end) {
                    let mut out = Vec::new();
                    if pos > 0 {
                        out.push((text[..pos].to_string(), false));
                    }
                    out.push((text[pos..end].to_string(), true));
                    if end < text.len() {
                        out.push((text[end..].to_string(), false));
                    }
                    return out;
                }
            }
        }
    }

    vec![(text.to_string(), false)]
}
