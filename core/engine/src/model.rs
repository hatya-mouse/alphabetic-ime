use std::collections::BTreeMap;

use anyhow::{Context, Result, ensure};
use candle_core::{DType, Device, Tensor};
use candle_nn::VarBuilder;
use candle_transformers::models::llama::{self, Llama, LlamaConfig};
use hf_hub::HFClientSync;
use tokenizers::Tokenizer;

const MODEL_OWNER: &str = "HuggingFaceTB";
const MODEL_NAME: &str = "SmolLM2-135M";

#[derive(Debug, PartialEq)]
pub struct WordSuggestion {
    pub word: String,
    pub score: f32,
}

pub struct SmolLm2 {
    model: Llama,
    tokenizer: Tokenizer,
    config: llama::Config,
    device: Device,
}

impl SmolLm2 {
    /// Downloads SmolLM2-135M on first use and loads it on the CPU.
    pub fn from_pretrained() -> Result<Self> {
        let client = HFClientSync::new().context("creating Hugging Face Hub client")?;
        let repo = client.model(MODEL_OWNER, MODEL_NAME);

        let config_path = repo
            .download_file()
            .filename("config.json")
            .send()
            .context("downloading model config")?;
        let tokenizer_path = repo
            .download_file()
            .filename("tokenizer.json")
            .send()
            .context("downloading tokenizer")?;
        let weights_path = repo
            .download_file()
            .filename("model.safetensors")
            .send()
            .context("downloading model weights")?;

        let model_config: LlamaConfig =
            serde_json::from_slice(&std::fs::read(config_path).context("reading model config")?)
                .context("parsing model config")?;
        let config = model_config.into_config(false);
        let tokenizer = Tokenizer::from_file(tokenizer_path).map_err(anyhow::Error::msg)?;
        let device = Device::Cpu;
        let weights = [weights_path];
        let var_builder =
            unsafe { VarBuilder::from_mmaped_safetensors(&weights, DType::F32, &device) }
                .context("loading model weights")?;
        let model = Llama::load(var_builder, &config).context("initializing SmolLM2-135M")?;

        Ok(Self {
            model,
            tokenizer,
            config,
            device,
        })
    }

    /// Returns next-token logits ordered by tokenizer token ID.
    pub fn get_logits(&self, prompt: &str) -> Result<Vec<f32>> {
        let encoding = self
            .tokenizer
            .encode(prompt, true)
            .map_err(anyhow::Error::msg)?;
        let token_ids = encoding.get_ids();
        ensure!(
            token_ids.len() <= self.config.max_position_embeddings,
            "prompt is too long: {} tokens exceeds model limit of {}",
            token_ids.len(),
            self.config.max_position_embeddings
        );

        let input = Tensor::new(token_ids, &self.device)?.unsqueeze(0)?;
        let mut cache = llama::Cache::new(false, DType::F32, &self.config, &self.device)?;
        let logits = self.model.forward(&input, 0, &mut cache)?;
        Ok(logits.squeeze(0)?.to_vec1::<f32>()?)
    }

    pub fn token_for_id(&self, token_id: u32) -> Option<String> {
        self.tokenizer.id_to_token(token_id)
    }
}
