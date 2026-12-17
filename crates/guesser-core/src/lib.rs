#![forbid(unsafe_code)]

/// Returns the Unicode scalar count of the trimmed M0 fixture input.
pub fn fixture_character_count(input: &str) -> usize {
    input.trim().chars().count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_whitespace_and_counts_unicode_scalars() {
        assert_eq!(fixture_character_count("  à b\n"), 3);
    }

    #[test]
    fn empty_or_whitespace_only_input_counts_as_zero() {
        assert_eq!(fixture_character_count(""), 0);
        assert_eq!(fixture_character_count(" \t\n"), 0);
    }
}

pub mod adjacency;
pub mod backup;
pub mod borders;
pub mod classic;
pub mod geography;
pub mod historical;
pub mod learning;
pub mod play;
pub mod progress;
pub mod subregions;
