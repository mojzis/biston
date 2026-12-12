use std::path::Path;

use crate::config::SuppressConfig;
use crate::discovery::matches_any_glob;

/// Tracks how many functions/files were suppressed and why.
#[derive(Debug, Default, Clone)]
pub struct SuppressionStats {
    /// Files suppressed by config glob patterns.
    pub config_files: usize,
    /// Files suppressed by `# biston: ignore-file` comment.
    pub file_comments: usize,
    /// Individual functions suppressed by `# biston: ignore` comment.
    pub inline_functions: usize,
    /// Functions suppressed by `[suppress] functions` name patterns.
    pub config_functions: usize,
}

/// One-line footer shown at the foot of any report that surfaces clones.
///
/// This is the only breadcrumb from a failed gate to the instructions, so it is
/// printed whenever `text` output reports something, TTY or not — aggregators and
/// commit hooks capture stdout, and a footer that only appears on a terminal
/// would be missing from every place it is actually needed. Returned without a
/// trailing newline so each formatter controls its own spacing.
pub fn suppression_hint() -> &'static str {
    "Findings are not verdicts. Run `biston guide triage` for the remedy ladder, \
     including when `# biston: ignore -- <reason>` is the right answer."
}

/// Returns true if the file matches any suppress glob pattern in the config.
pub fn file_suppressed_by_config(path: &Path, root: &Path, config: &SuppressConfig) -> bool {
    matches_any_glob(path, root, &config.files)
}

/// Returns true if the function's bare name matches any `[suppress] functions` pattern.
pub fn function_suppressed_by_config(name: &str, config: &SuppressConfig) -> bool {
    config.functions.iter().any(|pattern| glob_match::glob_match(pattern, name))
}

/// Returns true if the first 5 lines of `source` contain `# biston: ignore-file`.
pub fn file_has_ignore_file_comment(source: &[u8]) -> bool {
    let text = String::from_utf8_lossy(source);
    text.split('\n').take(5).any(|line| line.contains("# biston: ignore-file"))
}

/// Returns true if the function body contains `# biston: ignore` (but NOT `# biston: ignore-file`)
/// or if the line immediately preceding the function's start byte contains `# biston: ignore`.
pub fn function_has_ignore_comment(
    source_text: &str,
    full_source: &[u8],
    fn_start_byte: usize,
) -> bool {
    // Check function body for `# biston: ignore` but not `# biston: ignore-file`
    if has_ignore_not_ignore_file(source_text) {
        return true;
    }

    // Check the preceding line in the full source
    if fn_start_byte > 0 {
        let before = &full_source[..fn_start_byte];
        let before_text = String::from_utf8_lossy(before);
        if let Some(prev_line) = before_text.trim_end_matches('\n').rsplit('\n').next() {
            if has_ignore_not_ignore_file(prev_line) {
                return true;
            }
        }
    }

    false
}

/// Check if any line in `text` starts (ignoring leading whitespace) with `# biston: ignore`
/// but NOT `# biston: ignore-file`.
fn has_ignore_not_ignore_file(text: &str) -> bool {
    text.lines().any(|line| {
        let trimmed = line.trim_start();
        trimmed.starts_with("# biston: ignore") && !trimmed.starts_with("# biston: ignore-file")
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    // --- suppression_hint ---

    #[test]
    fn hint_points_at_the_triage_guide() {
        let hint = suppression_hint();
        assert!(
            hint.contains("biston guide triage"),
            "the footer is the only path from a failed gate to the guide",
        );
        assert!(hint.contains("# biston: ignore"), "hint should still show the inline comment");
        assert!(!hint.contains('\n'), "hint is a single line; callers add the newline");
        assert!(hint.is_ascii(), "the footer is piped and captured, so it stays ASCII");
    }

    // --- file_suppressed_by_config ---

    #[test]
    fn config_glob_matches_file() {
        let config =
            SuppressConfig { files: vec!["generated/**".to_owned()], ..SuppressConfig::default() };
        let root = PathBuf::from("/project");
        let path = PathBuf::from("/project/generated/models.py");
        assert!(file_suppressed_by_config(&path, &root, &config));
    }

    #[test]
    fn config_glob_does_not_match_unrelated_file() {
        let config =
            SuppressConfig { files: vec!["generated/**".to_owned()], ..SuppressConfig::default() };
        let root = PathBuf::from("/project");
        let path = PathBuf::from("/project/src/main.py");
        assert!(!file_suppressed_by_config(&path, &root, &config));
    }

    // --- function_suppressed_by_config ---

    fn config_with_functions(patterns: &[&str]) -> SuppressConfig {
        SuppressConfig {
            functions: patterns.iter().map(|&p| p.to_owned()).collect(),
            ..SuppressConfig::default()
        }
    }

    #[test]
    fn config_function_name_matches_exactly() {
        let config = config_with_functions(&["__init__"]);
        assert!(function_suppressed_by_config("__init__", &config));
        assert!(
            !function_suppressed_by_config("__init_subclass__", &config),
            "a plain name is not a prefix",
        );
    }

    #[test]
    fn config_function_name_accepts_globs() {
        let config = config_with_functions(&["test_*"]);
        assert!(function_suppressed_by_config("test_parses_header", &config));
        assert!(!function_suppressed_by_config("parse_header", &config));
    }

    #[test]
    fn config_empty_function_patterns_match_nothing() {
        assert!(!function_suppressed_by_config("__init__", &SuppressConfig::default()));
    }

    #[test]
    fn config_empty_patterns_matches_nothing() {
        let config = SuppressConfig::default();
        let root = PathBuf::from("/project");
        let path = PathBuf::from("/project/anything.py");
        assert!(!file_suppressed_by_config(&path, &root, &config));
    }

    // --- file_has_ignore_file_comment ---

    #[test]
    fn ignore_file_on_first_line() {
        let source = b"# biston: ignore-file\ndef foo():\n    pass\n";
        assert!(file_has_ignore_file_comment(source));
    }

    #[test]
    fn ignore_file_on_fifth_line() {
        let source = b"# comment\n# comment\n# comment\n# comment\n# biston: ignore-file\ndef foo():\n    pass\n";
        assert!(file_has_ignore_file_comment(source));
    }

    #[test]
    fn ignore_file_on_sixth_line_not_detected() {
        let source = b"#\n#\n#\n#\n#\n# biston: ignore-file\ndef foo():\n    pass\n";
        assert!(!file_has_ignore_file_comment(source));
    }

    #[test]
    fn no_ignore_file_comment() {
        let source = b"def foo():\n    pass\n";
        assert!(!file_has_ignore_file_comment(source));
    }

    #[test]
    fn plain_ignore_not_treated_as_ignore_file() {
        let source = b"# biston: ignore\ndef foo():\n    pass\n";
        assert!(!file_has_ignore_file_comment(source));
    }

    #[test]
    fn ignore_file_tolerates_a_trailing_reason() {
        let source = b"# biston: ignore-file -- generated by protoc\ndef foo():\n    pass\n";
        assert!(
            file_has_ignore_file_comment(source),
            "the triage guide requires a reason, so the parser must accept one",
        );
    }

    // --- function_has_ignore_comment ---

    #[test]
    fn inline_ignore_in_function_body() {
        let source_text = "def foo():\n    # biston: ignore\n    pass\n";
        let full_source = source_text.as_bytes();
        assert!(function_has_ignore_comment(source_text, full_source, 0));
    }

    #[test]
    fn ignore_file_in_body_not_treated_as_inline() {
        let source_text = "def foo():\n    # biston: ignore-file\n    pass\n";
        let full_source = source_text.as_bytes();
        assert!(!function_has_ignore_comment(source_text, full_source, 0));
    }

    #[test]
    fn ignore_on_preceding_line() {
        let full_source = b"# biston: ignore\ndef foo():\n    pass\n";
        let fn_start = 17; // byte offset of "def"
        let source_text = "def foo():\n    pass\n";
        assert!(function_has_ignore_comment(source_text, full_source, fn_start));
    }

    #[test]
    fn inline_ignore_tolerates_a_trailing_reason() {
        let source_text = "def foo():\n    # biston: ignore -- hot loop, kept inlined\n    pass\n";
        let full_source = source_text.as_bytes();
        assert!(
            function_has_ignore_comment(source_text, full_source, 0),
            "the triage guide requires a reason, so the parser must accept one",
        );
    }

    #[test]
    fn preceding_line_ignore_tolerates_a_trailing_reason() {
        let full_source =
            b"# biston: ignore -- mirrors the C implementation\ndef foo():\n    pass\n";
        let fn_start = 49; // byte offset of "def"
        let source_text = "def foo():\n    pass\n";
        assert!(
            function_has_ignore_comment(source_text, full_source, fn_start),
            "the triage guide requires a reason, so the parser must accept one",
        );
    }

    #[test]
    fn no_ignore_comment() {
        let source_text = "def foo():\n    pass\n";
        let full_source = source_text.as_bytes();
        assert!(!function_has_ignore_comment(source_text, full_source, 0));
    }

    #[test]
    fn ignore_file_on_preceding_line_not_treated_as_inline() {
        let full_source = b"# biston: ignore-file\ndef foo():\n    pass\n";
        let fn_start = 22;
        let source_text = "def foo():\n    pass\n";
        assert!(!function_has_ignore_comment(source_text, full_source, fn_start));
    }

    #[test]
    fn ignore_in_string_literal_not_treated_as_comment() {
        let source_text = "def foo():\n    msg = \"# biston: ignore\"\n    pass\n";
        let full_source = source_text.as_bytes();
        assert!(!function_has_ignore_comment(source_text, full_source, 0));
    }
}
