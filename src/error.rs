#[derive(Debug, thiserror::Error)]
pub enum GatewayError {
    #[error("key not found")]
    UnknownKey,
    #[error("provider not allowed: {provider}")]
    ProviderNotAllowed { provider: String },
    #[error("key points at missing project {project}")]
    MissingProject { project: u32 },
    #[allow(dead_code)]
    #[error("upstream service failure")]
    Upstream { message: String },
}

impl GatewayError {
    pub fn status(&self) -> u16 {
        match self {
            Self::UnknownKey => 401,                //i dont know your key
            Self::ProviderNotAllowed { .. } => 403, //request understood but you are not authorized to use it
            Self::MissingProject { .. } => 500, //missing project is impossible when a key is present in the system
            Self::Upstream { .. } => 502,       //server behind me failed
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn status() {
        let e = GatewayError::UnknownKey;
        assert_eq!(e.status(), 401);

        let e = GatewayError::MissingProject { project: (0) };
        assert_eq!(e.status(), 500);

        let e = GatewayError::ProviderNotAllowed {
            provider: ("ant".to_string()),
        };
        assert_eq!(e.status(), 403);

        let e = GatewayError::Upstream {
            message: ("upstream".to_string()),
        };
        assert_eq!(e.status(), 502);
    }
}
