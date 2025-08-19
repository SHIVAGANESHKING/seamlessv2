// use crate::llm::LLM;
// use dioxus::prelude::*;
// use dioxus::events::{Key, KeyboardEvent}; // Import Key and KeyboardEvent
// use std::rc::Rc;

// #[derive(Clone, PartialEq)]
// pub struct Message {
//     pub sender: String,
//     pub content: String,
// }

// #[component]
// pub fn ChatUI(mut llm: Signal<Option<LLM>>) -> Element {
//     let mut messages = use_signal(|| {
//         vec![Message {
//             sender: "Bot".to_string(),
//             content: "Hello! I am a friendly bot. How can I help you today?".to_string(),
//         }]
//     });
//     let mut user_input = use_signal(String::new);

//     let send_message = Rc::new(move || {
//         if !user_input.read().is_empty() {
//             let user_message = user_input.read().clone();
//             messages.push(Message {
//                 sender: "User".to_string(),
//                 content: user_message.clone(),
//             });
//             user_input.set("".to_string());

//             spawn(async move {
//                 if let Some(llm_instance) = llm.write().as_mut() {
//                     let response = llm_instance.get_response(&user_message);
//                     match response {
//                         Ok(bot_message) => {
//                             messages.push(Message {
//                                 sender: "Bot".to_string(),
//                                 content: bot_message,
//                             });
//                         }
//                         Err(e) => {
//                             messages.push(Message {
//                                 sender: "Bot".to_string(),
//                                 content: format!("Error: {}", e),
//                             });
//                         }
//                     }
//                 }
//             });
//         }
//     });

//     rsx! {
//         div {
//             class: "chat-container",
//             div {
//                 class: "message-list",
//                 for message in messages.iter() {
//                     div {
//                         class: "message",
//                         span { class: "sender", "{message.sender}: " },
//                         span { class: "content", "{message.content}" }
//                     }
//                 }
//             }
//             div {
//                 class: "input-area",
//                 input {
//                     r#type: "text",
//                     value: "{user_input}",
//                     placeholder: "Type your message here...",
//                     oninput: move |event| user_input.set(event.value()),
//                     onkeydown: {
//                         let send_message = send_message.clone();
//                         // Corrected: Add explicit type annotation for the event
//                         move |event: KeyboardEvent| {
//                             if event.key() == Key::Enter {
//                                 send_message();
//                             }
//                         }
//                     }
//                 }
//                 button {
//                     onclick: {
//                         let send_message = send_message.clone();
//                         move |_| send_message()
//                     },
//                     "Send"
//                 }
//             }
//         }
//     }
// }


// use crate::llm::LLM;
// use dioxus::prelude::*;
// use dioxus::events::{Key, KeyboardEvent};


// #[derive(Clone, PartialEq)]
// pub struct Message {
//     pub sender: String,
//     pub content: String,
// }

// #[component]
// pub fn ChatUI(mut llm: Signal<Option<LLM>>) -> Element {
//     let mut messages = use_signal(|| {
//         vec![Message {
//             sender: "Bot".to_string(),
//             content: "Hello! I am a friendly bot. How can I help you today?".to_string(),
//         }]
//     });
//     let mut user_input = use_signal(String::new);
//     let mut send_trigger = use_signal(|| false);

//     // Effect to handle sending messages when send_trigger changes
//     use_effect(move || {
//         if send_trigger.read().clone() {
//             if !user_input.read().is_empty() {
//                 let user_message = user_input.read().clone();
//                 messages.push(Message {
//                     sender: "User".to_string(),
//                     content: user_message.clone(),
//                 });
//                 user_input.set("".to_string());

//                 spawn(async move {
//                     if let Some(llm_instance) = llm.write().as_mut() {
//                         let response = llm_instance.get_response(&user_message);
//                         match response {
//                             Ok(bot_message) => {
//                                 messages.push(Message {
//                                     sender: "Bot".to_string(),
//                                     content: bot_message,
//                                 });
//                             }
//                             Err(e) => {
//                                 messages.push(Message {
//                                     sender: "Bot".to_string(),
//                                     content: format!("Error: {}", e),
//                                 });
//                             }
//                         }
//                     }
//                 });
//             }
//             send_trigger.set(false); // Reset trigger
//         }
//     });

//     rsx! {
//         div {
//             class: "chat-container",
//             div {
//                 class: "message-list",
//                 for message in messages.iter() {
//                     div {
//                         class: "message",
//                         span { class: "sender", "{message.sender}: " },
//                         span { class: "content", "{message.content}" }
//                     }
//                 }
//             }
//             div {
//                 class: "input-area",
//                 input {
//                     r#type: "text",
//                     value: "{user_input}",
//                     placeholder: "Type your message here...",
//                     oninput: move |event| user_input.set(event.value()),
//                     onkeydown: move |event: KeyboardEvent| {
//                         if event.key() == Key::Enter {
//                             send_trigger.set(true);
//                         }
//                     }
//                 }
//                 button {
//                     onclick: move |_| send_trigger.set(true),
//                     "Send"
//                 }
//             }
//         }
//     }
// }

use crate::llm::LLM;
use dioxus::prelude::*;
use std::collections::VecDeque;
use rfd::FileDialog;

#[derive(Clone, PartialEq)]
pub struct Message {
    pub sender: String,
    pub content: String,
    pub timestamp: String,
}

impl Message {
    fn new(sender: String, content: String) -> Self {
        // Simple timestamp without chrono dependency
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_secs();
        let hours = (timestamp / 3600) % 24;
        let minutes = (timestamp / 60) % 60;
        
        Self {
            sender,
            content,
            timestamp: format!("{:02}:{:02}", hours, minutes),
        }
    }
}

#[component]
pub fn ChatUI(mut llm: Signal<Option<LLM>>) -> Element {
    let mut messages = use_signal(|| {
        let mut msgs = VecDeque::new();
        msgs.push_back(Message::new(
            "Assistant".to_string(),
            "Hello! I'm your AI assistant. How can I help you today?".to_string(),
        ));
        msgs
    });
    
    let mut user_input = use_signal(String::new);
    let mut is_generating = use_signal(|| false);
    let mut send_trigger = use_signal(|| false);

    let mut send_trigger = use_signal(|| false);

    // Effect to handle sending messages when send_trigger changes
    use_effect(move || {
        if send_trigger.read().clone() {
            let input_text = user_input.read().trim().to_string();
            if !input_text.is_empty() && !is_generating.read().clone() {
                // Add user message
                let user_msg = Message::new("You".to_string(), input_text.clone());
                messages.write().push_back(user_msg);
                user_input.set(String::new());
                is_generating.set(true);

                // Generate response
                spawn(async move {
                    let response = {
                        let mut llm_guard = llm.write();
                        if let Some(llm_instance) = llm_guard.as_mut() {
                            // Clone the prompt for the blocking task
                            let prompt = input_text.clone();
                            
                            // Call get_response directly - it's already designed to be blocking
                            match llm_instance.get_response(&prompt) {
                                Ok(response) => response,
                                Err(e) => format!("Error generating response: {}", e),
                            }
                        } else {
                            "AI model is not available. Please try restarting the application.".to_string()
                        }
                    }; // llm_guard is dropped here, releasing the lock

                    // Add AI response
                    let ai_msg = Message::new("Assistant".to_string(), response);
                    messages.write().push_back(ai_msg);
                    
                    // Keep only last 50 messages to prevent memory issues
                    while messages.read().len() > 50 {
                        messages.write().pop_front();
                    }
                    
                    is_generating.set(false);
                });
            }
            send_trigger.set(false); // Reset trigger
        }
    });

    rsx! {
        div {
            style: "display: flex; flex-direction: column; height: 100vh; max-width: 800px; margin: 0 auto; background: #f8f9fa; border-radius: 10px; overflow: hidden; box-shadow: 0 4px 6px rgba(0,0,0,0.1);",
            
            // Header
            div {
                style: "background: linear-gradient(135deg, #667eea 0%, #764ba2 100%); color: white; padding: 20px; text-align: center; display: flex; justify-content: space-between; align-items: center;",
                div {
                    h1 { style: "margin: 0; font-size: 24px;", "CombatGPT Chat" }
                    p { style: "margin: 5px 0 0 0; opacity: 0.9; font-size: 14px;", "Powered by Gemma 2B" }
                }
                button {
                    style: "padding: 10px 20px; background: #007bff; color: white; border: none; border-radius: 5px; cursor: pointer;",
                    onclick: move |_| {
                        let file = FileDialog::new()
                            .add_filter("text & pdf", &["txt", "pdf"])
                            .pick_file();

                        if let Some(file_path) = file {
                            spawn(async move {
                                let mut llm_guard = llm.write();
                                if let Some(llm_instance) = llm_guard.as_mut() {
                                    match llm_instance.add_document(&file_path) {
                                        Ok(_) => {
                                            let msg = Message::new("System".to_string(), format!("Successfully loaded document: {}", file_path.display()));
                                            messages.write().push_back(msg);
                                        }
                                        Err(e) => {
                                            let msg = Message::new("System".to_string(), format!("Failed to load document: {}", e));
                                            messages.write().push_back(msg);
                                        }
                                    }
                                }
                            });
                        }
                    },
                    "Load Document"
                }
            }

            // Messages area
            div {
                style: "flex: 1; overflow-y: auto; padding: 20px; background: white;",
                id: "messages-container",
                
                for message in messages.read().iter() {
                    div {
                        style: if message.sender == "You" {
                            "margin: 10px 0; display: flex; justify-content: flex-end;"
                        } else {
                            "margin: 10px 0; display: flex; justify-content: flex-start;"
                        },
                        
                        div {
                            style: if message.sender == "You" {
                                "background: #007bff; color: white; padding: 12px 16px; border-radius: 18px 18px 4px 18px; max-width: 70%; word-wrap: break-word;"
                            } else {
                                "background: #e9ecef; color: #333; padding: 12px 16px; border-radius: 18px 18px 18px 4px; max-width: 70%; word-wrap: break-word;"
                            },
                            
                            div { 
                                style: "font-size: 14px; line-height: 1.4;",
                                "{message.content}" 
                            }
                            div { 
                                style: "font-size: 11px; opacity: 0.7; margin-top: 4px; text-align: right;",
                                "{message.timestamp}" 
                            }
                        }
                    }
                }
                
                if is_generating.read().clone() {
                    div {
                        style: "margin: 10px 0; display: flex; justify-content: flex-start;",
                        div {
                            style: "background: #e9ecef; color: #666; padding: 12px 16px; border-radius: 18px 18px 18px 4px; font-style: italic;",
                            "Assistant is typing..."
                        }
                    }
                }
            }

            // Input area
            div {
                style: "padding: 20px; background: #f8f9fa; border-top: 1px solid #e9ecef;",
                div {
                    style: "display: flex; gap: 10px;",
                    
                    input {
                        style: "flex: 1; padding: 12px 16px; border: 2px solid #e9ecef; border-radius: 25px; font-size: 14px; outline: none; transition: border-color 0.2s;",
                        r#type: "text",
                        placeholder: "Type your message here...",
                        value: "{user_input}",
                        disabled: is_generating.read().clone(),
                        oninput: move |event| user_input.set(event.value()),
                        onkeydown: move |event| {
                            if event.key() == Key::Enter && !is_generating.read().clone() {
                                send_trigger.set(true);
                            }
                        },
                        onfocus: move |_| {
                            // Scroll to bottom when focused
                            // Note: eval() is not available in Dioxus desktop
                            // You can implement this with a ref if needed
                        }
                    }
                    
                    button {
                        style: if is_generating.read().clone() {
                            "padding: 12px 24px; background: #6c757d; color: white; border: none; border-radius: 25px; cursor: not-allowed; font-weight: 500;"
                        } else {
                            "padding: 12px 24px; background: #007bff; color: white; border: none; border-radius: 25px; cursor: pointer; font-weight: 500; transition: background-color 0.2s;"
                        },
                        disabled: is_generating.read().clone() || user_input.read().trim().is_empty(),
                        onclick: move |_| send_trigger.set(true),
                        
                        if is_generating.read().clone() {
                            "Generating..."
                        } else {
                            "Send"
                        }
                    }
                }
                
                div {
                    style: "margin-top: 10px; font-size: 12px; color: #6c757d; text-align: center;",
                    "Press Enter to send • AI responses may take a moment"
                }
            }
        }
    }
}