//! A card folder without a `style.toml` that holds only the `glyphs` folder is drawn before
//! its style exists, so the build stays silent about it. Any other folder without a
//! `style.toml` still warns.

pub(crate) const GLYPHS: &str = "glyphs";

pub(crate) fn holds_only_glyphs(entries: &[(String, bool)]) -> bool {
    matches!(entries, [(name, true)] if name == GLYPHS)
}

#[cfg(test)]
mod tests {
    use super::holds_only_glyphs;

    fn entries(items: &[(&str, bool)]) -> Vec<(String, bool)> {
        items
            .iter()
            .map(|(name, is_dir)| ((*name).to_owned(), *is_dir))
            .collect()
    }

    #[test]
    fn a_folder_with_only_glyphs_is_silent() {
        assert!(holds_only_glyphs(&entries(&[("glyphs", true)])));
    }

    #[test]
    fn a_folder_with_glyphs_and_anything_else_warns() {
        assert!(!holds_only_glyphs(&entries(&[
            ("glyphs", true),
            ("notes.txt", false),
        ])));
        assert!(!holds_only_glyphs(&entries(&[
            ("other", true),
            ("glyphs", true),
        ])));
    }

    #[test]
    fn an_empty_folder_warns() {
        assert!(!holds_only_glyphs(&entries(&[])));
    }

    #[test]
    fn a_glyphs_file_is_not_a_drawn_folder() {
        assert!(!holds_only_glyphs(&entries(&[("glyphs", false)])));
    }
}
