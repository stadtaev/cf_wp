use comrak::{markdown_to_html, Options};
use serde::Serialize;
use wasm_bindgen::prelude::*;

#[derive(Serialize)]
struct RenderResult {
    html: String,
    title: String,
    date: String,
    tags: Vec<String>,
    description: String,
}

/// Parse YAML frontmatter from markdown content.
/// Returns (frontmatter_str, body) if frontmatter is found.
fn parse_frontmatter(input: &str) -> (Option<&str>, &str) {
    let trimmed = input.trim_start();
    if !trimmed.starts_with("---") {
        return (None, input);
    }

    let after_start = &trimmed[3..];
    if let Some(end) = after_start.find("\n---") {
        let fm = after_start[..end].trim();
        let body = after_start[end + 4..].trim_start_matches('\n');
        (Some(fm), body)
    } else {
        (None, input)
    }
}

/// Extract a value from simple YAML (key: value per line).
fn yaml_value<'a>(yaml: &'a str, key: &str) -> Option<&'a str> {
    for line in yaml.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix(key) {
            if let Some(value) = rest.strip_prefix(':') {
                return Some(value.trim());
            }
        }
    }
    None
}

/// Parse a YAML list value like "tags: [rust, wasm]" or multi-line.
fn yaml_list(yaml: &str, key: &str) -> Vec<String> {
    if let Some(val) = yaml_value(yaml, key) {
        let val = val.trim_start_matches('[').trim_end_matches(']');
        val.split(',')
            .map(|s| s.trim().trim_matches('"').trim_matches('\'').to_string())
            .filter(|s| !s.is_empty())
            .collect()
    } else {
        Vec::new()
    }
}

#[wasm_bindgen]
pub fn render(markdown: &str) -> String {
    let (fm, body) = parse_frontmatter(markdown);

    let mut options = Options::default();
    options.extension.strikethrough = true;
    options.extension.table = true;
    options.extension.autolink = true;
    options.extension.tasklist = true;
    options.extension.header_ids = Some("heading-".to_string());

    let html = markdown_to_html(body, &options);

    let (title, date, tags, description) = if let Some(fm) = fm {
        (
            yaml_value(fm, "title").unwrap_or("").to_string(),
            yaml_value(fm, "date").unwrap_or("").to_string(),
            yaml_list(fm, "tags"),
            yaml_value(fm, "description").unwrap_or("").to_string(),
        )
    } else {
        (String::new(), String::new(), Vec::new(), String::new())
    };

    let result = RenderResult {
        html,
        title,
        date,
        tags,
        description,
    };

    serde_json::to_string(&result).unwrap_or_default()
}
