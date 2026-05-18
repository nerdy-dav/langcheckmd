use std::path::Path;

use pulldown_cmark::{Event, Options, Parser};

fn parse(input: &str) -> Vec<Event<'_>> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    opts.insert(Options::ENABLE_STRIKETHROUGH);
    opts.insert(Options::ENABLE_TASKLISTS);
    Parser::new_ext(input, opts).collect()
}

fn load_fixture(name: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name);
    std::fs::read_to_string(path).unwrap()
}

#[test]
fn good_markdown_passes_all_structural_checks() {
    let input = load_fixture("good.md");
    let events = parse(&input);
    assert!(!langcheckmd::check::check_headings(&events));
    assert!(!langcheckmd::check::check_images(&events));
    assert!(!langcheckmd::check::check_broken_links(&events));
}

#[test]
fn formatting_markdown_reports_structural_issues() {
    let input = load_fixture("formatting.md");
    let events = parse(&input);
    assert!(langcheckmd::check::check_headings(&events));
    assert!(langcheckmd::check::check_images(&events));
    assert!(langcheckmd::check::check_broken_links(&events));
}

#[test]
fn spelling_markdown_passes_all_structural_checks() {
    let input = load_fixture("spelling.md");
    let events = parse(&input);
    assert!(!langcheckmd::check::check_headings(&events));
    assert!(!langcheckmd::check::check_images(&events));
    assert!(!langcheckmd::check::check_broken_links(&events));
}

#[test]
fn formatting_markdown_has_multiple_h1() {
    let input = load_fixture("formatting.md");
    let events = parse(&input);
    let h1_count = events
        .iter()
        .filter(|e| matches!(e, Event::Start(pulldown_cmark::Tag::Heading { level: pulldown_cmark::HeadingLevel::H1, .. })))
        .count();
    assert!(h1_count > 1, "expected multiple H1s, found {h1_count}");
}

#[test]
fn formatting_markdown_has_broken_anchor() {
    let input = load_fixture("formatting.md");
    let events = parse(&input);
    let anchor_refs: Vec<String> = events
        .iter()
        .filter_map(|e| {
            if let Event::Start(pulldown_cmark::Tag::Link { dest_url, .. }) = e {
                let url = dest_url.to_string();
                if url.starts_with('#') {
                    return Some(url);
                }
            }
            None
        })
        .collect();
    assert!(anchor_refs.contains(&"#nonexistent-section".to_string()));
}
