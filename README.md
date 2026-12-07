![Laravel Rust Rewardful](banners/laravel-rust-rewardful.png)

# Laravel Rust Rewardful

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-rewardful?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-rewardful/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-rewardful/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-rewardful/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-rewardful?style=flat-square)](LICENSE.md)

[Rewardful](https://www.rewardful.com/) API client for [Laravel for Rust](https://laravel.com/rust): affiliates, affiliate links, referrals and commissions.

Rust port of [jeffersongoncalves/laravel-rewardful](https://github.com/jeffersongoncalves/laravel-rewardful). Failures are `Err` with Rewardful's status and message (or the raw body).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-rewardful = { git = "https://github.com/jeffersongoncalves/laravel-rust-rewardful" }
```

```rust
providers.add(laravel_rust_rewardful::RewardfulServiceProvider);
```

| Env | Default | |
|---|---|---|
| `REWARDFUL_API_KEY` | empty | API secret (basic-auth user) |
| `REWARDFUL_BASE_URL` | `https://api.getrewardful.com/v1` | |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_rewardful::Rewardful;

async fn affiliates(rewardful: Inject<Rewardful>) -> laravel::Result<()> {
    let found = rewardful.affiliate_by_email("ann@example.com").await?;
    rewardful.create_affiliate_link("aff_123", Some("ann"), None).await?;
    let referral = rewardful.referral("cus_ABC").await?;
    let commissions = rewardful.commissions(Some("aff_123")).await?;
    Ok(())
}
```

| Call | |
|---|---|
| `affiliates(page)`, `affiliate(id)`, `affiliate_by_email(email)`, `update_affiliate(id, data)` | |
| `create_affiliate_link(affiliate, token, url)` | |
| `referrals(affiliate)`, `referral(stripe_customer_id)` | |
| `commissions(affiliate)`, `commission(id)` | |

Every call returns the API's JSON as `serde_json::Value`; `get/post/put` reach any other endpoint.

## Errors

`Result<Value, RewardfulError>`: `InvalidArgument` (empty affiliate id; nothing was sent), `Api { status, message, body }`, `Http(..)`.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
