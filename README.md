# OpenRouter Rust CLI

A lightweight, high-performance terminal interface for interacting with [OpenRouter AI](https://openrouter.ai) models and summarizing scientific research papers from PDFs.

---

## Features

- **Interactive Chat Session**: Maintain conversational context with OpenRouter AI models in real time.
- **Dynamic Model Selection (`/model`)**: Browse, search, and switch between available free OpenRouter models directly from an interactive terminal UI.
- **Automated PDF Paper Summarizer (`/summarize`)**: 
  - Extracts text from PDF research papers.
  - Intelligently chunks large documents (~20,000 characters per chunk) preserving paragraph boundaries.
  - Multi-stage map-reduce summarization focusing on research questions, methodology, quantitative results, equations, and limitations.
- **Clean Terminal UI**: Built using `crossterm` for smooth keyboard navigation and minimal UI footprint.

---

## Prerequisites

- **Rust**: Version 1.85+ (Edition 2024 support).
- **OpenRouter API Key**: A free API key from [OpenRouter](https://openrouter.ai/keys).

---

## Installation

1. **Clone the repository**:
   ```bash
   git clone https://github.com/AfrozSaqlain/openrouter-rust.git
   cd openrouter-rust
   ```

2. **Set your OpenRouter API Key**:
   ```bash
   export OPENROUTER_API_KEY="your_openrouter_api_key_here"
   ```

3. **Build the application**:
   ```bash
   cargo build --release
   ```

---

## Usage Walkthrough

### 1. Launching the CLI

Run the compiled executable or launch directly using Cargo:

```bash
cargo run --release
```

Upon launching, the CLI initializes with the default model (`openrouter/free`):

```text
OpenRouter Rust CLI
Current model: openrouter/free
Commands: /model  /summarize <pdf>  /clear  /quit

You: 
```

### 2. Conversational Chat

Type any message to begin chatting with the current active model. The CLI automatically stores conversation history for contextual responses.

```text
You: Explain quantum entanglement in simple terms.
Assistant: Quantum entanglement is a phenomenon where two or more particles...
```

### 3. Model Selector (`/model`)

Type `/model` to launch the interactive terminal model browser.

- **Navigation**:
  - `Up` / `Down` arrows or `PageUp` / `PageDown`: Move cursor
  - `Home` / `End`: Jump to top/bottom
  - `Enter`: Select model
  - `Esc`: Cancel selection
- The browser automatically queries OpenRouter's `/api/v1/models` endpoint and filters for models with zero-cost pricing.

### 4. PDF Research Paper Summarization (`/summarize <path>`)

To summarize a local PDF research paper, use the `/summarize` command followed by the file path:

```text
You: /summarize docs/attention_is_all_you_need.pdf
```

**Workflow executed behind the scenes:**
1. Text is extracted from the PDF file.
2. Large documents are split into manageable chunks.
3. Each section is independently analyzed for technical methodology, mathematical equations, and quantitative results.
4. A final synthesis report is generated, covering:
   - **Research Question & Motivation**
   - **Methodology**
   - **Key Results**
   - **Physical & Technical Interpretation**
   - **Important Equations**
   - **Conclusions & Limitations**

---

## Commands Summary

| Command | Description |
| :--- | :--- |
| `<text>` | Send a message to the AI assistant in the current session. |
| `/model` | Open the interactive free model selector UI. |
| `/summarize <path/to/file.pdf>` | Extract and generate a multi-stage summary of a PDF paper. |
| `/clear` | Clear the active conversation context. |
| `/quit` or `/exit` | Exit the CLI application. |

---

## Architecture Overview

```text
[ PDF Document ] ────> [ Text Extraction ] ────> [ Paragraph-Safe Chunking ]
                                                            │
                                                            ▼
[ Final Structured Report ] <─── [ Synthesis ] <─── [ Section Summaries ]
```

- **HTTP Client**: Built with `reqwest` for async communication with OpenRouter endpoints.
- **Terminal UI**: Driven by `crossterm` raw mode rendering for fluid terminal interaction.
- **PDF Engine**: Powered by `pdf-extract`.

---

## License

Distributed under the MIT License. See `LICENSE` for details.
