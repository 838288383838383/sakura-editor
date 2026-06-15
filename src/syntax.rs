use syntect::easy::HighlightLines;
use syntect::highlighting::{Style, ThemeSet};
use syntect::parsing::SyntaxSet;

pub struct SyntaxHighlighter {
    syntax_set: SyntaxSet,
    theme_set: ThemeSet,
}

impl SyntaxHighlighter {
    pub fn new() -> Self {
        Self {
            syntax_set: SyntaxSet::load_defaults_newlines(),
            theme_set: ThemeSet::load_defaults(),
        }
    }

    pub fn highlight(&self, code: &str, language: &str) -> Vec<(Style, String)> {
        let syntax = self.syntax_set
            .find_syntax_by_extension(language)
            .or_else(|| self.syntax_set.find_syntax_by_token(language))
            .unwrap_or_else(|| self.syntax_set.find_syntax_plain_text());

        let mut h = HighlightLines::new(syntax, &self.theme_set.themes["base16-ocean.dark"]);

        let mut highlights = Vec::new();
        for line in code.lines() {
            if let Ok(line_highlights) = h.highlight_line(line, &self.syntax_set) {
                for (style, text) in line_highlights {
                    highlights.push((style, text.to_string()));
                }
            }
            highlights.push((Style::default(), "\n".to_string()));
        }
        highlights
    }

    pub fn get_theme_names(&self) -> Vec<String> {
        self.theme_set.themes.keys().cloned().collect()
    }
}
