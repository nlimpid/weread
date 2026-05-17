// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `/review/list` — public reviews on a book.

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::common::StarRating;
use crate::models::common::UnixTs;

pub const API: &str = "/review/list";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewFilter {
    All,
    Recommend,
    BadReview,
    Latest,
    Average,
}

impl ReviewFilter {
    pub fn code(self) -> i32 {
        match self {
            ReviewFilter::All => 0,
            ReviewFilter::Recommend => 1,
            ReviewFilter::BadReview => 2,
            ReviewFilter::Latest => 3,
            ReviewFilter::Average => 4,
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Request {
    #[serde(rename = "bookId")]
    pub book_id: String,
    #[serde(skip_serializing_if = "Option::is_none", rename = "reviewListType")]
    pub review_list_type: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "maxIdx")]
    pub max_idx: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Response {
    #[serde(default)]
    pub synckey: Option<i64>,
    #[serde(default, rename = "reviewsCnt")]
    pub reviews_cnt: Option<i64>,
    #[serde(default, rename = "recentTotalCnt")]
    pub recent_total_cnt: Option<i64>,
    #[serde(default, rename = "reviewsHasMore")]
    pub reviews_has_more: Option<i32>,
    #[serde(default, rename = "friendCommentCount")]
    pub friend_comment_count: Option<i64>,
    #[serde(default, rename = "deepVRecommendValue")]
    pub deepv_recommend_value: Option<i64>,
    #[serde(default, rename = "deepVUniqueCount")]
    pub deepv_unique_count: Option<i64>,
    #[serde(default)]
    pub reviews: Vec<ReviewRow>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReviewRow {
    #[serde(default)]
    pub idx: Option<i64>,
    #[serde(default)]
    pub review: Option<ReviewWrapper>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReviewWrapper {
    #[serde(default)]
    pub review: Option<ReviewDetail>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReviewDetail {
    #[serde(default, rename = "reviewId")]
    pub review_id: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default, rename = "htmlContent")]
    pub html_content: Option<String>,
    #[serde(default)]
    pub star: Option<StarRating>,
    #[serde(default, rename = "isFinish")]
    pub is_finish: Option<i64>,
    #[serde(default, rename = "createTime")]
    pub create_time: Option<UnixTs>,
    #[serde(default, rename = "chapterName")]
    pub chapter_name: Option<String>,
    #[serde(default)]
    pub author: Option<serde_json::Value>,
    #[serde(default)]
    pub book: Option<serde_json::Value>,
}

impl Client {
    pub async fn reviews(&self, req: &Request) -> Result<Response> {
        self.call(API, req).await
    }
}
