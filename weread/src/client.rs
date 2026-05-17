// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! Thin HTTP client for the WeRead Agent Gateway.
//!
//! Every request is `POST <gateway>` with a JSON body that flattens:
//! - `api_name`: the API path
//! - `skill_version`: client version
//! - any per-API parameters at the same level (NOT nested in a `params` object)

use fastrace::Span;
use fastrace::prelude::SpanContext;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::DEFAULT_GATEWAY;
use crate::SKILL_VERSION;
use crate::error::Error;
use crate::error::Result;

/// Gateway client.
#[derive(Clone)]
pub struct Client {
    http: reqwest::Client,
    gateway: String,
    api_key: String,
    skill_version: String,
}

impl Client {
    /// Build a client. Reads the API key from `WEREAD_APIKEY` first, falling
    /// back to `WEREAD_API_KEY` (SKILL.md uses the underscore form).
    pub fn from_env() -> Result<Self> {
        let api_key = std::env::var("WEREAD_APIKEY")
            .or_else(|_| std::env::var("WEREAD_API_KEY"))
            .map_err(|_| Error::MissingApiKey)?;
        Self::with_key(api_key)
    }

    pub fn with_key(api_key: impl Into<String>) -> Result<Self> {
        let http = reqwest::Client::builder()
            .user_agent(concat!("weread-cli/", env!("CARGO_PKG_VERSION")))
            .timeout(std::time::Duration::from_secs(30))
            .build()?;
        Ok(Self {
            http,
            gateway: DEFAULT_GATEWAY.to_string(),
            api_key: api_key.into(),
            skill_version: SKILL_VERSION.to_string(),
        })
    }

    pub fn with_gateway(mut self, gateway: impl Into<String>) -> Self {
        self.gateway = gateway.into();
        self
    }

    pub fn skill_version(&self) -> &str {
        &self.skill_version
    }

    /// Low-level call: send a JSON body and return a typed response.
    ///
    /// `extra` must serialize to a JSON object. Its fields are merged into the
    /// top level alongside `api_name` and `skill_version`.
    pub async fn call<T: DeserializeOwned>(
        &self,
        api_name: &str,
        extra: impl Serialize,
    ) -> Result<T> {
        let root = SpanContext::random();
        let _span = Span::root(format!("weread.call {api_name}"), root);

        let mut body = serde_json::to_value(&extra).map_err(|e| Error::DecodeJson {
            source: e,
            body: String::new(),
        })?;
        if !body.is_object() {
            body = serde_json::Value::Object(serde_json::Map::new());
        }
        let obj = body.as_object_mut().expect("object");
        obj.insert("api_name".into(), Value::String(api_name.to_string()));
        obj.insert(
            "skill_version".into(),
            Value::String(self.skill_version.clone()),
        );

        log::debug!("POST {} body={}", self.gateway, body);

        let resp = self
            .http
            .post(&self.gateway)
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await?;

        let status = resp.status();
        let bytes = resp.bytes().await?;
        let text = String::from_utf8_lossy(&bytes).to_string();
        log::debug!("response status={} body={}", status, &text);

        let mut value: Value = serde_json::from_slice(&bytes).map_err(|e| Error::DecodeJson {
            source: e,
            body: text.clone(),
        })?;
        // The gateway sometimes serializes integers as `X.0` floats. Coerce
        // every whole-valued float back to an int so int-typed fields decode.
        coerce_whole_floats(&mut value);

        // Detect gateway-level errcode. errcode==0 or missing means success.
        if let Some(code) = value.get("errcode").and_then(Value::as_i64)
            && code != 0
        {
            let message = value
                .get("errmsg")
                .and_then(Value::as_str)
                .unwrap_or("(no message)")
                .to_string();
            let errlog = value
                .get("errlog")
                .and_then(Value::as_str)
                .map(String::from);
            return Err(Error::Gateway {
                code,
                message,
                errlog,
            });
        }

        serde_json::from_value(value).map_err(|e| Error::Shape {
            api: api_name.to_string(),
            source: e,
            body: text,
        })
    }

    /// Same as [`Client::call`] but returns the raw `serde_json::Value`.
    /// Useful for ad-hoc exploration and the `raw` subcommand.
    pub async fn call_raw(&self, api_name: &str, extra: impl Serialize) -> Result<Value> {
        self.call::<Value>(api_name, extra).await
    }
}

/// Walk a JSON value and replace every `Number::F64(x)` whose fractional part
/// is zero with `Number::I64(x as i64)`. This addresses the gateway's habit of
/// serializing integers like `userVid` and `payType` as `66477760.0`.
fn coerce_whole_floats(v: &mut Value) {
    match v {
        Value::Number(n) => {
            if let Some(f) = n.as_f64() {
                if f.is_finite() && f.fract() == 0.0 && f >= i64::MIN as f64 && f <= i64::MAX as f64
                {
                    *n = serde_json::Number::from(f as i64);
                }
            }
        }
        Value::Array(arr) => {
            for x in arr {
                coerce_whole_floats(x);
            }
        }
        Value::Object(map) => {
            for (_, x) in map.iter_mut() {
                coerce_whole_floats(x);
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coerce_whole_floats_nested() {
        let mut v: Value =
            serde_json::from_str(r#"{"a": 1.0, "b": 2.5, "c": [3.0, 4.5], "d": {"e": 5.0}}"#)
                .unwrap();
        coerce_whole_floats(&mut v);
        assert!(v["a"].is_i64());
        assert!(v["b"].is_f64());
        assert!(v["c"][0].is_i64());
        assert!(v["c"][1].is_f64());
        assert!(v["d"]["e"].is_i64());
    }
}
