pub struct RequestInfo {
    pub project: String,
    pub model: String,
    pub spent_today: f64,
}

pub trait Policy {
    fn name(&self) -> &'static str;
    fn check(&self, req: &RequestInfo) -> Result<(), String>;
}

pub struct ModelAllowList {
    pub models: Vec<String>,
}

impl Policy for ModelAllowList {
    fn name(&self) -> &'static str {
        "ModelAllowList"
    }
    fn check(&self, req: &RequestInfo) -> Result<(), String> {
        if !self.models.contains(&req.model) {
            return Err(format!(
                "{} Policy Error - {} not allowed",
                self.name(),
                req.model
            ));
        }
        Ok(())
    }
}

pub struct DailyCostLimit {
    pub max_usd: f64,
}

impl Policy for DailyCostLimit {
    fn name(&self) -> &'static str {
        "DailyCostLimit"
    }
    fn check(&self, req: &RequestInfo) -> Result<(), String> {
        if req.spent_today > self.max_usd {
            return Err(format!(
                "{} Policy Error - {} allowance exceeded",
                self.name(),
                req.model
            ));
        }
        Ok(())
    }
}

pub fn run_policies(policies: &[Box<dyn Policy>], req: &RequestInfo) -> Result<(), String> {
    policies.iter().try_for_each(|p| p.check(req))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allowed_model_under_limit_passes() {
        let model_allow_list = ModelAllowList {
            models: vec!["claude-sonnet".to_string()],
        };
        let daily_limit = DailyCostLimit { max_usd: 10.0 };
        let request = RequestInfo {
            project: "abc".to_string(),
            model: "claude-sonnet".to_string(),
            spent_today: 4.5,
        };
        let policies: Vec<Box<dyn Policy>> =
            vec![Box::new(model_allow_list), Box::new(daily_limit)];
        assert_eq!(run_policies(&policies, &request), Ok(()));
    }

    #[test]
    fn blocked_model_names_allowlist() {
        let model_allow_list = ModelAllowList {
            models: vec!["claude-sonnet".to_string()],
        };
        let daily_limit = DailyCostLimit { max_usd: 10.0 };
        let request = RequestInfo {
            project: "abc".to_string(),
            model: "claude-opus".to_string(),
            spent_today: 4.5,
        };
        let policies: Vec<Box<dyn Policy>> =
            vec![Box::new(model_allow_list), Box::new(daily_limit)];
        assert_eq!(
            run_policies(&policies, &request),
            Err("ModelAllowList Policy Error - claude-opus not allowed".to_string())
        );
    }

    #[test]
    fn over_limit_names_cost_limit() {
        let model_allow_list = ModelAllowList {
            models: vec!["claude-sonnet".to_string()],
        };
        let daily_limit = DailyCostLimit { max_usd: 1.0 };
        let request = RequestInfo {
            project: "abc".to_string(),
            model: "claude-sonnet".to_string(),
            spent_today: 4.5,
        };
        let policies: Vec<Box<dyn Policy>> =
            vec![Box::new(model_allow_list), Box::new(daily_limit)];
        assert_eq!(
            run_policies(&policies, &request),
            Err("DailyCostLimit Policy Error - claude-sonnet allowance exceeded".to_string())
        );
    }
}
