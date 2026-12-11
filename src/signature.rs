//! Renders the declaration of an item from its source text.
//!
//! The source text is what a reviewer reads, so a listing shows it instead of
//! a rendering of the rustdoc type tree. The rendering keeps the declaration
//! and drops the body, so a change to a body is not an interface change.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use rustdoc_types::Span;

/// Reads source files once and renders declarations from their spans.
pub struct Sources {
    root: PathBuf,
    files: HashMap<PathBuf, Option<Vec<String>>>,
}

impl Sources {
    /// Resolves the relative span file names against `root`.
    pub fn new(root: &Path) -> Self {
        Sources {
            root: root.to_path_buf(),
            files: HashMap::new(),
        }
    }

    /// The declaration at `span`, or `None` if the source is not available,
    /// for example for an item from the standard library.
    pub fn declaration(&mut self, span: &Span, keep_value: bool) -> Option<String> {
        let text = self.text(span)?;
        Some(declaration(&text, keep_value))
    }

    fn text(&mut self, span: &Span) -> Option<String> {
        let path = self.root.join(&span.filename);
        let lines = self
            .files
            .entry(path.clone())
            .or_insert_with(|| {
                fs::read_to_string(&path)
                    .ok()
                    .map(|text| text.lines().map(str::to_owned).collect())
            })
            .as_ref()?;
        let (first, first_col) = span.begin;
        let (last, last_col) = span.end;
        if first == 0 || last < first || last > lines.len() {
            return None;
        }
        // Lines start at 1. Columns start at 1 and the end is exclusive.
        let mut text = String::new();
        for (number, line) in lines.iter().enumerate().take(last).skip(first - 1) {
            let number = number + 1;
            let chars: Vec<char> = line.chars().collect();
            let start = if number == first { first_col - 1 } else { 0 };
            let end = if number == last {
                (last_col - 1).min(chars.len())
            } else {
                chars.len()
            };
            text.extend(&chars[start.min(end)..end]);
            text.push('\n');
        }
        Some(text)
    }
}

/// The declaration in `text`: comments and attributes go, the body goes, and
/// the whitespace becomes single spaces. With `keep_value`, the value after a
/// `=` stays, as for a constant.
pub fn declaration(text: &str, keep_value: bool) -> String {
    let code: Vec<&str> = text
        .lines()
        .map(strip_line_comment)
        .filter(|line| !line.trim_start().starts_with("#["))
        .collect();
    let joined = code.join(" ");
    let cut = body_start(&joined, keep_value).unwrap_or(joined.len());
    let declaration = joined[..cut].trim_end().trim_end_matches([';', ',']);
    let spaced = declaration.split_whitespace().collect::<Vec<_>>().join(" ");
    // A parameter list over several lines ends in a comma.
    spaced
        .replace("( ", "(")
        .replace(", )", ")")
        .replace(" )", ")")
        .replace(",)", ")")
}

fn strip_line_comment(line: &str) -> &str {
    match line.find("//") {
        Some(start) if !in_string(&line[..start]) => &line[..start],
        _ => line,
    }
}

fn in_string(prefix: &str) -> bool {
    prefix.chars().filter(|&c| c == '"').count() % 2 == 1
}

/// The byte offset of the body: the first `{` outside of parentheses and
/// brackets, or, without `keep_value`, the `=` of an initializer.
fn body_start(text: &str, keep_value: bool) -> Option<usize> {
    let mut depth = 0i32;
    let mut angle = 0i32;
    let mut prev = ' ';
    for (offset, c) in text.char_indices() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '<' => angle += 1,
            '>' if prev != '-' && prev != '=' => angle -= 1,
            '{' if depth == 0 => return Some(offset),
            '=' if !keep_value && depth == 0 && angle == 0 => {
                let next = text[offset + 1..].chars().next();
                if prev != '=' && prev != '!' && next != Some('=') && next != Some('>') {
                    return Some(offset);
                }
            }
            _ => {}
        }
        prev = c;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::declaration;

    #[test]
    fn drops_the_body_of_a_function() {
        let text = "pub fn get(\n    &self,\n    key: &[u8], // a comment\n) -> Option<u32> {\n    None\n}\n";
        assert_eq!(
            declaration(text, false),
            "pub fn get(&self, key: &[u8]) -> Option<u32>"
        );
    }

    #[test]
    fn keeps_the_where_clause() {
        let text = "pub fn run<F>(f: F)\nwhere\n    F: Fn() -> u32,\n{\n}\n";
        assert_eq!(
            declaration(text, false),
            "pub fn run<F>(f: F) where F: Fn() -> u32"
        );
    }

    #[test]
    fn keeps_a_constant_value_on_request() {
        let text = "pub const LIMIT: usize = 1 << 10;";
        assert_eq!(declaration(text, true), "pub const LIMIT: usize = 1 << 10");
        assert_eq!(declaration(text, false), "pub const LIMIT: usize");
    }

    #[test]
    fn keeps_a_default_type_parameter() {
        let text = "pub struct Cache<K, S = RandomState> {\n    map: u32,\n}";
        assert_eq!(
            declaration(text, false),
            "pub struct Cache<K, S = RandomState>"
        );
    }

    #[test]
    fn drops_attributes_and_the_field_comma() {
        let text = "#[serde(default)]\npub name: String,";
        assert_eq!(declaration(text, false), "pub name: String");
    }
}
