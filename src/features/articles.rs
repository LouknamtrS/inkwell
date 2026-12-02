//! Small, framework-independent article rules.
//!
//! Keeping these functions free of HTTP and database concerns makes them easy to
//! understand, reuse, and unit test with ordinary Rust tests.

use serde::Serialize;
use unicode_segmentation::UnicodeSegmentation;

use crate::models::Article;

const WORDS_PER_MINUTE: usize = 200;
const THAI_GRAPHEMES_PER_ESTIMATED_WORD: usize = 4;
const DEFAULT_EXCERPT_LENGTH: usize = 180;

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct ArticleSummary {
    pub id: i64,
    pub title: String,
    pub excerpt: String,
    pub reading_minutes: usize,
    pub status: String,
}

/// Estimate reading time for English and Thai text.
///
/// English-like tokens are counted by whitespace. Thai text has no reliable word
/// boundaries from whitespace alone, so Thai grapheme clusters are converted to
/// estimated words using a deliberately simple heuristic. This is display guidance,
/// not a linguistic tokenizer. Always returns at least one minute.
pub fn reading_time_minutes(body: &str) -> usize {
    let thai_graphemes = body
        .graphemes(true)
        .filter(|grapheme| grapheme.chars().any(is_thai_character))
        .count();
    let non_thai_words = body
        .split_whitespace()
        .filter(|token| !token.chars().any(is_thai_character))
        .count();
    let estimated_words = non_thai_words + thai_graphemes.div_ceil(THAI_GRAPHEMES_PER_ESTIMATED_WORD);

    estimated_words.div_ceil(WORDS_PER_MINUTE).max(1)
}

fn is_thai_character(character: char) -> bool {
    ('\u{0E00}'..='\u{0E7F}').contains(&character)
}

/// Create a compact, Unicode-safe excerpt from article content.
pub fn make_excerpt(body: &str, max_graphemes: usize) -> String {
    let normalized = body.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut graphemes = normalized.graphemes(true);

    let excerpt = graphemes.by_ref().take(max_graphemes).collect::<String>();
    if graphemes.next().is_some() {
        format!("{excerpt}…")
    } else {
        excerpt
    }
}

pub fn summarize(article: &Article) -> ArticleSummary {
    ArticleSummary {
        id: article.id,
        title: article.title.clone(),
        excerpt: article
            .excerpt
            .clone()
            .filter(|value| !value.trim().is_empty())
            .unwrap_or_else(|| make_excerpt(&article.body, DEFAULT_EXCERPT_LENGTH)),
        reading_minutes: reading_time_minutes(&article.body),
        status: article.status.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::{make_excerpt, reading_time_minutes};

    #[test]
    fn empty_article_still_has_one_minute_reading_time() {
        assert_eq!(reading_time_minutes("  \n  "), 1);
    }

    #[test]
    fn reading_time_rounds_up_to_the_next_minute() {
        let body = std::iter::repeat_n("word", 201).collect::<Vec<_>>().join(" ");
        assert_eq!(reading_time_minutes(&body), 2);
    }

    #[test]
    fn reading_time_estimates_thai_without_spaces() {
        let body = "ก".repeat(801);
        assert_eq!(reading_time_minutes(&body), 2);
    }

    #[test]
    fn reading_time_handles_mixed_thai_and_english() {
        let body = format!("{} {}", "ก".repeat(400), "word");
        assert_eq!(reading_time_minutes(&body), 1);
    }

    #[test]
    fn excerpt_does_not_split_user_perceived_characters() {
        assert_eq!(make_excerpt("สวัสดีชาวโลก", 5), "สวัสดีช…");
    }

    #[test]
    fn excerpt_normalizes_whitespace_and_keeps_short_text() {
        assert_eq!(make_excerpt("  Rust   is\nfun  ", 30), "Rust is fun");
    }
}
