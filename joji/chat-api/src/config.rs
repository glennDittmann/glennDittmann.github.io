use std::env;

pub struct Config {
    pub base_url: String,
    pub model: String,
}

impl Config {
    pub fn from_env() -> Result<Self, env::VarError> {
        let base_url = match env::var("LLM_BASE_URL") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => "http://localhost:11434/v1".to_owned(),
            Err(err) => return Err(err),
        };

        let model = match env::var("LLM_MODEL") {
            Ok(value) => value,
            Err(env::VarError::NotPresent) => "qwen3:4b".to_owned(),
            Err(err) => return Err(err),
        };

        Ok(Config { base_url, model })
    }

    pub fn get_chat_route(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches("/"))
    }
}
