//! # Abbreviation expansion
//!
//! Abbreviations are short strings that expand into longer strings when triggered.
//! Similar to Fish shell's `abbr` feature, abbreviations expand when you press
//! space or enter, allowing you to save typing while keeping your command history clean.
//!
//! ## Example
//!
//! ```rust
//! use reedline::{Reedline, DefaultAbbreviationExpander, AbbreviationExpander};
//!
//! let mut abbr = DefaultAbbreviationExpander::default();
//! abbr.add("gco".to_string(), "git checkout".to_string());
//! abbr.add("gst".to_string(), "git status".to_string());
//! abbr.add("ll".to_string(), "ls -la".to_string());
//!
//! let line_editor = Reedline::create()
//!     .with_abbreviation_expander(Box::new(abbr));
//! ```

use std::collections::HashMap;

/// Trait for abbreviation expansion
///
/// Implement this trait to provide custom abbreviation expansion logic.
/// The expander checks if the current word should be expanded and returns
/// the replacement text if applicable.
pub trait AbbreviationExpander: Send {
    /// Expand abbreviations in the given line at the specified position
    ///
    /// This method is called when a trigger event occurs (like pressing Enter or Space).
    /// It should check if the word at or before the cursor position is an abbreviation
    /// and return the expanded text if it is.
    ///
    /// # Arguments
    ///
    /// * `line` - The current input line
    /// * `pos` - The cursor position in the line
    ///
    /// # Returns
    ///
    /// * `Some(Expansion)` - If an abbreviation was found and should be expanded
    /// * `None` - If no expansion is needed
    fn expand(&self, line: &str, pos: usize) -> Option<Expansion>;

    /// Add an abbreviation
    ///
    /// # Arguments
    ///
    /// * `abbr` - The abbreviation to match
    /// * `expansion` - The text to expand to
    fn add(&mut self, abbr: String, expansion: String);

    /// Remove an abbreviation
    ///
    /// # Arguments
    ///
    /// * `abbr` - The abbreviation to remove
    ///
    /// # Returns
    ///
    /// * `true` if the abbreviation was removed
    /// * `false` if it didn't exist
    fn remove(&mut self, abbr: &str) -> bool;

    /// Clear all abbreviations
    fn clear(&mut self);

    /// List all abbreviations
    fn list(&self) -> Vec<(String, String)>;
}

/// Represents an abbreviation expansion result
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    /// The starting position of the text to replace
    pub start: usize,
    /// The ending position of the text to replace
    pub end: usize,
    /// The replacement text
    pub replacement: String,
}

/// Default implementation of abbreviation expander
///
/// This expander uses a simple HashMap to store abbreviations and expands
/// them when they appear as complete words (bounded by whitespace or line boundaries).
#[derive(Debug, Clone, Default)]
pub struct DefaultAbbreviationExpander {
    abbreviations: HashMap<String, String>,
}

impl DefaultAbbreviationExpander {
    /// Create a new empty abbreviation expander
    pub fn new() -> Self {
        Self {
            abbreviations: HashMap::new(),
        }
    }

    /// Create an expander with predefined abbreviations
    pub fn with_abbreviations(abbreviations: HashMap<String, String>) -> Self {
        Self { abbreviations }
    }

    /// Find the word at or before the cursor position
    fn find_word_at_pos<'a>(&self, line: &'a str, pos: usize) -> Option<(usize, usize, &'a str)> {
        if line.is_empty() || pos == 0 {
            return None;
        }

        // Adjust position if it's beyond the line length
        let pos = pos.min(line.len());

        // Find word boundaries
        let before = &line[..pos];

        // Find the start of the current word (last space before pos, or 0)
        let start = before
            .rfind(|c: char| c.is_whitespace())
            .map(|i| i + 1)
            .unwrap_or(0);

        // Find the end of the current word (first space after start, or end of string)
        let end = line[pos..]
            .find(|c: char| c.is_whitespace())
            .map(|i| pos + i)
            .unwrap_or(line.len());

        // Only expand if cursor is at the end of the word
        if pos < end {
            return None;
        }

        let word = &line[start..end];

        if word.is_empty() {
            None
        } else {
            Some((start, end, word))
        }
    }
}

impl AbbreviationExpander for DefaultAbbreviationExpander {
    fn expand(&self, line: &str, pos: usize) -> Option<Expansion> {
        // Find the word at the cursor position
        let (start, end, word) = self.find_word_at_pos(line, pos)?;

        // Check if it's an abbreviation
        if let Some(expansion) = self.abbreviations.get(word) {
            Some(Expansion {
                start,
                end,
                replacement: expansion.clone(),
            })
        } else {
            None
        }
    }

    fn add(&mut self, abbr: String, expansion: String) {
        self.abbreviations.insert(abbr, expansion);
    }

    fn remove(&mut self, abbr: &str) -> bool {
        self.abbreviations.remove(abbr).is_some()
    }

    fn clear(&mut self) {
        self.abbreviations.clear();
    }

    fn list(&self) -> Vec<(String, String)> {
        self.abbreviations
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_expansion() {
        let mut expander = DefaultAbbreviationExpander::new();
        expander.add("gco".to_string(), "git checkout".to_string());

        // Test expansion at end of line
        let result = expander.expand("gco", 3);
        assert_eq!(
            result,
            Some(Expansion {
                start: 0,
                end: 3,
                replacement: "git checkout".to_string(),
            })
        );
    }

    #[test]
    fn test_expansion_with_preceding_text() {
        let mut expander = DefaultAbbreviationExpander::new();
        expander.add("gco".to_string(), "git checkout".to_string());

        let result = expander.expand("echo test && gco", 16);
        assert_eq!(
            result,
            Some(Expansion {
                start: 13,
                end: 16,
                replacement: "git checkout".to_string(),
            })
        );
    }

    #[test]
    fn test_no_expansion_in_middle_of_word() {
        let mut expander = DefaultAbbreviationExpander::new();
        expander.add("gco".to_string(), "git checkout".to_string());

        // Cursor in the middle of "gco"
        let result = expander.expand("gco_branch", 3);
        assert_eq!(result, None);
    }

    #[test]
    fn test_no_expansion_for_unknown_abbr() {
        let expander = DefaultAbbreviationExpander::new();

        let result = expander.expand("unknown", 7);
        assert_eq!(result, None);
    }

    #[test]
    fn test_add_and_remove() {
        let mut expander = DefaultAbbreviationExpander::new();

        expander.add("gst".to_string(), "git status".to_string());
        assert!(expander.expand("gst", 3).is_some());

        assert!(expander.remove("gst"));
        assert!(expander.expand("gst", 3).is_none());

        assert!(!expander.remove("nonexistent"));
    }

    #[test]
    fn test_clear() {
        let mut expander = DefaultAbbreviationExpander::new();
        expander.add("gco".to_string(), "git checkout".to_string());
        expander.add("gst".to_string(), "git status".to_string());

        expander.clear();
        assert!(expander.expand("gco", 3).is_none());
        assert!(expander.expand("gst", 3).is_none());
    }

    #[test]
    fn test_list() {
        let mut expander = DefaultAbbreviationExpander::new();
        expander.add("gco".to_string(), "git checkout".to_string());
        expander.add("gst".to_string(), "git status".to_string());

        let list = expander.list();
        assert_eq!(list.len(), 2);
        assert!(list.contains(&("gco".to_string(), "git checkout".to_string())));
        assert!(list.contains(&("gst".to_string(), "git status".to_string())));
    }
}
