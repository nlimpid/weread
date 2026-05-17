// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `/readdata/detail` — reading-time statistics.

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::common::DurationSecs;
use crate::models::common::UnixTs;

pub const API: &str = "/readdata/detail";

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Weekly,
    Monthly,
    Annually,
    Overall,
}

impl Mode {
    pub fn as_str(self) -> &'static str {
        match self {
            Mode::Weekly => "weekly",
            Mode::Monthly => "monthly",
            Mode::Annually => "annually",
            Mode::Overall => "overall",
        }
    }
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mode: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "baseTime")]
    pub base_time: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Response {
    #[serde(default, rename = "baseTime")]
    pub base_time: Option<UnixTs>,
    /// Bucketed read times. Keys are unix timestamps as strings.
    #[serde(default, rename = "readTimes")]
    pub read_times: serde_json::Map<String, serde_json::Value>,
    #[serde(default, rename = "dailyReadTimes")]
    pub daily_read_times: serde_json::Map<String, serde_json::Value>,
    #[serde(default, rename = "readDays")]
    pub read_days: Option<i64>,
    #[serde(default, rename = "totalReadTime")]
    pub total_read_time: Option<DurationSecs>,
    #[serde(default, rename = "dayAverageReadTime")]
    pub day_average_read_time: Option<DurationSecs>,
    #[serde(default)]
    pub compare: Option<f64>,
    #[serde(default, rename = "readLongest")]
    pub read_longest: Vec<ReadLongest>,
    #[serde(default, rename = "readStat")]
    pub read_stat: Vec<ReadStat>,
    #[serde(default, rename = "preferCategory")]
    pub prefer_category: Vec<PreferCategory>,
    #[serde(default, rename = "preferCategoryWord")]
    pub prefer_category_word: Option<String>,
    #[serde(default, rename = "preferTime")]
    pub prefer_time: Vec<i64>,
    #[serde(default, rename = "preferTimeWord")]
    pub prefer_time_word: Option<String>,
    #[serde(default, rename = "preferAuthor")]
    pub prefer_author: Vec<PreferAuthor>,
    #[serde(default, rename = "authorCount")]
    pub author_count: Option<i64>,
    #[serde(default, rename = "registTime")]
    pub regist_time: Option<UnixTs>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReadLongest {
    #[serde(default)]
    pub book: Option<serde_json::Value>,
    #[serde(default, rename = "albumInfo")]
    pub album_info: Option<serde_json::Value>,
    #[serde(default, rename = "readTime")]
    pub read_time: Option<DurationSecs>,
    #[serde(default)]
    pub tags: Vec<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReadStat {
    #[serde(default)]
    pub stat: Option<String>,
    #[serde(default)]
    pub counts: Option<String>,
    #[serde(default)]
    pub scheme: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PreferCategory {
    #[serde(default, rename = "categoryId")]
    pub category_id: Option<i64>,
    #[serde(default, rename = "categoryTitle")]
    pub category_title: Option<String>,
    #[serde(default, rename = "readingTime")]
    pub reading_time: Option<DurationSecs>,
    #[serde(default, rename = "readingCount")]
    pub reading_count: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PreferAuthor {
    #[serde(default, rename = "authorId")]
    pub author_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub count: Option<i64>,
    #[serde(default, rename = "readTime")]
    pub read_time: Option<String>,
}

impl Client {
    pub async fn read_detail(&self, req: &Request) -> Result<Response> {
        self.call(API, req).await
    }
}
