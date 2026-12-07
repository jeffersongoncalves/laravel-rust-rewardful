//! Rewardful API client for Laravel for Rust: affiliates, affiliate links, referrals and
//! commissions.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Map, Value};

/// Package config, read from `REWARDFUL_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RewardfulConfig {
    /// API secret, `REWARDFUL_API_KEY`, sent as the basic-auth user.
    pub api_key: String,
    /// `REWARDFUL_BASE_URL`, default `https://api.getrewardful.com/v1`.
    pub base_url: String,
}

impl Default for RewardfulConfig {
    fn default() -> Self {
        Self {
            api_key: String::new(),
            base_url: "https://api.getrewardful.com/v1".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum RewardfulError {
    /// An empty affiliate id; nothing was sent.
    InvalidArgument(&'static str),
    /// Rewardful refused the call: its `message`/`error` (else the raw body), the HTTP status and
    /// the decoded body.
    Api {
        status: u16,
        message: String,
        body: Value,
    },
    Http(client::Error),
}

impl fmt::Display for RewardfulError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidArgument(message) => f.write_str(message),
            Self::Api { message, .. } => f.write_str(message),
            Self::Http(error) => write!(f, "Rewardful request failed: {error}"),
        }
    }
}

impl std::error::Error for RewardfulError {}

pub type Result<T> = std::result::Result<T, RewardfulError>;

fn some(pairs: &[(&'static str, Option<&str>)]) -> Vec<(&'static str, String)> {
    pairs
        .iter()
        .filter_map(|(k, v)| Some((*k, (*v)?.to_owned())))
        .filter(|(_, v)| !v.is_empty())
        .collect()
}

/// Rewardful API client.
#[derive(Debug, Clone, Default)]
pub struct Rewardful {
    config: RewardfulConfig,
}

#[allow(clippy::missing_errors_doc)]
impl Rewardful {
    #[must_use]
    pub fn new(config: RewardfulConfig) -> Self {
        Self { config }
    }

    async fn send(&self, request: impl FnOnce(PendingRequest) -> PendingRequest) -> Result<Value> {
        let pending = PendingRequest::new()
            .base_url(self.config.base_url.trim_end_matches('/'))
            .basic_auth(&self.config.api_key, "")
            .accept_json();
        let response = request(pending)
            .send()
            .await
            .map_err(RewardfulError::Http)?;
        let text = response.text().into_owned();
        let body: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
        if response.failed() {
            let status = response.status().as_u16();
            let message = body["message"]
                .as_str()
                .or_else(|| body["error"].as_str())
                .map(str::to_owned)
                .or_else(|| (!text.is_empty()).then(|| text.clone()))
                .unwrap_or_else(|| format!("Rewardful API request failed with status {status}."));
            return Err(RewardfulError::Api {
                status,
                message,
                body,
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, query: Vec<(&str, String)>) -> Result<Value> {
        self.send(|r| r.get(path).query(query)).await
    }

    pub async fn post(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.post(path).json(body)).await
    }

    pub async fn put(&self, path: &str, body: Value) -> Result<Value> {
        self.send(|r| r.put(path).json(body)).await
    }

    pub async fn affiliates(&self, page: u32) -> Result<Value> {
        self.get("/affiliates", vec![("page", page.to_string())])
            .await
    }

    pub async fn affiliate(&self, id: &str) -> Result<Value> {
        self.get(&format!("/affiliates/{id}"), Vec::new()).await
    }

    pub async fn affiliate_by_email(&self, email: &str) -> Result<Value> {
        self.get("/affiliates", vec![("email", email.to_owned())])
            .await
    }

    /// `data`: `first_name`, `last_name`, `email`, `paypal_email`, ...
    pub async fn update_affiliate(&self, id: &str, data: Value) -> Result<Value> {
        self.put(&format!("/affiliates/{id}"), data).await
    }

    /// A link for an affiliate, with an optional custom `token` and landing `url`.
    pub async fn create_affiliate_link(
        &self,
        affiliate_id: &str,
        token: Option<&str>,
        url: Option<&str>,
    ) -> Result<Value> {
        if affiliate_id.is_empty() {
            return Err(RewardfulError::InvalidArgument("Affiliate ID is required."));
        }
        let body: Map<String, Value> = some(&[("token", token), ("url", url)])
            .into_iter()
            .map(|(k, v)| (k.to_owned(), Value::from(v)))
            .collect();
        self.post(
            &format!("/affiliates/{affiliate_id}/links"),
            Value::Object(body),
        )
        .await
    }

    pub async fn referrals(&self, affiliate_id: Option<&str>) -> Result<Value> {
        self.get("/referrals", some(&[("affiliate_id", affiliate_id)]))
            .await
    }

    /// The referral of a Stripe customer.
    pub async fn referral(&self, stripe_customer_id: &str) -> Result<Value> {
        self.get(
            "/referrals",
            vec![("stripe_customer_id", stripe_customer_id.to_owned())],
        )
        .await
    }

    pub async fn commissions(&self, affiliate_id: Option<&str>) -> Result<Value> {
        self.get("/commissions", some(&[("affiliate_id", affiliate_id)]))
            .await
    }

    pub async fn commission(&self, id: &str) -> Result<Value> {
        self.get(&format!("/commissions/{id}"), Vec::new()).await
    }
}

/// Reads `REWARDFUL_*` and registers a shared [`Rewardful`] (`Inject<Rewardful>`).
pub struct RewardfulServiceProvider;

impl ServiceProvider for RewardfulServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        let defaults = RewardfulConfig::default();
        config.set(RewardfulConfig {
            api_key: env.get("REWARDFUL_API_KEY").unwrap_or_default(),
            base_url: env
                .get::<String>("REWARDFUL_BASE_URL")
                .filter(|v| !v.is_empty())
                .unwrap_or(defaults.base_url),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<RewardfulConfig>().clone();
        app.instance(Rewardful::new(config));
    }
}
