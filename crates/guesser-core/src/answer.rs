use unicode_normalization::UnicodeNormalization;

/// Insignificant separators are removed before Unicode case and NFC normalization.
pub fn normalize_answer(value: &str) -> String {
    value
        .chars()
        .filter(|ch| !ch.is_whitespace() && !matches!(ch, '\'' | '’' | 'ʼ'))
        .flat_map(char::to_lowercase)
        .nfc()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_separators_and_composes_unicode() {
        for (canonical, variant) in [
            ("Monteleone Rocca Doria", "MonteleoneRoccaDoria"),
            ("Monteleone Rocca Doria", "Monteleone Roccadoria"),
            ("San Gavino Monreale", "SanGavinoMonreale"),
            ("Barbagia di Ollolai", "BarbagiadiOllolai"),
            ("Sant’Antioco", "SANTʼANTIOCO"),
            ("Sant'Antioco", "SantAntioco"),
            ("Luras è", "Luras\u{202f}e\u{300}"),
        ] {
            assert_eq!(normalize_answer(canonical), normalize_answer(variant));
        }
        assert_eq!(normalize_answer(" ’\t"), "");
        for (first, second) in [("Pula", "Tula"), ("Ulassai", "Ussassai"), ("è", "e")] {
            assert_ne!(normalize_answer(first), normalize_answer(second));
        }
    }
}
