use dioxus::prelude::*;
use crate::llm::LLM;

#[derive(Clone, PartialEq)]
pub struct Message {
    pub sender: String,
    pub content: String,
}

#[component]
pub fn ChatUI(cx: Scope, llm: UseRef<LLM>) -> Element {
    let mut messages = use_signal(cx, || vec![
        Message {
            sender: "Bot".to_string(),
            content: "Hello! I am a friendly bot. How can I help you today?".to_string(),
        }
    ]);
    let mut user_input = use_signal(cx, String::new);

    let send_message = move || {
        if !user_input.read().is_empty() {
            let user_message = user_input.read().clone();
            messages.push(Message {
                sender: "User".to_string(),
                content: user_message.clone(),
            });
            user_input.set("".to_string());

            let mut llm = llm.clone();
            let mut messages = messages.clone();

            cx.spawn(async move {
                let response = llm.with_mut(|llm| llm.get_response(&user_message));
                match response {
                    Ok(bot_message) => {
                        messages.push(Message {
                            sender: "Bot".to_string(),
                            content: bot_message,
                        });
                    }
                    Err(e) => {
                        messages.push(Message {
                            sender: "Bot".to_string(),
                            content: format!("Error: {}", e),
                        });
                    }
                }
            });
        }
    };

    cx.render(rsx! {
        div {
            class: "chat-container",
            div {
                class: "message-list",
                for message in messages.iter() {
                    div {
                        class: "message",
                        span { class: "sender", "{message.sender}: " },
                        span { class: "content", "{message.content}" }
                    }
                }
            }
            div {
                class: "input-area",
                input {
                    r#type: "text",
                    value: "{user_input}",
                    placeholder: "Type your message here...",
                    oninput: move |event| user_input.set(event.value.clone()),
                    onkeydown: move |event| {
                        if event.key == "Enter" {
                            send_message();
                        }
                    }
                }
                button {
                    onclick: move |_| send_message(),
                    "Send"
                }
            }
        }
    })
}
