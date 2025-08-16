# Rust-GPT: A ChatGPT-like Desktop Application

This is a desktop application built with Rust and Dioxus that allows you to chat with a local large language model.

## Features

- Chat with a local LLM (Gemma 2B-IT by default).
- Simple and clean user interface.
- Cross-platform (should work on Windows, macOS, and Linux).

## Setup

1.  **Install Rust:**
    If you don't have Rust installed, get it from [rust-lang.org](https://www.rust-lang.org/).

2.  **Install Dioxus CLI:**
    The Dioxus CLI is required to build the application and bundle the assets.
    ```bash
    cargo install dioxus-cli
    ```

## How to Run

1.  **Clone the repository:**
    ```bash
    git clone <repo-url>
    cd rust-gpt
    ```

2.  **Build and run the application:**
    The first time you run this, it will download the Gemma 2B-IT model from the Hugging Face Hub, which is a few gigabytes in size. This might take a while.
    ```bash
    dx build --platform desktop
    cargo run
    ```
    Alternatively, you can run in debug mode with hot-reloading:
    ```bash
    dx serve
    ```

## Model

The application uses the `google/gemma-2b-it` model by default. You can change this by modifying the `model_id` variable in `src/llm.rs`.

```rust
// src/llm.rs
// ...
let model_id = "google/gemma-2b-it".to_string();
// ...
```

You can use any other model from the Hugging Face Hub that is compatible with the `candle` library's Gemma implementation.

## Future Work

This is a basic implementation. Here are some ideas for future improvements:

-   Add support for more models.
-   Implement RAG (Retrieval-Augmented Generation).
-   Add support for multimodal input (images, audio).
-   Improve the UI.
-   Add conversation history.
-   Package the application for distribution.
