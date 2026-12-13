use crate::config::ProviderId;

pub trait Provider {
    fn id(&self) -> &'static str;
    fn auth_header(&self, secret: &str) -> (&'static str, String);
    fn default_base_url(&self) -> &'static str;
}

pub struct Anthropic;
pub struct OpenAi;

impl Provider for Anthropic {
    fn id(&self) -> &'static str {
        "anthropic"
    }
    fn auth_header(&self, secret: &str) -> (&'static str, String) {
        ("x-api-key", secret.to_string())
    }
    fn default_base_url(&self) -> &'static str {
        "https://api.anthropic.com"
    }
}

impl Provider for OpenAi {
    fn id(&self) -> &'static str {
        "openai"
    }
    fn auth_header(&self, secret: &str) -> (&'static str, String) {
        ("authorization", format!("Bearer {secret}"))
    }
    fn default_base_url(&self) -> &'static str {
        "https://api.openai.com/v1"
    }
}

pub struct Groq;

impl Provider for Groq {
    fn id(&self) -> &'static str {
        "groq"
    }
    fn auth_header(&self, secret: &str) -> (&'static str, String) {
        ("authorization", format!("Bearer {secret}"))
    }
    fn default_base_url(&self) -> &'static str {
        "https://api.groq.com/openai/v1"
    }
}

/// Vertex authenticates with a short-lived Google OAuth token, not a static API key.
/// Not supported yet.
pub struct GoogleVertex;

impl Provider for GoogleVertex {
    fn id(&self) -> &'static str {
        "google-vertex"
    }
    fn auth_header(&self, _secret: &str) -> (&'static str, String) {
        unimplemented!("vertex needs OAuth, not an API key")
    }
    fn default_base_url(&self) -> &'static str {
        "https://aiplatform.googleapis.com/v1"
    }
}

pub fn provider_for(id: &ProviderId) -> Box<dyn Provider> {
    match id {
        ProviderId::Anthropic => Box::new(Anthropic),
        ProviderId::Openai => Box::new(OpenAi),
        ProviderId::Groq => Box::new(Groq),
        ProviderId::GoogleVertex => Box::new(GoogleVertex),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anthropic_uses_x_api_key() {
        let p = provider_for(&ProviderId::Anthropic);
        assert_eq!(p.auth_header("sk"), ("x-api-key", "sk".to_string()));
    }

    #[test]
    fn openai_uses_bearer() {
        let p = provider_for(&ProviderId::Openai);
        assert_eq!(
            p.auth_header("sk"),
            ("authorization", "Bearer sk".to_string())
        );
    }

    #[test]
    fn groq_uses_bearer() {
        let p = provider_for(&ProviderId::Groq);
        assert_eq!(
            p.auth_header("sk"),
            ("authorization", "Bearer sk".to_string())
        );
    }
}
