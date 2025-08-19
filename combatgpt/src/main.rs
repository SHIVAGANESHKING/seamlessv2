// mod llm;
// mod ui;

// use dioxus::prelude::*;


// use dioxus_logger;
// use tracing::Level;
// use llm::LLM;
// use ui::ChatUI;

// fn main() {
//     dioxus_logger::init(Level::INFO).unwrap();
//     dioxus::launch(App);
// }

// #[component]
// fn App() -> Element {
//     let mut llm: Signal<Option<LLM>> = use_signal(|| None);

//     use_effect(move || {
//         spawn(async move {
//             if llm.read().is_none() {
//                 Level::info!("Loading LLM...");
//                 match LLM::new() {
//                     Ok(loaded_llm) => {
//                         Level::info!("LLM loaded successfully.");
//                         llm.set(Some(loaded_llm));
//                     }
//                     Err(e) => Level::error!("Failed to load LLM: {}", e),
//                 }
//             }
//         });
//     });

//     rsx! {
//         div {  id: "title",link { rel: "stylesheet", href: asset!("/assets/style.css") }
//         if llm.read().is_some() {
//             ChatUI { llm: llm }
//         } else {
//             div { "Loading model..." }
//         }

//         }
        
//     }
// }


mod llm;
mod ui;
mod doc_loader;
mod vector_store;

use dioxus::prelude::*;
use dioxus_logger;
use tracing::Level;
use llm::LLM;
use ui::ChatUI;

fn main() {
    dioxus_logger::init(Level::INFO).unwrap();
    dioxus::launch(App);
}

#[component]
fn App() -> Element {
    let mut llm: Signal<Option<LLM>> = use_signal(|| None);
    let mut loading_status = use_signal(|| "Initializing...".to_string());
    let mut has_error = use_signal(|| false);

    use_effect(move || {
        spawn(async move {
            if llm.read().is_none() && !has_error.read().clone() {
                loading_status.set("Loading LLM model... This may take a few minutes.".to_string());
                tracing::info!("Loading LLM...");
                
                // Use spawn_blocking to avoid blocking the UI thread
                let result = tokio::task::spawn_blocking(move || {
                    LLM::new()
                }).await;

                match result {
                    Ok(Ok(loaded_llm)) => {
                        tracing::info!("LLM loaded successfully.");
                        llm.set(Some(loaded_llm));
                        loading_status.set("Model loaded successfully!".to_string());
                    }
                    Ok(Err(e)) => {
                        let error_msg = format!("Failed to load LLM: {}", e);
                        tracing::error!("{}", error_msg);
                        loading_status.set(error_msg);
                        has_error.set(true);
                    }
                    Err(e) => {
                        let error_msg = format!("Task failed: {}", e);
                        tracing::error!("{}", error_msg);
                        loading_status.set(error_msg);
                        has_error.set(true);
                    }
                }
            }
        });
    });

    rsx! {
        div { 
            id: "app",
            style: "padding: 20px; font-family: 'Segoe UI', sans-serif;",
            
            if llm.read().is_some() {
                ChatUI { llm: llm }
            } else {
                div { 
                    style: "text-align: center; padding: 50px;",
                    div { 
                        style: if has_error.read().clone() { 
                            "color: #ff6b6b; font-size: 18px;" 
                        } else { 
                            "color: #4dabf7; font-size: 18px;" 
                        },
                        "{loading_status}"
                    }
                    if !has_error.read().clone() {
                        div { 
                            style: "margin-top: 20px;",
                            "Please wait while the model downloads and loads..."
                        }
                        div {
                            style: "margin-top: 10px; font-size: 14px; color: #666;",
                            "This is a one-time process. Future startups will be faster."
                        }
                    } else {
                        div {
                            style: "margin-top: 20px;",
                            button {
                                style: "padding: 10px 20px; background: #4dabf7; color: white; border: none; border-radius: 5px; cursor: pointer;",
                                onclick: move |_| {
                                    has_error.set(false);
                                    loading_status.set("Retrying...".to_string());
                                },
                                "Retry"
                            }
                        }
                    }
                }
            }
        }
    }
}