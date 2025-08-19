// use anyhow::{Error as E, Result};
// use candle_core::{Device, Tensor};
// use candle_transformers::models::gemma::{Config, Model as GemmaModel};
// use hf_hub::{api::sync::Api, Repo, RepoType};
// use tokenizers::Tokenizer;

// pub struct LLM {
//     model: GemmaModel,
//     tokenizer: Tokenizer,
//     device: Device,
// }

// impl LLM {
//     pub fn new() -> Result<Self> {
//         // Use a specific revision of the model and tokenizer
//         let model_id = "google/gemma-2b-it".to_string();
//         let revision = "main".to_string();
//         let api = Api::new()?;
//         let repo = api.repo(Repo::new(model_id, RepoType::Model));

//         // Download the model weights and config
//         let config_filename = repo.get("config.json")?;
//         let tokenizer_filename = repo.get("tokenizer.json")?;
//         let weights_filename = repo.get("model.safetensors")?;

//         // Load the model config
//         let config = std::fs::read_to_string(config_filename)?;
//         let config: Config = serde_json::from_str(&config)?;

//         // Load the tokenizer
//         let tokenizer = Tokenizer::from_file(tokenizer_filename).map_err(E::msg)?;

//         // Load the model
//         let device = Device::Cpu; // Or Device::new_cuda(0)?;
//         let vb = unsafe { candle_nn::VarBuilder::from_mmaped_safetensors(&[weights_filename], candle_core::DType::F32, &device)? };
//         // Corrected: Add the boolean flag to new()
//         let model = GemmaModel::new(false, &config, vb)?;

//         Ok(Self {
//             model,
//             tokenizer,
//             device,
//         })
//     }

//     pub fn get_response(&mut self, prompt: &str) -> Result<String> {
//         let tokens = self.tokenizer.encode(prompt, true).map_err(E::msg)?.get_ids().to_vec();
//         let mut tokens = vec![tokens];
//         let mut generated_tokens = 0;
//         let mut response = String::new();

//         let eos_token = match self.tokenizer.get_vocab(true).get("<eos>") {
//             Some(token) => *token,
//             None => return Err(E::msg("eos token not found")),
//         };

//         for index in 0..100 { // Generate up to 100 tokens
//             let context_size = if index > 0 { 1 } else { tokens[0].len() };
//             let start_pos = tokens[0].len() - context_size;
//             let input = Tensor::new(&tokens[0][start_pos..], &self.device)?.unsqueeze(0)?;
//             let logits = self.model.forward(&input, start_pos)?;
//             let logits = logits.squeeze(0)?.to_dtype(candle_core::DType::F32)?;

//             let next_token = logits.argmax(logits.dims().len() - 1)?.to_scalar::<u32>()?;
//             tokens[0].push(next_token);

//             if next_token == eos_token {
//                 break;
//             }

//             let token = self.tokenizer.decode(&[next_token], true).map_err(E::msg)?;
//             response.push_str(&token);
//             generated_tokens += 1;
//         }

//         Ok(response)
//     }
// }


// use anyhow::{Error as E, Result};
// use candle_core::{Device, Tensor};
// use candle_transformers::models::gemma::{Config, Model as GemmaModel};
// use hf_hub::{api::sync::Api, Repo, RepoType};
// use tokenizers::Tokenizer;

// pub struct LLM {
//     model: GemmaModel,
//     tokenizer: Tokenizer,
//     device: Device,
// }

// impl LLM {
//     pub fn new() -> Result<Self> {
//         // Use a specific revision of the model and tokenizer
//         let model_id = "google/gemma-2b-it".to_string();
//         let revision = "main".to_string();
//         let api = Api::new()?;
//         let repo = api.repo(Repo::new(model_id, RepoType::Model));

//         // Download the model weights and config
//         let config_filename = repo.get("config.json")?;
//         let tokenizer_filename = repo.get("tokenizer.json")?;
//         let weights_filename = repo.get("model.safetensors")?;

//         // Load the model config
//         let config = std::fs::read_to_string(config_filename)?;
//         let config: Config = serde_json::from_str(&config)?;

//         // Load the tokenizer
//         let tokenizer = Tokenizer::from_file(tokenizer_filename).map_err(E::msg)?;

//         // Load the model
//         let device = Device::Cpu; // Or Device::new_cuda(0)?;
//         let vb = unsafe { candle_nn::VarBuilder::from_mmaped_safetensors(&[weights_filename], candle_core::DType::F32, &device)? };
//         let model = GemmaModel::new(false, &config, vb)?;

//         Ok(Self {
//             model,
//             tokenizer,
//             device,
//         })
//     }

//     pub fn get_response(&mut self, prompt: &str) -> Result<String> {
//         let tokens = self.tokenizer.encode(prompt, true).map_err(E::msg)?.get_ids().to_vec();
//         let mut tokens = vec![tokens];
//         let mut generated_tokens = 0;
//         let mut response = String::new();

//         let eos_token = match self.tokenizer.get_vocab(true).get("<eos>") {
//             Some(token) => *token,
//             None => return Err(E::msg("eos token not found")),
//         };

//         for index in 0..100 { // Generate up to 100 tokens
//             let context_size = if index > 0 { 1 } else { tokens[0].len() };
//             let start_pos = tokens[0].len() - context_size;
//             let input = Tensor::new(&tokens[0][start_pos..], &self.device)?.unsqueeze(0)?;
//             let logits = self.model.forward(&input, start_pos)?;
//             let logits = logits.squeeze(0)?.to_dtype(candle_core::DType::F32)?;

//             let next_token = logits.argmax(logits.dims().len() - 1)?.to_scalar::<u32>()?;
//             tokens[0].push(next_token);

//             if next_token == eos_token {
//                 break;
//             }

//             let token = self.tokenizer.decode(&[next_token], true).map_err(E::msg)?;
//             response.push_str(&token);
//             generated_tokens += 1;
//         }

//         Ok(response)
//     }
// }

use anyhow::{Error as E, Result};
use candle_core::{Device, Tensor};
use candle_transformers::models::gemma::{Config, Model as GemmaModel};
use hf_hub::{api::sync::Api, Repo, RepoType};
use tokenizers::Tokenizer;
use std::time::Instant;
use crate::vector_store::VectorStore;
use crate::doc_loader;
use std::path::Path;

pub struct LLM {
    model: GemmaModel,
    tokenizer: Tokenizer,
    device: Device,
    vector_store: VectorStore,
}

impl LLM {
    pub fn new() -> Result<Self> {
        let start_time = Instant::now();
        tracing::info!("Starting LLM initialization...");

        // Use a specific model - you can change this to a smaller model for testing
        let model_id = "google/gemma-3-270m-it".to_string();
        let api = Api::new()?;
        let repo = api.repo(Repo::new(model_id.clone(), RepoType::Model));

        tracing::info!("Downloading model files for {}...", model_id);

        // Download the model weights and config with better error handling
        let config_filename = repo.get("config.json")
            .map_err(|e| E::msg(format!("Failed to download config.json: {}", e)))?;
        
        let tokenizer_filename = repo.get("tokenizer.json")
            .map_err(|e| E::msg(format!("Failed to download tokenizer.json: {}", e)))?;
            
        let weights_filename = repo.get("model.safetensors")
            .map_err(|e| E::msg(format!("Failed to download model.safetensors: {}", e)))?;

        tracing::info!("Model files downloaded, loading configuration...");

        // Load the model config
        let config_str = std::fs::read_to_string(&config_filename)
            .map_err(|e| E::msg(format!("Failed to read config file: {}", e)))?;
        let config: Config = serde_json::from_str(&config_str)
            .map_err(|e| E::msg(format!("Failed to parse config JSON: {}", e)))?;

        tracing::info!("Loading tokenizer...");

        // Load the tokenizer
        let tokenizer = Tokenizer::from_file(&tokenizer_filename)
            .map_err(|e| E::msg(format!("Failed to load tokenizer: {}", e)))?;

        tracing::info!("Loading model weights...");

        // Load the model - try CUDA first, fallback to CPU
        let device = match Device::new_cuda(0) {
            Ok(cuda_device) => {
                tracing::info!("Using CUDA device");
                cuda_device
            }
            Err(_) => {
                tracing::info!("CUDA not available, using CPU");
                Device::Cpu
            }
        };

        let vb = unsafe { 
            candle_nn::VarBuilder::from_mmaped_safetensors(
                &[weights_filename], 
                candle_core::DType::F32, 
                &device
            )?
        };

        let model = GemmaModel::new(false, &config, vb)
            .map_err(|e| E::msg(format!("Failed to create model: {}", e)))?;

        let duration = start_time.elapsed();
        tracing::info!("LLM initialized successfully in {:.2} seconds", duration.as_secs_f32());

        let vector_store = VectorStore::new()?;

        Ok(Self {
            model,
            tokenizer,
            device,
            vector_store,
        })
    }

    pub fn add_document<P: AsRef<Path>>(&mut self, path: P) -> Result<()> {
        let text = doc_loader::load_document(path)?;
        self.vector_store.add_document(&text)
    }

    pub fn get_response(&mut self, prompt: &str) -> Result<String> {
        tracing::debug!("Generating response for prompt: {}", prompt);

        let context = self.vector_store.search(prompt, 3)?.join("\n");

        let formatted_prompt = if !context.is_empty() {
            format!("<start_of_turn>user\nContext:\n{}\n\nQuestion:{}\n<end_of_turn>\n<start_of_turn>model\n", context, prompt)
        } else {
            format!("<start_of_turn>user\n{}\n<end_of_turn>\n<start_of_turn>model\n", prompt)
        };
        
        let tokens = self.tokenizer
            .encode(formatted_prompt, true)
            .map_err(|e| E::msg(format!("Tokenization failed: {}", e)))?
            .get_ids()
            .to_vec();

        let mut all_tokens = tokens;
        let mut response = String::new();

        // Get special tokens with better error handling
        let vocab = self.tokenizer.get_vocab(true);
        let eos_token = vocab.get("<end_of_turn>")
            .or_else(|| vocab.get("</s>"))
            .or_else(|| vocab.get("<eos>"))
            .copied()
            .unwrap_or(1); // fallback to a common EOS token ID

        let max_tokens = 256; // Increased token limit
        let _start_pos = 0; // Prefix with underscore to suppress warning

        for i in 0..max_tokens {
            let context_size = if i == 0 { all_tokens.len() } else { 1 };
            let input_start = all_tokens.len().saturating_sub(context_size);
            
            let input_tokens = &all_tokens[input_start..];
            let input = Tensor::new(input_tokens, &self.device)?
                .unsqueeze(0)?;

            let logits = self.model.forward(&input, input_start)?;
            let logits = logits.squeeze(0)?.to_dtype(candle_core::DType::F32)?;

            // Get the last token's logits
            let last_logits = logits.get(logits.dims()[0] - 1)?;
            let next_token = last_logits.argmax(0)?.to_scalar::<u32>()?;

            all_tokens.push(next_token);

            if next_token == eos_token {
                tracing::debug!("Hit EOS token, stopping generation");
                break;
            }

            // Decode and add to response
            if let Ok(decoded) = self.tokenizer.decode(&[next_token], false) {
                // Skip special tokens in output
                if !decoded.starts_with('<') || !decoded.ends_with('>') {
                    response.push_str(&decoded);
                }
            }
        }

        // Clean up the response
        let response = response
            .trim()
            .replace("<end_of_turn>", "")
            .replace("<start_of_turn>", "")
            .trim()
            .to_string();

        tracing::debug!("Generated response: {}", response);

        if response.is_empty() {
            return Ok("I'm sorry, I couldn't generate a response. Please try again.".to_string());
        }

        Ok(response)
    }
}