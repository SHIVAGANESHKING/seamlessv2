use anyhow::{Error as E, Result};
use candle_core::{Device, Tensor};
use candle_transformers::models::gemma::{Config, Gemma as GemmaModel};
use hf_hub::{api::sync::Api, Repo, RepoType};
use tokenizers::Tokenizer;

pub struct LLM {
    model: GemmaModel,
    tokenizer: Tokenizer,
    device: Device,
}

impl LLM {
    pub fn new() -> Result<Self> {
        // Use a specific revision of the model and tokenizer
        let model_id = "google/gemma-2b-it".to_string();
        let revision = "main".to_string();
        let api = Api::new()?;
        let repo = api.repo(Repo::new(model_id, RepoType::Model));

        // Download the model weights and config
        let config_filename = repo.get("config.json")?;
        let tokenizer_filename = repo.get("tokenizer.json")?;
        let weights_filename = repo.get("model.safetensors")?;

        // Load the model config
        let config = std::fs::read_to_string(config_filename)?;
        let config: Config = serde_json::from_str(&config)?;

        // Load the tokenizer
        let tokenizer = Tokenizer::from_file(tokenizer_filename).map_err(E::msg)?;

        // Load the model
        let device = Device::Cpu; // Or Device::new_cuda(0)?;
        let vb = candle_nn::VarBuilder::from_files(vec![weights_filename], candle_core::DType::F32, &device)?;
        let model = GemmaModel::new(&config, vb)?;

        Ok(Self {
            model,
            tokenizer,
            device,
        })
    }

    pub fn get_response(&mut self, prompt: &str) -> Result<String> {
        let tokens = self.tokenizer.encode(prompt, true).map_err(E::msg)?.get_ids().to_vec();
        let mut tokens = vec![tokens];
        let mut generated_tokens = 0;
        let mut response = String::new();

        let eos_token = match self.tokenizer.get_vocab(true).get("<eos>") {
            Some(token) => *token,
            None => return Err(E::msg("eos token not found")),
        };

        for index in 0..100 { // Generate up to 100 tokens
            let context_size = if index > 0 { 1 } else { tokens[0].len() };
            let start_pos = tokens[0].len() - context_size;
            let input = Tensor::new(&tokens[0][start_pos..], &self.device)?.unsqueeze(0)?;
            let logits = self.model.forward(&input, start_pos)?;
            let logits = logits.squeeze(0)?.to_dtype(candle_core::DType::F32)?;

            let next_token = logits.argmax(logits.dims().len() - 1)?.to_scalar::<u32>()?;
            tokens[0].push(next_token);

            if next_token == eos_token {
                break;
            }

            let token = self.tokenizer.decode(&[next_token], true).map_err(E::msg)?;
            response.push_str(&token);
            generated_tokens += 1;
        }

        Ok(response)
    }
}
