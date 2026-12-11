//! Renders the declaration of an item from its source text.
//!
//! The source text is what a reviewer reads, so a listing shows it instead of
//! a rendering of the rustdoc type tree. The rendering keeps the declaration
//! and drops the body, so a change to a body is not an interface change.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};

use rustdoc_types::Span;

/// How much of an item its declaration keeps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keep {
    /// Up to the body or the initializer, as for a function or a field.
    Signature,
    /// Up to the body, with an initializer, as for a discriminant or a type
    /// alias.
    Value,
    /// All of it, as for a constant, whose value can be a struct literal.
    All,
}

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
    pub fn declaration(&mut self, span: &Span, keep: Keep) -> Option<String> {
        let text = self.text(span)?;
        Some(declaration(&text, keep))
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

/// The declaration in `text`: comments and attributes go, the part that
/// `keep` drops goes, and the whitespace becomes single spaces.
pub fn declaration(text: &str, keep: Keep) -> String {
    let code = strip_comments_and_attributes(text);
    let cut = body_start(&code, keep).unwrap_or(code.len());
    let declaration = code[..cut].trim_end().trim_end_matches([';', ',']);
    let spaced = declaration.split_whitespace().collect::<Vec<_>>().join(" ");
    // A parameter list over several lines ends in a comma.
    spaced
        .replace("( ", "(")
        .replace(", )", ")")
        .replace(" )", ")")
        .replace(",)", ")")
}

/// The declaration without the fields of a tuple struct, which have their
/// own entries.
pub fn without_tuple_fields(declaration: &str) -> &str {
    // The fields come after the name, not in a visibility such as
    // `pub(crate)`.
    let Some(start) = declaration.find("struct ") else {
        return declaration;
    };
    let mut angle = 0i32;
    let mut prev = ' ';
    for (offset, c) in declaration.char_indices().skip_while(|(i, _)| *i < start) {
        match c {
            '<' => angle += 1,
            '>' if prev != '-' && prev != '=' => angle -= 1,
            '(' if angle == 0 => return declaration[..offset].trim_end(),
            _ => {}
        }
        prev = c;
    }
    declaration
}

/// Reports whether a declaration starts with a visibility, such as `pub` or
/// `pub(crate)`.
pub fn has_visibility(declaration: &str) -> bool {
    declaration == "pub" || declaration.starts_with("pub ") || declaration.starts_with("pub(")
}

/// The code of `text`, with spaces for its comments and attributes.
fn strip_comments_and_attributes(text: &str) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        let next = chars.get(i + 1).copied();
        if c == '/' && next == Some('/') {
            while i < chars.len() && chars[i] != '\n' {
                i += 1;
            }
        } else if c == '/' && next == Some('*') {
            i = skip_block_comment(&chars, i);
            out.push(' ');
        } else if c == '#' && (next == Some('[') || next == Some('!')) {
            i = skip_attribute(&chars, i);
            out.push(' ');
        } else if c == '"' || is_char_literal(&chars, i) {
            let end = skip_literal(&chars, i);
            out.extend(&chars[i..end]);
            i = end;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

fn skip_block_comment(chars: &[char], start: usize) -> usize {
    let mut depth = 0;
    let mut i = start;
    while i < chars.len() {
        if chars[i] == '/' && chars.get(i + 1) == Some(&'*') {
            depth += 1;
            i += 2;
        } else if chars[i] == '*' && chars.get(i + 1) == Some(&'/') {
            depth -= 1;
            i += 2;
            if depth == 0 {
                return i;
            }
        } else {
            i += 1;
        }
    }
    i
}

/// The index after the attribute at `start`, which starts with `#[` or `#![`.
fn skip_attribute(chars: &[char], start: usize) -> usize {
    let mut depth = 0;
    let mut i = start + 1;
    while i < chars.len() {
        match chars[i] {
            '[' => depth += 1,
            ']' => {
                depth -= 1;
                if depth == 0 {
                    return i + 1;
                }
            }
            '"' => {
                i = skip_literal(chars, i);
                continue;
            }
            _ => {}
        }
        i += 1;
    }
    i
}

/// Reports whether a `'` at `i` starts a char literal, not a lifetime.
fn is_char_literal(chars: &[char], i: usize) -> bool {
    chars[i] == '\'' && (chars.get(i + 1) == Some(&'\\') || chars.get(i + 2) == Some(&'\''))
}

/// The index after the string or char literal at `start`.
fn skip_literal(chars: &[char], start: usize) -> usize {
    let quote = chars[start];
    let mut i = start + 1;
    while i < chars.len() {
        match chars[i] {
            '\\' => i += 2,
            c if c == quote => return i + 1,
            _ => i += 1,
        }
    }
    i
}

/// The byte offset where the declaration ends: the first `{` outside of
/// parentheses and brackets, or the `=` of an initializer.
fn body_start(text: &str, keep: Keep) -> Option<usize> {
    if keep == Keep::All {
        return None;
    }
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let plain: Vec<char> = chars.iter().map(|(_, c)| *c).collect();
    let mut depth = 0i32;
    let mut angle = 0i32;
    let mut prev = ' ';
    let mut i = 0;
    while i < chars.len() {
        let (offset, c) = chars[i];
        if c == '"' || is_char_literal(&plain, i) {
            i = skip_literal(&plain, i);
            prev = ' ';
            continue;
        }
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth -= 1,
            '<' => angle += 1,
            '>' if prev != '-' && prev != '=' => angle -= 1,
            '{' if depth == 0 => return Some(offset),
            '=' if keep == Keep::Signature && depth == 0 && angle == 0 => {
                let next = plain.get(i + 1).copied();
                if prev != '=' && prev != '!' && next != Some('=') && next != Some('>') {
                    return Some(offset);
                }
            }
            _ => {}
        }
        prev = c;
        i += 1;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::{Keep, declaration, without_tuple_fields};

    #[test]
    fn drops_the_body_of_a_function() {
        let text = "pub fn get(\n    &self,\n    key: &[u8], // a comment\n) -> Option<u32> {\n    None\n}\n";
        assert_eq!(
            declaration(text, Keep::Signature),
            "pub fn get(&self, key: &[u8]) -> Option<u32>"
        );
    }

    #[test]
    fn keeps_the_where_clause() {
        let text = "pub fn run<F>(f: F)\nwhere\n    F: Fn() -> u32,\n{\n}\n";
        assert_eq!(
            declaration(text, Keep::Signature),
            "pub fn run<F>(f: F) where F: Fn() -> u32"
        );
    }

    #[test]
    fn keeps_a_value_on_request() {
        let text = "pub const LIMIT: usize = 1 << 10;";
        assert_eq!(
            declaration(text, Keep::All),
            "pub const LIMIT: usize = 1 << 10"
        );
        assert_eq!(declaration(text, Keep::Signature), "pub const LIMIT: usize");
    }

    #[test]
    fn keeps_braces_in_a_constant() {
        let text = "pub const FMT: &str = \"{} items\";";
        assert_eq!(
            declaration(text, Keep::All),
            "pub const FMT: &str = \"{} items\""
        );
        let text = "pub const DEF: Opts = Opts { x: 4 };";
        assert_eq!(
            declaration(text, Keep::All),
            "pub const DEF: Opts = Opts { x: 4 }"
        );
    }

    #[test]
    fn keeps_a_discriminant() {
        assert_eq!(declaration("Ok = 1,", Keep::Value), "Ok = 1");
        assert_eq!(declaration("Added { count: u32 },", Keep::Value), "Added");
    }

    #[test]
    fn keeps_a_default_type_parameter() {
        let text = "pub struct Cache<K, S = RandomState> {\n    map: u32,\n}";
        assert_eq!(
            declaration(text, Keep::Signature),
            "pub struct Cache<K, S = RandomState>"
        );
    }

    #[test]
    fn drops_attributes_comments_and_the_field_comma() {
        let text = "#[serde(\n    default\n)]\npub /* a note */ name: String,";
        assert_eq!(declaration(text, Keep::Signature), "pub name: String");
    }

    #[test]
    fn tells_a_lifetime_from_a_char_literal() {
        let text = "pub fn find<'a>(s: &'a str, c: char) -> &'a str { s.split('{').next() }";
        assert_eq!(
            declaration(text, Keep::Signature),
            "pub fn find<'a>(s: &'a str, c: char) -> &'a str"
        );
    }

    #[test]
    fn drops_the_fields_of_a_tuple_struct() {
        assert_eq!(
            without_tuple_fields("pub struct Wrap(u32)"),
            "pub struct Wrap"
        );
        assert_eq!(
            without_tuple_fields("pub struct W<F: Fn(u8)>(F)"),
            "pub struct W<F: Fn(u8)>"
        );
        assert_eq!(
            without_tuple_fields("pub(crate) struct Id(u64)"),
            "pub(crate) struct Id"
        );
    }
}
