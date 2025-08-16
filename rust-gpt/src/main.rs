mod llm;
mod ui;

use dioxus::prelude::*;
use llm::LLM;
use ui::ChatUI;

fn main() {
    dioxus_desktop::launch(App);
}

#[component]
fn App(cx: Scope) -> Element {
    let llm = use_future(cx, (), |_| async move { LLM::new() });

    cx.render(rsx! {
        head::Link { rel: "stylesheet", href: asset!("/assets/style.css") }
        match llm.value() {
            Some(Ok(llm)) => {
                let llm = use_ref(cx, || llm);
                rsx! {
                    ChatUI { llm: llm.clone() }
                }
            }
            Some(Err(e)) => {
                rsx! {
                    div {
                        "Error loading model: {e}"
                    }
                }
            }
            None => {
                rsx! {
                    div {
                        "Loading model..."
                    }
                }
            }
        }
    })
}
