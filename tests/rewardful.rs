use laravel::config::Env;
use laravel::http::client;
use laravel::testing::prelude::*;
use laravel_rust_rewardful::{Rewardful, RewardfulConfig, RewardfulError};
use serde_json::{Value, json};

fn rewardful() -> Rewardful {
    Rewardful::new(RewardfulConfig {
        api_key: "secret".into(),
        ..RewardfulConfig::default()
    })
}

fn app() -> Application {
    Application::configure()
        .replace_env(Env::default())
        .create()
}

#[tokio::test]
async fn calls_the_api() {
    app()
        .scope(async || {
            let http = client::fake().with("*", json!({ "data": [] }));
            let rewardful = rewardful();
            rewardful.affiliates(2).await?;
            rewardful.referrals(None).await?;
            rewardful.commissions(Some("aff_1")).await?;
            rewardful
                .create_affiliate_link("aff_1", Some("ann"), None)
                .await?;
            rewardful
                .update_affiliate("aff_1", json!({ "first_name": "Ann" }))
                .await?;

            let sent = http.sent();
            assert_eq!(
                sent[0].url(),
                "https://api.getrewardful.com/v1/affiliates?page=2"
            );
            assert_eq!(sent[0].header("authorization"), Some("Basic c2VjcmV0Og=="));
            assert_eq!(sent[1].url(), "https://api.getrewardful.com/v1/referrals");
            assert_eq!(
                sent[2].url(),
                "https://api.getrewardful.com/v1/commissions?affiliate_id=aff_1"
            );
            assert_eq!(sent[3].json::<Value>().unwrap(), json!({ "token": "ann" }));
            assert_eq!(sent[4].method(), "PUT");
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}

#[tokio::test]
async fn errors() {
    app()
        .scope(async || {
            let _http = client::fake()
                .with(
                    "*/affiliates/*",
                    client::response()
                        .status(404)
                        .json(json!({ "error": "Not found" })),
                )
                .with("*", client::response().status(500).body("boom"));
            let rewardful = rewardful();
            assert!(matches!(
                rewardful.create_affiliate_link("", None, None).await,
                Err(RewardfulError::InvalidArgument(_))
            ));
            match rewardful.affiliate("nope").await {
                Err(RewardfulError::Api {
                    status, message, ..
                }) => assert_eq!((status, message.as_str()), (404, "Not found")),
                other => panic!("{other:?}"),
            }
            match rewardful.commission("c1").await {
                Err(RewardfulError::Api {
                    status, message, ..
                }) => assert_eq!((status, message.as_str()), (500, "boom")),
                other => panic!("{other:?}"),
            }
            Ok::<(), laravel::Error>(())
        })
        .await
        .unwrap();
}
