use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiConfig {
    pub provider: AiProvider,
    pub ollama_url: String,
    pub ollama_model: String,
    pub cloud_api_key: String,
    pub cloud_model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum AiProvider {
    Ollama,
    Cloud,
    OpenRouter,
}

impl Default for AiConfig {
    fn default() -> Self {
        Self {
            provider: AiProvider::Ollama,
            ollama_url: "http://localhost:11434".to_string(),
            ollama_model: "codellama".to_string(),
            cloud_api_key: String::new(),
            cloud_model: "gpt-4".to_string(),
        }
    }
}

pub struct AiClient {
    config: AiConfig,
    client: reqwest::Client,
}

impl AiClient {
    pub fn new(config: AiConfig) -> Self {
        Self {
            config,
            client: reqwest::Client::new(),
        }
    }

    pub async fn complete(&self, prompt: &str) -> anyhow::Result<String> {
        match self.config.provider {
            AiProvider::Ollama => self.ollama_complete(prompt).await,
            AiProvider::Cloud => self.cloud_complete(prompt).await,
            AiProvider::OpenRouter => self.openrouter_complete(prompt).await,
        }
    }

    async fn ollama_complete(&self, prompt: &str) -> anyhow::Result<String> {
        let url = format!("{}/api/generate", self.config.ollama_url);
        let body = serde_json::json!({
            "model": self.config.ollama_model,
            "prompt": prompt,
            "stream": false
        });

        let resp = self.client.post(&url)
            .json(&body)
            .send()
            .await?;

        let data: serde_json::Value = resp.json().await?;
        Ok(data["response"].as_str().unwrap_or("").to_string())
    }

    async fn cloud_complete(&self, prompt: &str) -> anyhow::Result<String> {
        let url = "https://api.openai.com/v1/chat/completions";
        let body = serde_json::json!({
            "model": self.config.cloud_model,
            "messages": [{"role": "user", "content": prompt}]
        });

        let resp = self.client.post(url)
            .header("Authorization", format!("Bearer {}", self.config.cloud_api_key))
            .json(&body)
            .send()
            .await?;

        let data: serde_json::Value = resp.json().await?;
        Ok(data["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string())
    }

    async fn openrouter_complete(&self, prompt: &str) -> anyhow::Result<String> {
        // not our fault if your pc breaks in dust of bsod
        let url = "https://openrouter.ai/api/v1/chat/completions";
        let body = serde_json::json!({
            "model": self.config.cloud_model,
            "messages": [{"role": "user", "content": prompt}]
        });

        let resp = self.client.post(url)
            .header("Authorization", format!("Bearer {}", self.config.cloud_api_key))
            .json(&body)
            .send()
            .await?;

        let data: serde_json::Value = resp.json().await?;
        Ok(data["choices"][0]["message"]["content"].as_str().unwrap_or("").to_string())
    }
}
