use crossterm::{
    cursor,
    event::{self, Event, KeyCode},
    execute, queue,
    style::{Attribute, Print, SetAttribute},
    terminal::{self, Clear, ClearType},
};
use reqwest::Client;
use serde_json::{Value, json};
use std::{
    env,
    io::{self, Write},
    path::Path,
};

const API_URL: &str = "https://openrouter.ai/api/v1/chat/completions";
const MODELS_URL: &str = "https://openrouter.ai/api/v1/models";

#[derive(Clone)]
struct Model {
    id: String,
    name: String,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let api_key = env::var("OPENROUTER_API_KEY").map_err(|_| "OPENROUTER_API_KEY is not set")?;

    let client = Client::new();
    let mut model = "openrouter/free".to_string();
    let mut messages = Vec::<Value>::new();

    println!("OpenRouter Rust CLI");
    println!("Current model: {model}");
    println!("Commands: /model  /summarize <pdf>  /clear  /quit\n");

    loop {
        print!("You: ");
        io::stdout().flush()?;

        let mut input = String::new();
        io::stdin().read_line(&mut input)?;
        let input = input.trim();

        if input.is_empty() {
            continue;
        }

        if input == "/quit" || input == "/exit" {
            break;
        }

        if input == "/clear" {
            messages.clear();
            println!("Conversation cleared.\n");
            continue;
        }

        if input == "/model" {
            match select_model(&client, &api_key).await {
                Ok(Some(selected)) => {
                    model = selected;
                    messages.clear();
                    println!("Selected model: {model}\n");
                }
                Ok(None) => println!("Model selection cancelled.\n"),
                Err(error) => eprintln!("Model selection failed: {error}\n"),
            }

            continue;
        }

        if let Some(path) = input.strip_prefix("/summarize ") {
            let path = path.trim();

            match summarize_pdf(&client, &api_key, &model, path).await {
                Ok(summary) => println!("\n{summary}\n"),
                Err(error) => eprintln!("\nPDF summarization failed: {error}\n"),
            }

            continue;
        }

        messages.push(json!({
            "role": "user",
            "content": input
        }));

        print!("Assistant: ");
        io::stdout().flush()?;

        match chat(&client, &api_key, &model, &messages).await {
            Ok(answer) => {
                println!("{answer}\n");

                messages.push(json!({
                    "role": "assistant",
                    "content": answer
                }));
            }
            Err(error) => {
                eprintln!("\n{error}\n");
                messages.pop();
            }
        }
    }

    Ok(())
}

async fn chat(
    client: &Client,
    api_key: &str,
    model: &str,
    messages: &[Value],
) -> Result<String, Box<dyn std::error::Error>> {
    let response = client
        .post(API_URL)
        .bearer_auth(api_key)
        .header("Content-Type", "application/json")
        .header("HTTP-Referer", "https://github.com/AfrozSaqlain")
        .header("X-Title", "OpenRouter Rust CLI")
        .json(&json!({
            "model": model,
            "messages": messages
        }))
        .send()
        .await?;

    let status = response.status();
    let body = response.text().await?;

    if !status.is_success() {
        return Err(format!("OpenRouter error ({status}):\n{body}").into());
    }

    let data: Value = serde_json::from_str(&body)?;

    data["choices"][0]["message"]["content"]
        .as_str()
        .map(String::from)
        .ok_or_else(|| "No response text returned by OpenRouter".into())
}

async fn summarize_pdf(
    client: &Client,
    api_key: &str,
    model: &str,
    path: &str,
) -> Result<String, Box<dyn std::error::Error>> {
    if !Path::new(path).exists() {
        return Err(format!("File not found: {path}").into());
    }

    if !path.to_lowercase().ends_with(".pdf") {
        return Err("The supplied file is not a PDF".into());
    }

    println!("Extracting text from {path}...");

    let text = pdf_extract::extract_text(path)?;

    if text.trim().is_empty() {
        return Err("No text could be extracted from the PDF".into());
    }

    println!("Extracted {} characters.", text.len());

    let chunks = split_text(&text, 20_000);

    println!("Split paper into {} chunks.", chunks.len());

    let mut summaries = Vec::with_capacity(chunks.len());

    for (index, chunk) in chunks.iter().enumerate() {
        println!("Summarizing chunk {}/{}...", index + 1, chunks.len());

        let prompt = format!(
            r#"You are summarizing a scientific research paper.

Summarize the following section accurately and concisely.

Focus on:
- scientific motivation
- research question
- methodology
- important equations and physical assumptions
- datasets or simulations
- key quantitative results
- important conclusions
- limitations

Do not invent information.
Preserve technical terminology.
If an equation or numerical result is important, retain it.

Paper section:

{}"#,
            chunk
        );

        let messages = vec![json!({
            "role": "user",
            "content": prompt
        })];

        summaries.push(chat(client, api_key, model, &messages).await?);
    }

    println!("Generating final synthesis...");

    let combined = summaries
        .iter()
        .enumerate()
        .map(|(i, summary)| format!("SECTION {}:\n{}", i + 1, summary))
        .collect::<Vec<_>>()
        .join("\n\n");

    let final_prompt = format!(
        r#"You are an expert scientific research assistant.

Using the section summaries below, produce a rigorous summary of the research paper.

Structure the response as:

# Paper Summary

## Research Question
What problem does the paper address?

## Motivation
Why is the problem important?

## Methodology
Describe the methods, models, simulations, datasets, or observations used.

## Key Results
Give the most important findings, including quantitative results when available.

## Physical Interpretation
Explain what the results mean scientifically.

## Important Equations
Include the most important equations and briefly explain their role.

## Conclusions
Summarize the main conclusions.

## Limitations
Mention limitations explicitly discussed or clearly evident from the paper.

## Overall Summary
Give a concise paragraph capturing the entire paper.

Do not invent information or attribute results that are not present in the supplied summaries.

Section summaries:

{}"#,
        combined
    );

    let messages = vec![json!({
        "role": "user",
        "content": final_prompt
    })];

    chat(client, api_key, model, &messages).await
}

fn split_text(text: &str, max_chars: usize) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();

    for paragraph in text.split("\n\n") {
        if current.len() + paragraph.len() + 2 > max_chars && !current.is_empty() {
            chunks.push(current);
            current = String::new();
        }

        current.push_str(paragraph);
        current.push_str("\n\n");
    }

    if !current.trim().is_empty() {
        chunks.push(current);
    }

    chunks
}

async fn fetch_free_models(
    client: &Client,
    api_key: &str,
) -> Result<Vec<Model>, Box<dyn std::error::Error>> {
    let response = client
        .get(MODELS_URL)
        .bearer_auth(api_key)
        .send()
        .await?
        .error_for_status()?;

    let data: Value = response.json().await?;

    let mut models = data["data"]
        .as_array()
        .ok_or("Invalid response from OpenRouter models API")?
        .iter()
        .filter_map(|model| {
            let id = model["id"].as_str()?.to_string();
            let name = model["name"].as_str().unwrap_or(&id).to_string();

            let prompt = model["pricing"]["prompt"].as_str()?;
            let completion = model["pricing"]["completion"].as_str()?;

            (prompt == "0" && completion == "0").then_some(Model { id, name })
        })
        .collect::<Vec<_>>();

    models.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));

    Ok(models)
}

async fn select_model(
    client: &Client,
    api_key: &str,
) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let models = fetch_free_models(client, api_key).await?;

    if models.is_empty() {
        return Err("No free models are currently available".into());
    }

    terminal::enable_raw_mode()?;

    let result = model_picker(&models);

    terminal::disable_raw_mode()?;

    execute!(
        io::stdout(),
        cursor::Show,
        Clear(ClearType::All),
        cursor::MoveTo(0, 0)
    )?;

    result
}

fn model_picker(models: &[Model]) -> Result<Option<String>, Box<dyn std::error::Error>> {
    let mut selected = 0usize;

    loop {
        let (terminal_width, terminal_height) = terminal::size()?;
        let width = terminal_width as usize;
        let height = terminal_height as usize;

        execute!(
            io::stdout(),
            Clear(ClearType::All),
            cursor::MoveTo(0, 0),
            cursor::Hide
        )?;

        let visible = height.saturating_sub(8).max(1);
        let end = (selected + visible / 2 + 1).min(models.len());
        let start = end.saturating_sub(visible);

        queue!(
            io::stdout(),
            cursor::MoveTo(2, 1),
            SetAttribute(Attribute::Bold),
            Print("Select a free OpenRouter model"),
            SetAttribute(Attribute::Reset),
            cursor::MoveTo(2, 2),
            Print("↑/↓ navigate   Enter select   Esc cancel")
        )?;

        for (row, index) in (start..end).enumerate() {
            let model = &models[index];
            let y = (row + 4) as u16;
            let marker = if index == selected { ">" } else { " " };

            let available = width.saturating_sub(8);
            let name_width = available.min(55);
            let id_width = available.saturating_sub(name_width + 4);

            let name = truncate(&model.name, name_width);
            let id = truncate(&model.id, id_width);

            queue!(
                io::stdout(),
                cursor::MoveTo(2, y),
                SetAttribute(if index == selected {
                    Attribute::Bold
                } else {
                    Attribute::Reset
                }),
                Print(format!("{marker} {name:<name_width$}  {id}")),
                SetAttribute(Attribute::Reset)
            )?;
        }

        queue!(
            io::stdout(),
            cursor::MoveTo(2, terminal_height.saturating_sub(2)),
            Print(format!("{} / {} models", selected + 1, models.len()))
        )?;

        io::stdout().flush()?;

        if let Event::Key(key) = event::read()? {
            match key.code {
                KeyCode::Up => selected = selected.saturating_sub(1),
                KeyCode::Down => selected = (selected + 1).min(models.len() - 1),
                KeyCode::PageUp => selected = selected.saturating_sub(visible),
                KeyCode::PageDown => selected = (selected + visible).min(models.len() - 1),
                KeyCode::Home => selected = 0,
                KeyCode::End => selected = models.len() - 1,
                KeyCode::Enter => return Ok(Some(models[selected].id.clone())),
                KeyCode::Esc => return Ok(None),
                _ => {}
            }
        }
    }
}

fn truncate(s: &str, width: usize) -> String {
    if s.chars().count() <= width {
        return s.to_string();
    }

    if width <= 1 {
        return "…".to_string();
    }

    format!("{}…", s.chars().take(width - 1).collect::<String>())
}
