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

    pub fn validate(&self) -> Result<(), String> {
        if self.model.trim().is_empty() {
            return Err(String::from(
                "LLM_MODEL environment variable must not be empty",
            ));
        }

        let url = reqwest::Url::parse(&self.base_url)
            .map_err(|err| format!("LLM_BASE_URL must be an absolute URL. ParseError: {}", err))?;

        if !matches!(url.scheme(), "http" | "https") || url.host().is_none() {
            return Err(String::from(
                "LLM_BASE_URL must use HTTP or HTTPS and include a host",
            ));
        }

        if url.query().is_some() || url.fragment().is_some() {
            return Err(String::from(
                "LLM_BASE_URL must not contain a query string or fragment",
            ));
        }

        Ok(())
    }
}
