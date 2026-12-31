//! Local code-level `cdst` transformations that `cgs-tone` does not perform.
//!
//! `cdst` parsing, example overrides, and `cdsq/checks/tone.toml` code checks live in
//! `cgs-tone`. Because `cgs-tone` checks and prompts text rather than rewriting inputs or titles,
//! `cgsj` keeps only deterministic `prefer-words` replacement and `heading-case` casing here.

use cgs_tone::{HeadingCase, WordSwap};

/// Applies case-insensitive whole-word `prefer-words` swaps to generated text, skipping tokens
/// already equal to `prefer`.
pub fn apply_prefer_words(text: &str, swaps: &[WordSwap]) -> String {
    let mut out = text.to_owned();
    for swap in swaps {
        if swap.avoid.is_empty() || swap.avoid == swap.prefer {
            continue;
        }
        out = replace_whole_word_ci(&out, &swap.avoid, &swap.prefer);
    }
    out
}

fn replace_whole_word_ci(text: &str, needle: &str, replacement: &str) -> String {
    let needle_lower: Vec<char> = needle.chars().flat_map(char::to_lowercase).collect();
    if needle_lower.is_empty() {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let mut idx = 0usize;

    while idx < chars.len() {
        let (byte_start, ch) = chars[idx];
        let prev_is_word = idx > 0 && is_word_char(chars[idx - 1].1);
        if !prev_is_word && let Some(end_idx) = match_ci_at(&chars, idx, &needle_lower) {
            let next_is_word = end_idx < chars.len() && is_word_char(chars[end_idx].1);
            if !next_is_word {
                let byte_end = if end_idx < chars.len() {
                    chars[end_idx].0
                } else {
                    text.len()
                };
                let matched = &text[byte_start..byte_end];
                if matched == replacement {
                    out.push_str(matched);
                } else {
                    out.push_str(replacement);
                }
                idx = end_idx;
                continue;
            }
        }
        out.push(ch);
        idx += 1;
    }
    out
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn match_ci_at(chars: &[(usize, char)], start: usize, needle_lower: &[char]) -> Option<usize> {
    let mut pos = start;
    let mut n_idx = 0usize;
    while n_idx < needle_lower.len() {
        let (_, ch) = *chars.get(pos)?;
        for lc in ch.to_lowercase() {
            if needle_lower.get(n_idx) != Some(&lc) {
                return None;
            }
            n_idx += 1;
        }
        pos += 1;
    }
    Some(pos)
}

const AP_MINOR_WORDS: [&str; 20] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "in", "nor", "of", "on", "or", "per", "so",
    "the", "to", "up", "via", "yet",
];

const CHICAGO_MINOR_WORDS: [&str; 28] = [
    "a", "an", "and", "as", "at", "but", "by", "for", "from", "in", "into", "near", "nor", "of",
    "off", "on", "onto", "or", "over", "per", "so", "the", "through", "to", "under", "up", "upon",
    "with",
];

/// Formats a heading string according to `cdst.heading-case`, matching `cgs-tone`'s rules.
pub fn format_heading(text: &str, heading_case: &HeadingCase) -> String {
    let raw_tokens: Vec<&str> = text.split_whitespace().collect();
    if raw_tokens.is_empty() {
        return text.to_owned();
    }
    let has_alpha = text.chars().any(char::is_alphabetic);
    let all_caps = has_alpha
        && !text.chars().any(char::is_lowercase)
        && raw_tokens
            .iter()
            .any(|t| t.chars().filter(|c| c.is_alphabetic()).count() >= 2);

    // Track alphabetic words and post-separator edges (`:`, `—`, `–`) like `cgs-tone`.
    let mut alpha_indices: Vec<(usize, bool)> = Vec::new();
    let mut next_edge = false;
    for (i, &tok) in raw_tokens.iter().enumerate() {
        let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric());
        let ends_sep = tok.trim_end().ends_with([':', '—', '–']);
        if trimmed.chars().any(char::is_alphabetic) {
            alpha_indices.push((i, next_edge));
            next_edge = ends_sep;
        } else if tok.contains([':', '—', '–']) {
            next_edge = true;
        }
    }
    let total_alpha = alpha_indices.len();
    let mut edge_by_tok = vec![None; raw_tokens.len()];
    for (alpha_pos, &(tok_idx, after_sep)) in alpha_indices.iter().enumerate() {
        let is_edge = alpha_pos == 0 || alpha_pos + 1 == total_alpha || after_sep;
        edge_by_tok[tok_idx] = Some((alpha_pos, is_edge));
    }

    match heading_case {
        HeadingCase::Upper => text.to_uppercase(),
        HeadingCase::Sentence => raw_tokens
            .iter()
            .enumerate()
            .map(|(idx, &tok)| {
                let Some((alpha_pos, _)) = edge_by_tok[idx] else {
                    return tok.to_owned();
                };
                if alpha_pos == 0 {
                    if all_caps {
                        capitalize_first_alpha(&tok.to_lowercase())
                    } else {
                        capitalize_first_alpha(tok)
                    }
                } else if all_caps {
                    tok.to_lowercase()
                } else {
                    let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric());
                    let low = trimmed.to_ascii_lowercase();
                    if starts_upper(trimmed) && CHICAGO_MINOR_WORDS.contains(&low.as_str()) {
                        tok.to_lowercase()
                    } else {
                        tok.to_owned()
                    }
                }
            })
            .collect::<Vec<_>>()
            .join(" "),
        HeadingCase::TitleAp | HeadingCase::TitleChicago => {
            let is_ap = matches!(heading_case, HeadingCase::TitleAp);
            let minor: &[&str] = if is_ap {
                &AP_MINOR_WORDS
            } else {
                &CHICAGO_MINOR_WORDS
            };
            raw_tokens
                .iter()
                .enumerate()
                .map(|(idx, &tok)| {
                    let Some((_, is_edge)) = edge_by_tok[idx] else {
                        return tok.to_owned();
                    };
                    let trimmed = tok.trim_matches(|c: char| !c.is_alphanumeric());
                    let low = trimmed.to_ascii_lowercase();
                    let is_minor =
                        !is_edge && minor.contains(&low.as_str()) && (!is_ap || trimmed.len() < 4);
                    if is_minor {
                        tok.to_lowercase()
                    } else if all_caps {
                        capitalize_first_alpha(&tok.to_lowercase())
                    } else {
                        capitalize_first_alpha(tok)
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        }
        _ => text.to_owned(),
    }
}

fn starts_upper(word: &str) -> bool {
    word.chars()
        .find(|c| c.is_alphabetic())
        .is_some_and(char::is_uppercase)
}

fn capitalize_first_alpha(word: &str) -> String {
    let mut out = String::with_capacity(word.len());
    let mut done = false;
    for ch in word.chars() {
        if !done && ch.is_alphabetic() {
            for up in ch.to_uppercase() {
                out.push(up);
            }
            done = true;
        } else {
            out.push(ch);
        }
    }
    out
}
