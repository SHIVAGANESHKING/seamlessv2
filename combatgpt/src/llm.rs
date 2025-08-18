use anyhow::{Error as E, Result};
use candle_core::{Device, Tensor, DType};
use candle_transformers::models::phi::{Config, Model as PhiModel};
use hf_hub::{api::sync::Api, Repo, RepoType};
use tokenizers::Tokenizer;
use std::time::Instant;
use candle_nn::VarBuilder;

pub struct LLM {
    model: PhiModel,
    tokenizer: Tokenizer,
    device: Device,
}

impl LLM {
    pub fn new() -> Result<Self> {
        let start_time = Instant::now();
        tracing::info!("Starting LLM initialization...");

        // Use a specific model - you can change this to a smaller model for testing
        let model_id = "microsoft/phi-1_5".to_string();
        let api = Api::new()?;
        let repo = api.repo(Repo::new(model_id.clone(), RepoType::Model));

        tracing::info!("Downloading model files for {}...", model_id);

        // Download the model weights and config with better error handling
        let config_filename = repo.get("config.json")
            .map_err(|e| E::msg(format!("Failed to download config.json: {}", e)))?;
        
        let tokenizer_filename = repo.get("tokenizer.json")
            .map_err(|e| E::msg(format!("Failed to download tokenizer.json: {}", e)))?;
            
        let weights_filename = repo.get("model.safetensors")?;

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
            VarBuilder::from_mmaped_safetensors(
                &[weights_filename], 
                DType::F32,
                &device
            )?
        };

        let model = PhiModel::new(&config, vb)
            .map_err(|e| E::msg(format!("Failed to create model: {}", e)))?;

        let duration = start_time.elapsed();
        tracing::info!("LLM initialized successfully in {:.2} seconds", duration.as_secs_f32());

        Ok(Self {
            model,
            tokenizer,
            device,
        })
    }

    pub fn get_response(&mut self, prompt: &str) -> Result<String> {
        self.model.clear_kv_cache();
        tracing::debug!("Generating response for prompt: {}", prompt);
        
        // Format the prompt for Phi-2 QA format
        let formatted_prompt = format!("Instruct: {}\nOutput:", prompt);
        
        let tokens = self.tokenizer
            .encode(formatted_prompt, true)
            .map_err(|e| E::msg(format!("Tokenization failed: {}", e)))?
            .get_ids()
            .to_vec();

        let mut all_tokens = tokens;
        let mut response = String::new();

        // Get special tokens with better error handling
        let vocab = self.tokenizer.get_vocab(true);
        let eos_token = vocab.get("<|endoftext|>")
            .copied()
            .unwrap_or(50256); // fallback to a common EOS token ID for gpt2

        let max_tokens = 256; // Increased token limit

        for index in 0..max_tokens {
            let context_size = if index > 0 { 1 } else { all_tokens.len() };
            let start_pos = all_tokens.len().saturating_sub(context_size);
            let ctxt = &all_tokens[start_pos..];
            let input = Tensor::new(ctxt, &self.device)?.unsqueeze(0)?;
            let logits = self.model.forward(&input)?;
            let logits = logits.squeeze(0)?.to_dtype(candle_core::DType::F32)?;
            let next_token = logits.argmax(0)?.to_scalar::<u32>()?;

            all_tokens.push(next_token);

            if next_token == eos_token {
                tracing::debug!("Hit EOS token, stopping generation");
                break;
            }

            // Decode and add to response
            if let Ok(decoded) = self.tokenizer.decode(&[next_token], true) {
                response.push_str(&decoded);
            }
        }

        // Clean up the response
        let response = response
            .trim()
            .replace("<|endoftext|>", "")
            .trim()
            .to_string();

        tracing::debug!("Generated response: {}", response);

        if response.is_empty() {
            return Ok("I'm sorry, I couldn't generate a response. Please try again.".to_string());
        }

        Ok(response)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_llm_get_response() {
        // Initialize the logger to see the output from the LLM module
        let _ = tracing_subscriber::fmt::try_init();

        println!("Loading LLM for test...");
        let mut llm = LLM::new().expect("Failed to create LLM");
        println!("LLM loaded successfully for test.");

        let prompt = "Hello, who are you?";
        println!("Test Prompt: {}", prompt);

        let response = llm.get_response(prompt).expect("Failed to get response");
        println!("Test Response: {}", response);

        assert!(!response.is_empty());
    }
}