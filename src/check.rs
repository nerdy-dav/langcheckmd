use pulldown_cmark::HeadingLevel;
use pulldown_cmark::{Event, Tag, TagEnd};

pub fn check_headings(events: &[Event]) -> bool {
    let mut has_issues = false;
    let mut heading_levels: Vec<HeadingLevel> = Vec::new();
    let mut h1_count = 0;

    for event in events {
        if let Event::Start(Tag::Heading { level, .. }) = event {
            heading_levels.push(*level);
            if *level == HeadingLevel::H1 {
                h1_count += 1;
            }
        }
    }

    if h1_count == 0 {
        eprintln!("  [error] No H1 heading found (required for blog post title)");
        has_issues = true;
    } else if h1_count > 1 {
        eprintln!("  [error] Multiple H1 headings found (only one allowed per post)");
        has_issues = true;
    }

    for window in heading_levels.windows(2) {
        if window[1] as u8 > window[0] as u8 + 1 {
            eprintln!(
                "  [warn] Skipped heading level: H{} -> H{}",
                window[0] as u8, window[1] as u8
            );
            has_issues = true;
        }
    }

    has_issues
}

pub fn check_images(events: &[Event]) -> bool {
    let mut has_issues = false;

    let mut in_image = false;
    for event in events {
        match event {
            Event::Start(Tag::Image { .. }) => in_image = true,
            Event::End(TagEnd::Image) => in_image = false,
            Event::Text(text) if in_image && text.trim().is_empty() => {
                eprintln!("  [warn] Image missing alt text");
                has_issues = true;
            }
            _ => {}
        }
    }

    has_issues
}

pub fn check_broken_links(events: &[Event]) -> bool {
    let mut has_issues = false;

    for event in events {
        if let Event::Start(Tag::Link { dest_url, .. }) = event {
            let url = dest_url.to_string();
            if url.starts_with("http://") || url.starts_with("https://") {
                continue;
            }
            if url.starts_with('#') {
                let anchor = &url[1..];
                let found = events.iter().any(|e| match e {
                    Event::Start(Tag::Heading { .. }) => false,
                    _ => {
                        if let Event::Text(t) = e {
                            t.contains(anchor)
                        } else {
                            false
                        }
                    }
                });
                if !found {
                    eprintln!("  [warn] Possible broken anchor link: {}", url);
                    has_issues = true;
                }
            }
        }
    }

    has_issues
}

#[cfg(test)]
mod tests {
    use pulldown_cmark::{Event, Options, Parser};

    use super::*;

    fn parse(input: &str) -> Vec<Event<'_>> {
        let mut opts = Options::empty();
        opts.insert(Options::ENABLE_TABLES);
        opts.insert(Options::ENABLE_FOOTNOTES);
        opts.insert(Options::ENABLE_STRIKETHROUGH);
        opts.insert(Options::ENABLE_TASKLISTS);
        Parser::new_ext(input, opts).collect()
    }

    #[test]
    fn check_headings_no_h1_reports_issue() {
        let events = parse("## No H1 Here\n\nJust a subheading.\n");
        assert!(check_headings(&events));
    }

    #[test]
    fn check_headings_multiple_h1_reports_issue() {
        let events = parse("# First\n\n# Second\n\nSome text.\n");
        assert!(check_headings(&events));
    }

    #[test]
    fn check_headings_single_h1_passes() {
        let events = parse("# Only One\n\n## Subheading\n\nContent.\n");
        assert!(!check_headings(&events));
    }

    #[test]
    fn check_headings_skipped_level_reports_issue() {
        let events = parse("# H1\n\n### H3\n\nNo H2 in between.\n");
        assert!(check_headings(&events));
    }

    #[test]
    fn check_images_missing_alt_reports_issue() {
        let input = "Text ![  ](img.png) more text.\n";
        let events = parse(input);
        assert!(check_images(&events));
    }

    #[test]
    fn check_images_with_alt_passes() {
        let input = "Text ![a red flower](flower.png) more text.\n";
        let events = parse(input);
        assert!(!check_images(&events));
    }

    #[test]
    fn check_images_no_images_passes() {
        let events = parse("# Hello\n\nJust text.\n");
        assert!(!check_images(&events));
    }

    #[test]
    fn check_broken_links_missing_anchor_reports_issue() {
        let input = "Some text [link](#missing-anchor) here.\n";
        let events = parse(input);
        assert!(check_broken_links(&events));
    }

    #[test]
    fn check_broken_links_existing_anchor_passes() {
        let input = "# Introduction\n\nSee the [introduction](#Introduction) above.\n";
        let events = parse(input);
        assert!(!check_broken_links(&events));
    }

    #[test]
    fn check_broken_links_http_url_skipped() {
        let input = "Visit [example](https://example.com).\n";
        let events = parse(input);
        assert!(!check_broken_links(&events));
    }

    #[test]
    fn integration_all_checks_pass_on_good_content() {
        let input = "# Title\n\n## Section\n\nContent.\n\n![alt](img.png)\n\nSee [above](#Section).\n";
        let events = parse(input);
        assert!(!check_headings(&events));
        assert!(!check_images(&events));
        assert!(!check_broken_links(&events));
    }

    #[test]
    fn empty_document_reports_missing_h1() {
        let events = parse("");
        assert!(check_headings(&events));
    }

    #[test]
    fn check_images_alt_text_with_only_whitespace_is_missing() {
        let input = "![\t](img.png)\n";
        let events = parse(input);
        assert!(check_images(&events));
    }
}
