use anyhow::Context;
use serde::{Deserialize, Serialize};

use crate::cli::Cli;

#[derive(Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<Message>,
    stream: bool,
}

#[derive(Serialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct ChatResponse {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: ResponseMessage,
}

#[derive(Deserialize)]
struct ResponseMessage {
    content: String,
}

fn build_prompt(language: &str) -> String {
    format!(
        "You are a blog post editor. Review the given markdown blog post for the following:

1. **Spelling**: Find misspelled words. The system language is {language}.
2. **Grammar**: Identify grammar issues.
3. **Tone**: Evaluate if the tone is consistent and appropriate for a blog post. Note any shifts in tone.
4. **Markdown correctness**: Point out any structural markdown issues (e.g., broken formatting, inconsistent list styles, improper code blocks).

For each issue found, provide:
- The category (Spelling/Grammar/Tone/Markdown)
- The line or excerpt (brief)
- The problem and suggested fix

If you find no issues, respond with exactly: NO_ISSUES"
    )
}

pub async fn ai_check(cli: &Cli, content: &str) -> anyhow::Result<Option<String>> {
    let language = std::env::var("LANG").unwrap_or_else(|_| "en_US.UTF-8".into());
    let system_prompt = build_prompt(&language);

    let url = format!("{}/v1/chat/completions", cli.ollama_host.trim_end_matches('/'));

    let request = ChatRequest {
        model: cli.model.clone(),
        messages: vec![
            Message {
                role: "system".into(),
                content: system_prompt,
            },
            Message {
                role: "user".into(),
                content: format!("Review this blog post:\n\n{}", content),
            },
        ],
        stream: false,
    };

    let client = reqwest::Client::new();
    let resp = client
        .post(&url)
        .json(&request)
        .send()
        .await
        .context("Failed to contact Ollama server")?;

    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("Ollama returned {status}: {body}");
    }

    let chat: ChatResponse = resp.json().await?;
    let report = chat
        .choices
        .first()
        .map(|c| c.message.content.clone())
        .unwrap_or_default();

    if report.trim() == "NO_ISSUES" {
        Ok(None)
    } else {
        Ok(Some(report))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_prompt_contains_language() {
        let prompt = build_prompt("en_US.UTF-8");
        assert!(prompt.contains("en_US.UTF-8"));
        assert!(prompt.contains("Spelling"));
        assert!(prompt.contains("Grammar"));
        assert!(prompt.contains("Tone"));
        assert!(prompt.contains("Markdown"));
        assert!(prompt.contains("NO_ISSUES"));
    }

    #[test]
    fn build_prompt_different_language() {
        let prompt = build_prompt("fr_FR.UTF-8");
        assert!(prompt.contains("fr_FR.UTF-8"));
    }

    #[test]
    fn chat_request_serialization() {
        let req = ChatRequest {
            model: "test-model".into(),
            messages: vec![
                Message {
                    role: "system".into(),
                    content: "system prompt".into(),
                },
                Message {
                    role: "user".into(),
                    content: "user content".into(),
                },
            ],
            stream: false,
        };
        let json = serde_json::to_string(&req).unwrap();
        assert!(json.contains("test-model"));
        assert!(json.contains("system"));
        assert!(json.contains("user"));
        assert!(json.contains("system prompt"));
        assert!(json.contains("user content"));
        assert!(json.contains(r#""stream":false"#));
    }

    #[test]
    fn chat_response_deserialization() {
        let json = r#"{"choices":[{"message":{"content":"NO_ISSUES"}}]}"#;
        let resp: ChatResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.choices.len(), 1);
        assert_eq!(resp.choices[0].message.content, "NO_ISSUES");
    }

    #[test]
    fn chat_response_with_issues() {
        let json = r#"{"choices":[{"message":{"content":"Found a spelling error: teh -> the"}}]}"#;
        let resp: ChatResponse = serde_json::from_str(json).unwrap();
        assert_eq!(resp.choices[0].message.content, "Found a spelling error: teh -> the");
    }
}
