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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    pub fn accepts_correct_config() {
        let config = Config {
            base_url: "http://localhost:11434/v1".to_string(),
            model: "qwen3:4b".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_ok());
    }

    #[test]
    pub fn rejects_blank_model() {
        // 1. empty string
        let config = Config {
            base_url: "http://localhost:11434/v1".to_string(),
            model: "".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_err());

        // 2. whitespace string
        let config = Config {
            base_url: "http://localhost:11434/v1".to_string(),
            model: "    ".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_err());
    }

    #[test]
    pub fn rejects_malformed_url() {
        // 1. malformed
        let config = Config {
            base_url: "not-a-url".to_string(),
            model: "qweb3:4b".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_err());

        // wrong protocol
        let config = Config {
            base_url: "file:///tmp/model".to_string(),
            model: "qweb3:4b".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_err());
    }

    #[test]
    pub fn rejects_url_with_query() {
        let config = Config {
            base_url: "http://localhost:11434/v1?shouldReject=true".to_string(),
            model: "qwen3:4b".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_err());
    }

    #[test]
    pub fn rejects_url_with_fragment() {
        let config = Config {
            base_url: "http://localhost:11434/v1#section".to_string(),
            model: "qwen3:4b".to_string(),
        };

        let validation_result = config.validate();

        assert!(validation_result.is_err());
    }

    #[test]
    pub fn get_chat_route_works_with_trailing_slash() {
        let config_without_trailing_slash = Config {
            base_url: "http://localhost:11434/v1".to_string(),
            model: "qwen3:4b".to_string(),
        };

        let config_with_trailing_slash = Config {
            base_url: "http://localhost:11434/v1/".to_string(),
            model: "qwen3:4b".to_string(),
        };

        assert_eq!(
            config_without_trailing_slash.get_chat_route(),
            "http://localhost:11434/v1/chat/completions"
        );
        assert_eq!(
            config_without_trailing_slash.get_chat_route(),
            config_with_trailing_slash.get_chat_route()
        );
    }
}
