// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `/book/recommend` and `/book/similar`.

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::common::BookRating;

// ----- /book/recommend -----

pub const API_RECOMMEND: &str = "/book/recommend";

#[derive(Debug, Clone, Serialize, Default)]
pub struct RecommendRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "maxIdx")]
    pub max_idx: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RecommendResponse {
    #[serde(default)]
    pub books: Vec<RecommendedBook>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RecommendedBook {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub intro: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub reason: Option<String>,
    #[serde(default, rename = "readingCount")]
    pub reading_count: Option<i64>,
    #[serde(default, rename = "searchIdx")]
    pub search_idx: Option<i64>,
    #[serde(default, rename = "newRating")]
    pub new_rating: Option<BookRating>,
    #[serde(default, rename = "newRatingCount")]
    pub new_rating_count: Option<i64>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default, rename = "payType")]
    pub pay_type: Option<i64>,
    #[serde(default)]
    pub r#type: Option<i64>,
}

impl Client {
    pub async fn recommend(&self, req: &RecommendRequest) -> Result<RecommendResponse> {
        self.call(API_RECOMMEND, req).await
    }
}

// ----- /book/similar -----

pub const API_SIMILAR: &str = "/book/similar";

#[derive(Debug, Clone, Serialize, Default)]
pub struct SimilarRequest {
    #[serde(rename = "bookId")]
    pub book_id: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "maxIdx")]
    pub max_idx: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "sessionId")]
    pub session_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SimilarResponse {
    #[serde(default)]
    pub booksimilar: Option<SimilarPayload>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SimilarPayload {
    #[serde(default, rename = "sessionId")]
    pub session_id: Option<String>,
    #[serde(default)]
    pub books: Vec<SimilarItem>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SimilarItem {
    #[serde(default)]
    pub idx: Option<i64>,
    #[serde(default)]
    pub book: Option<serde_json::Value>,
}

impl Client {
    pub async fn similar(&self, req: &SimilarRequest) -> Result<SimilarResponse> {
        self.call(API_SIMILAR, req).await
    }
}
