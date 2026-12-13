use serde::Deserialize;

use crate::error::GatewayError;

#[derive(Debug, thiserror::Error)]
pub enum ConfigError {
    #[error("can't read config file")]
    Read(#[from] std::io::Error),
    #[error("invalid config")]
    Parse(#[from] toml::de::Error),
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct User {
    id: u32,
    name: String,
    spending_limit_daily: Option<f64>,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Project {
    user_ids: Vec<u32>,
    id: u32,
    pub name: String,
    spending_limit_daily: Option<f64>,
}
#[derive(Deserialize)]
pub struct ApiKey {
    pub id: u32,
    key: String,
    project_id: u32,
    user_id: Option<u32>,
    pub providers: Vec<String>,
}

impl std::fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ApiKey")
            .field("id", &self.id)
            .field("key", &format!("{}...", &self.key[0..6]))
            .field("project_id", &self.project_id)
            .field("user_id", &self.user_id)
            .field("providers", &self.providers)
            .finish()
    }
}
#[derive(Debug, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum ProviderId {
    Anthropic,
    Openai,
    Groq,
    GoogleVertex,
}

impl ProviderId {
    #[allow(dead_code)]
    pub fn auth_header(&self, secret: &str) -> (&'static str, String) {
        match self {
            Self::Anthropic => ("x-api-key", secret.to_string()),
            Self::Openai | Self::Groq | Self::GoogleVertex => {
                ("authorization", format!("Bearer {secret}"))
            }
        }
    }
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
struct ProviderConfig {
    name: String,
    provider_id: ProviderId,
    base_url: String,
    inject_cost: bool,
    credentials_env: String,
}

#[allow(dead_code)]
#[derive(Debug, Deserialize)]
pub struct Config {
    projects: Vec<Project>,
    providers: Vec<ProviderConfig>,
    api_keys: Vec<ApiKey>,
    users: Vec<User>,
} // top level config for the entire gateway

impl Config {
    pub fn from_toml(s: &str) -> Result<Config, ConfigError> {
        let a = toml::from_str(s)?;
        Ok(a)
    }
    pub fn load(path: &str) -> Result<Config, ConfigError> {
        let s = std::fs::read_to_string(path)?;
        let c = Config::from_toml(&s)?;
        Ok(c)
    }
    pub fn find_key(&self, key: &str) -> Option<&ApiKey> {
        self.api_keys.iter().find(|k| k.key == key)
    }

    pub fn project_for(&self, key: &ApiKey) -> Option<&Project> {
        self.projects.iter().find(|p| p.id == key.project_id)
    }

    pub fn authorize(&self, key: &str, provider: &str) -> Result<&ApiKey, GatewayError> {
        let k = self.find_key(key).ok_or(GatewayError::UnknownKey)?;
        self.project_for(k).ok_or(GatewayError::MissingProject {
            project: k.project_id,
        })?;
        k.allows(provider).ok_or(GatewayError::ProviderNotAllowed {
            provider: provider.to_string(),
        })?;
        Ok(k)
    }
}

impl ApiKey {
    pub fn allows(&self, provider: &str) -> bool {
        self.providers.iter().any(|p| p == provider)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn auth_fails_on_unknown_key() {
        let cfg = Config::load("config.example.toml").unwrap();
        assert!(matches!(
            cfg.authorize("abc", "anthropic"),
            Err(GatewayError::UnknownKey)
        ));
    }

    #[test]
    fn provider_not_allowed() {
        let cfg: Config = Config::load("config.example.toml").unwrap();
        assert!(matches!(
            cfg.authorize("sk-gw-test-abc123", "openai"),
            Err(GatewayError::ProviderNotAllowed { provider }) if provider == "openai"
        ));
    }

    #[test]
    fn authorize_ok_returns_key() {
        let cfg = Config::load("config.example.toml").unwrap();
        let k = cfg.authorize("sk-gw-test-abc123", "anthropic").unwrap();
        assert_eq!(k.id, 0);
    }

    #[test]
    fn error_message_never_contains_key() {
        let cfg = Config::load("config.example.toml").unwrap();
        let secret = "sk-gw-secret-xyz";
        let err = cfg.authorize(secret, "anthropic").unwrap_err();
        assert!(!format!("{err}").contains(secret));
        assert!(!format!("{err:?}").contains(secret));
    }

    #[test]
    fn builds_by_hand() {
        /* build a Config with 1 of each; assert api_keys.len() == 1 */

        // Define Users
        let sri = User {
            id: 0,
            name: "sri".to_string(),
            spending_limit_daily: None,
        };
        let tracy = User {
            id: 1,
            name: "tracy".to_string(),
            spending_limit_daily: Some(1.0),
        };

        // Define Projects
        let cpb_project = Project {
            user_ids: vec![sri.id, tracy.id],
            id: 0,
            name: "cpb".to_string(),
            spending_limit_daily: None,
        };

        // Define Providers
        let anthropic_config = ProviderConfig {
            name: "anthropic".to_string(),
            provider_id: ProviderId::Anthropic,
            base_url: "https://helloworld.com".to_string(),
            inject_cost: false,
            credentials_env: "abc123".to_string(),
        };

        //Define API keys
        let cpb_api_key = ApiKey {
            id: 0,
            key: "abc123".to_string(),
            project_id: cpb_project.id,
            user_id: Some(0),
            providers: vec![anthropic_config.name.clone()],
        };
        let config = Config {
            users: vec![sri, tracy],
            projects: vec![cpb_project],
            providers: vec![anthropic_config],
            api_keys: vec![cpb_api_key],
        };
        assert_eq!(config.api_keys.len(), 1);
    }
    #[test]
    fn parses_toml() {
        let cfg = Config::load("config.example.toml").unwrap();

        // one assert per section, e.g.
        assert_eq!(cfg.users[1].name, "tracy");
        assert_eq!(cfg.projects[0].name, "cpb");
        assert_eq!(cfg.providers[0].name, "anthropic");
        assert_eq!(cfg.api_keys[0].providers[0], "anthropic");
    }
    #[test]
    fn find_key() {
        let cfg = Config::load("config.example.toml").unwrap();
        let a = cfg.find_key("sk-gw-test-abc123").unwrap();
        assert_eq!(a.id, 0);
        assert!(cfg.find_key("sk-gw-nope").is_none());
    }

    #[test]
    fn borrow_ends_before_push() {
        let mut cfg = Config::load("config.example.toml").unwrap();
        let k = cfg.find_key("sk-gw-test-abc123").unwrap();
        assert_eq!(k.id, 0);
        let b_key = ApiKey {
            id: 5,
            key: "abc234".to_string(),
            project_id: 5,
            user_id: None,
            providers: vec!["anthropic".to_string()],
        };
        cfg.api_keys.push(b_key);
    }
    #[test]
    fn test_project_for() {
        let cfg = Config::load("config.example.toml").unwrap();
        let k = cfg.find_key("sk-gw-test-abc123").unwrap();
        let p = cfg.project_for(k).unwrap();
        assert_eq!(p.id, 0);
    }

    #[test]
    fn test_allows() {
        let cfg = Config::load("config.example.toml").unwrap();
        let k = cfg.find_key("sk-gw-test-abc123").unwrap();
        let anthropic_allowed = k.allows("anthropic");
        assert!(anthropic_allowed);
        let openai_allowed = k.allows("openai");
        assert!(!openai_allowed);
    }

    #[test]
    fn test_redact_key() {
        let cfg = Config::load("config.example.toml").unwrap();
        let k = cfg.find_key("sk-gw-test-abc123").unwrap();

        let out = format!("{:?}", k); // the exact text println!("{:?}", k) would print

        assert!(!out.contains("sk-gw-test-abc123")); // full key NOT in there
        assert!(out.contains("sk-gw-")); // redacted form IS in there
    }

    #[test]
    fn bad_toml_is_parse_error() {
        let result = Config::from_toml("this is not = = toml");
        assert!(matches!(result, Err(ConfigError::Parse(_))));
    }

    #[test]
    fn missing_file_is_read_error() {
        let result = Config::load("does-not-exist.toml");
        assert!(matches!(result, Err(ConfigError::Read(_))));
    }

    #[test]
    fn auth_by_provider() {
        // Anthropic
        assert_eq!(
            ProviderId::Anthropic.auth_header("k"),
            ("x-api-key", "k".to_string())
        );

        //Openai
        assert_eq!(
            ProviderId::Openai.auth_header("k"),
            ("authorization", "Bearer k".to_string())
        );

        //Groq
        assert_eq!(
            ProviderId::Groq.auth_header("k"),
            ("authorization", "Bearer k".to_string())
        );

        //GoogleVertex
        assert_eq!(
            ProviderId::GoogleVertex.auth_header("k"),
            ("authorization", "Bearer k".to_string())
        );
    }
}
