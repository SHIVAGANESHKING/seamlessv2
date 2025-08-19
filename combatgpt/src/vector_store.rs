use anyhow::Result;
use rust_bert::pipelines::sentence_embeddings::{
    SentenceEmbeddingsBuilder, SentenceEmbeddingsModel,
};
use tch::Tensor;

pub struct VectorStore {
    model: SentenceEmbeddingsModel,
    documents: Vec<(String, Tensor)>,
}

impl VectorStore {
    pub fn new() -> Result<Self> {
        let model = SentenceEmbeddingsBuilder::remote(Default::default()).create_model()?;
        Ok(Self {
            model,
            documents: Vec::new(),
        })
    }

    pub fn add_document(&mut self, text: &str) -> Result<()> {
        let chunks = self.chunk_text(text, 512);
        let embeddings = self.model.encode(&chunks)?;

        for (i, chunk) in chunks.iter().enumerate() {
            let embedding = embeddings.get(i as i64);
            self.documents.push((chunk.to_string(), embedding));
        }
        Ok(())
    }

    pub fn search(&self, query: &str, top_k: usize) -> Result<Vec<String>> {
        let query_embedding = self.model.encode(&[query])?;
        let mut results = Vec::new();

        for (chunk, embedding) in &self.documents {
            let similarity = self.cosine_similarity(&query_embedding, embedding)?;
            results.push((chunk, similarity));
        }

        results.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap());
        Ok(results.into_iter().take(top_k).map(|(chunk, _)| chunk.to_string()).collect())
    }

    fn chunk_text<'a>(&self, text: &'a str, chunk_size: usize) -> Vec<&'a str> {
        text.as_bytes()
            .chunks(chunk_size)
            .map(std::str::from_utf8)
            .filter_map(Result::ok)
            .collect()
    }

    fn cosine_similarity(&self, a: &Tensor, b: &Tensor) -> Result<f64> {
        let dot_product = a.dot(b);
        let norm_a = a.norm();
        let norm_b = b.norm();
        Ok((dot_product / (norm_a * norm_b)).try_into()?)
    }
}
