use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(version, about = "Check markdown blog posts for common issues using AI")]
pub struct Cli {
    #[arg(help = "Path to the markdown file")]
    pub file: PathBuf,

    #[arg(long, default_value = "http://localhost:11434", help = "Ollama server URL")]
    pub ollama_host: String,

    #[arg(long, default_value = "llama3.2", help = "Model name to use")]
    pub model: String,
}
