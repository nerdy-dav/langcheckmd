use anyhow::Context;
use clap::Parser;
use pulldown_cmark::{Event, Options, Parser as MdParser};

use langcheckmd::ai;
use langcheckmd::check;
use langcheckmd::cli::Cli;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    let input = std::fs::read_to_string(&cli.file)
        .with_context(|| format!("Failed to read {}", cli.file.display()))?;

    let mut has_issues = false;

    let events: Vec<Event> = {
        let mut opts = Options::empty();
        opts.insert(Options::ENABLE_TABLES);
        opts.insert(Options::ENABLE_FOOTNOTES);
        opts.insert(Options::ENABLE_STRIKETHROUGH);
        opts.insert(Options::ENABLE_TASKLISTS);
        MdParser::new_ext(&input, opts).collect()
    };

    has_issues |= check::check_headings(&events);
    has_issues |= check::check_images(&events);
    has_issues |= check::check_broken_links(&events);

    let ai_results = ai::ai_check(&cli, &input).await?;
    if let Some(report) = ai_results {
        has_issues = true;
        println!("{}", report);
    }

    if !has_issues {
        println!("No issues found.");
    }

    Ok(())
}
