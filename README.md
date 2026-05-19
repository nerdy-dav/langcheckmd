# langcheckmd

A CLI tool that checks markdown blog posts for common structural issues and uses AI (via Ollama) to review spelling, grammar, tone, and markdown correctness.

## Features

- **Structural checks** — validates heading hierarchy, image alt text, and internal anchor links
- **AI review** — sends your post to a local LLM (Ollama) for spelling, grammar, tone, and markdown quality feedback
- **Configurable model** — works with any Ollama model (default: `llama3.2`)

## Usage

```sh
# Basic usage
cargo run -- path/to/post.md

# Custom Ollama host and model
cargo run -- path/to/post.md --ollama-host http://192.168.1.10:11434 --model llama3.1

# Show help
cargo run -- --help
```

### What gets checked

| Check | Description |
|---|---|
| Heading levels | Warns if H1 is missing, too many H1s, or heading levels are skipped |
| Image alt text | Warns when images have empty or whitespace-only alt text |
| Anchor links | Warns when `#anchor` links don't match any heading text in the document |
| AI review | Reviews spelling, grammar, tone consistency, and markdown structure |

The AI review requires [Ollama](https://ollama.ai) running locally (or reachable via `--ollama-host`).

## Testing

```sh
cargo test
```

Test fixtures in `tests/fixtures/` exercise three scenarios:
- `good.md` — a well-written post with no issues
- `formatting.md` — structurally broken markdown (multiple H1s, missing alt text, etc.)
- `spelling.md` — well-formed markdown with intentional spelling and grammar errors
