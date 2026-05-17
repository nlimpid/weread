// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `/book/info`, `/book/chapterinfo`, `/book/getprogress`

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::common::BookRating;
use crate::models::common::DurationSecs;
use crate::models::common::ProgressPct;
use crate::models::common::UnixTs;

#[derive(Debug, Clone, Serialize)]
pub struct BookIdReq {
    #[serde(rename = "bookId")]
    pub book_id: String,
}

// ----- /book/info -----

pub const API_INFO: &str = "/book/info";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct InfoResponse {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub translator: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub intro: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub publisher: Option<String>,
    #[serde(default, rename = "publishTime")]
    pub publish_time: Option<String>,
    #[serde(default)]
    pub isbn: Option<String>,
    #[serde(default, rename = "wordCount")]
    pub word_count: Option<i64>,
    #[serde(default, rename = "newRating")]
    pub new_rating: Option<BookRating>,
    #[serde(default, rename = "newRatingCount")]
    pub new_rating_count: Option<i64>,
}

impl Client {
    pub async fn book_info(&self, book_id: &str) -> Result<InfoResponse> {
        self.call(
            API_INFO,
            BookIdReq {
                book_id: book_id.to_string(),
            },
        )
        .await
    }
}

// ----- /book/chapterinfo -----

pub const API_CHAPTERS: &str = "/book/chapterinfo";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ChapterInfoResponse {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default)]
    pub synckey: Option<i64>,
    #[serde(default, rename = "chapterUpdateTime")]
    pub chapter_update_time: Option<UnixTs>,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Chapter {
    #[serde(default, rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(default, rename = "chapterIdx")]
    pub chapter_idx: Option<i64>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default, rename = "wordCount")]
    pub word_count: Option<i64>,
    #[serde(default)]
    pub level: Option<i64>,
    #[serde(default, rename = "updateTime")]
    pub update_time: Option<UnixTs>,
    #[serde(default)]
    pub price: Option<i64>,
    #[serde(default)]
    pub paid: Option<i64>,
    #[serde(default, rename = "isMPChapter")]
    pub is_mp_chapter: Option<i64>,
}

impl Client {
    pub async fn book_chapters(&self, book_id: &str) -> Result<ChapterInfoResponse> {
        self.call(
            API_CHAPTERS,
            BookIdReq {
                book_id: book_id.to_string(),
            },
        )
        .await
    }
}

// ----- /book/getprogress -----

pub const API_PROGRESS: &str = "/book/getprogress";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProgressResponse {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default)]
    pub book: Option<ProgressDetail>,
    #[serde(default)]
    pub timestamp: Option<UnixTs>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProgressDetail {
    #[serde(default, rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(default, rename = "chapterOffset")]
    pub chapter_offset: Option<i64>,
    /// 0-100 integer where `1` means "1%". Display impl appends `%`.
    #[serde(default)]
    pub progress: Option<ProgressPct>,
    #[serde(default, rename = "updateTime")]
    pub update_time: Option<UnixTs>,
    #[serde(default, rename = "recordReadingTime")]
    pub record_reading_time: Option<DurationSecs>,
    #[serde(default, rename = "finishTime")]
    pub finish_time: Option<UnixTs>,
    #[serde(default, rename = "isStartReading")]
    pub is_start_reading: Option<i64>,
}

impl Client {
    pub async fn book_progress(&self, book_id: &str) -> Result<ProgressResponse> {
        self.call(
            API_PROGRESS,
            BookIdReq {
                book_id: book_id.to_string(),
            },
        )
        .await
    }
}
