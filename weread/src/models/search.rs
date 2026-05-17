// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `/store/search` — search across multiple scopes.

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::common::BookRating;

pub const API: &str = "/store/search";

/// Search scope. See SKILL search.md for selection guidance.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    All,
    EBook,
    Webnovel,
    Audiobook,
    Author,
    FullText,
    Booklist,
    OfficialAccount,
    Article,
}

impl Scope {
    pub fn code(self) -> i32 {
        match self {
            Scope::All => 0,
            Scope::EBook => 10,
            Scope::Webnovel => 16,
            Scope::Audiobook => 14,
            Scope::Author => 6,
            Scope::FullText => 12,
            Scope::Booklist => 13,
            Scope::OfficialAccount => 2,
            Scope::Article => 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Request {
    pub keyword: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub scope: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "maxIdx")]
    pub max_idx: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Response {
    #[serde(default)]
    pub sid: Option<String>,
    #[serde(default, rename = "hasMore")]
    pub has_more: Option<i32>,
    #[serde(default)]
    pub results: Vec<Group>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Group {
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub scope: Option<i32>,
    #[serde(default, rename = "scopeCount")]
    pub scope_count: Option<i64>,
    #[serde(default, rename = "currentCount")]
    pub current_count: Option<i64>,
    #[serde(default)]
    pub books: Vec<BookHit>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BookHit {
    #[serde(default, rename = "searchIdx")]
    pub search_idx: Option<i64>,
    #[serde(default, rename = "bookInfo")]
    pub book_info: Option<BookInfo>,
    #[serde(default, rename = "readingCount")]
    pub reading_count: Option<i64>,
    #[serde(default, rename = "newRating")]
    pub new_rating: Option<BookRating>,
    #[serde(default, rename = "newRatingCount")]
    pub new_rating_count: Option<i64>,
    #[serde(default, rename = "newRatingDetail")]
    pub new_rating_detail: Option<RatingDetail>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BookInfo {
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
    pub publisher: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, rename = "payType")]
    pub pay_type: Option<i64>,
    #[serde(default)]
    pub price: Option<f64>,
    #[serde(default)]
    pub soldout: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RatingDetail {
    #[serde(default)]
    pub title: Option<String>,
}

impl Client {
    /// Convenience wrapper for `/store/search`. Set `scope` to override the
    /// server default (10 = ebooks).
    pub async fn search(&self, req: &Request) -> Result<Response> {
        self.call(API, req).await
    }
}
