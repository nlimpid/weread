// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! Notebook + bookmark + underline + review endpoints.

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::book::Chapter;
use crate::models::common::StarRating;
use crate::models::common::UnixTs;

// ----- /user/notebooks -----

pub const API_NOTEBOOKS: &str = "/user/notebooks";

#[derive(Debug, Clone, Serialize, Default)]
pub struct NotebooksRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "lastSort")]
    pub last_sort: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NotebooksResponse {
    #[serde(default, rename = "totalBookCount")]
    pub total_book_count: Option<i64>,
    #[serde(default, rename = "totalNoteCount")]
    pub total_note_count: Option<i64>,
    #[serde(default, rename = "hasMore")]
    pub has_more: Option<i32>,
    #[serde(default)]
    pub books: Vec<NotebookEntry>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NotebookEntry {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default)]
    pub book: Option<serde_json::Value>,
    #[serde(default, rename = "reviewCount")]
    pub review_count: Option<i64>,
    #[serde(default, rename = "noteCount")]
    pub note_count: Option<i64>,
    #[serde(default, rename = "bookmarkCount")]
    pub bookmark_count: Option<i64>,
    #[serde(default, rename = "readingProgress")]
    pub reading_progress: Option<i64>,
    #[serde(default, rename = "markedStatus")]
    pub marked_status: Option<i64>,
    #[serde(default)]
    pub sort: Option<i64>,
}

impl NotebookEntry {
    /// Total notes for this book = reviews + highlights + bookmarks.
    /// (SKILL.md notes.md flagged this triple-sum as the *only* correct formula.)
    pub fn total_notes(&self) -> i64 {
        self.review_count.unwrap_or(0)
            + self.note_count.unwrap_or(0)
            + self.bookmark_count.unwrap_or(0)
    }
}

impl Client {
    pub async fn notebooks(&self, req: &NotebooksRequest) -> Result<NotebooksResponse> {
        self.call(API_NOTEBOOKS, req).await
    }
}

// ----- /book/bookmarklist -----

pub const API_BOOKMARK_LIST: &str = "/book/bookmarklist";

#[derive(Debug, Clone, Serialize)]
pub struct BookmarkListRequest {
    #[serde(rename = "bookId")]
    pub book_id: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BookmarkListResponse {
    #[serde(default)]
    pub updated: Vec<Bookmark>,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
    #[serde(default)]
    pub book: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Bookmark {
    #[serde(default, rename = "bookmarkId")]
    pub bookmark_id: Option<String>,
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default, rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(default, rename = "markText")]
    pub mark_text: Option<String>,
    #[serde(default, rename = "createTime")]
    pub create_time: Option<UnixTs>,
    #[serde(default, rename = "type")]
    pub bookmark_type: Option<i64>,
    #[serde(default)]
    pub range: Option<String>,
    #[serde(default, rename = "colorStyle")]
    pub color_style: Option<i64>,
}

impl Client {
    pub async fn bookmark_list(&self, book_id: &str) -> Result<BookmarkListResponse> {
        self.call(
            API_BOOKMARK_LIST,
            BookmarkListRequest {
                book_id: book_id.to_string(),
            },
        )
        .await
    }
}

// ----- /review/list/mine -----

pub const API_MINE_REVIEWS: &str = "/review/list/mine";

#[derive(Debug, Clone, Serialize, Default)]
pub struct MineReviewsRequest {
    /// SKILL.md notes.md: parameter is `bookid` (lowercase), NOT `bookId`.
    pub bookid: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synckey: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MineReviewsResponse {
    #[serde(default)]
    pub reviews: Vec<MineReviewItem>,
    #[serde(default, rename = "totalCount")]
    pub total_count: Option<i64>,
    #[serde(default, rename = "hasMore")]
    pub has_more: Option<i32>,
    #[serde(default)]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MineReviewItem {
    #[serde(default)]
    pub review: Option<MineReviewDetail>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct MineReviewDetail {
    #[serde(default, rename = "reviewId")]
    pub review_id: Option<String>,
    #[serde(default)]
    pub content: Option<String>,
    #[serde(default, rename = "createTime")]
    pub create_time: Option<UnixTs>,
    #[serde(default)]
    pub star: Option<StarRating>,
    #[serde(default, rename = "chapterName")]
    pub chapter_name: Option<String>,
    #[serde(default, rename = "isFinish")]
    pub is_finish: Option<i64>,
}

impl Client {
    pub async fn mine_reviews(&self, req: &MineReviewsRequest) -> Result<MineReviewsResponse> {
        self.call(API_MINE_REVIEWS, req).await
    }
}

// ----- /book/underlines -----

pub const API_UNDERLINES: &str = "/book/underlines";

#[derive(Debug, Clone, Serialize)]
pub struct UnderlinesRequest {
    #[serde(rename = "bookId")]
    pub book_id: String,
    #[serde(rename = "chapterUid")]
    pub chapter_uid: i64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UnderlinesResponse {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default, rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(default)]
    pub underlines: Vec<UnderlineStat>,
    #[serde(default)]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UnderlineStat {
    #[serde(default)]
    pub range: Option<String>,
    #[serde(default)]
    pub count: Option<i64>,
    #[serde(default)]
    pub score: Option<f64>,
    #[serde(default, rename = "type")]
    pub underline_type: Option<i64>,
}

impl Client {
    pub async fn underlines(&self, req: &UnderlinesRequest) -> Result<UnderlinesResponse> {
        self.call(API_UNDERLINES, req).await
    }
}

// ----- /book/bestbookmarks -----

pub const API_BEST_BOOKMARKS: &str = "/book/bestbookmarks";

#[derive(Debug, Clone, Serialize, Default)]
pub struct BestBookmarksRequest {
    #[serde(rename = "bookId")]
    pub book_id: String,
    #[serde(skip_serializing_if = "Option::is_none", rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BestBookmarksResponse {
    #[serde(default)]
    pub synckey: Option<i64>,
    #[serde(default, rename = "totalCount")]
    pub total_count: Option<i64>,
    #[serde(default)]
    pub items: Vec<BestBookmark>,
    #[serde(default)]
    pub chapters: Vec<Chapter>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BestBookmark {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default, rename = "userVid")]
    pub user_vid: Option<i64>,
    #[serde(default, rename = "bookmarkId")]
    pub bookmark_id: Option<String>,
    #[serde(default, rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(default)]
    pub range: Option<String>,
    #[serde(default, rename = "markText")]
    pub mark_text: Option<String>,
    #[serde(default, rename = "totalCount")]
    pub total_count: Option<i64>,
    #[serde(default, rename = "simplifiedRange")]
    pub simplified_range: Option<String>,
    #[serde(default, rename = "traditionalRange")]
    pub traditional_range: Option<String>,
}

impl Client {
    pub async fn best_bookmarks(
        &self,
        req: &BestBookmarksRequest,
    ) -> Result<BestBookmarksResponse> {
        self.call(API_BEST_BOOKMARKS, req).await
    }
}

// ----- /book/readreviews -----

pub const API_READ_REVIEWS: &str = "/book/readreviews";

#[derive(Debug, Clone, Serialize, Default)]
pub struct ReadReviewsRequest {
    #[serde(rename = "bookId")]
    pub book_id: String,
    #[serde(rename = "chapterUid")]
    pub chapter_uid: i64,
    pub reviews: Vec<ReadReviewSelector>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ReadReviewSelector {
    pub range: String,
    #[serde(skip_serializing_if = "Option::is_none", rename = "maxIdx")]
    pub max_idx: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReadReviewsResponse {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default, rename = "chapterUid")]
    pub chapter_uid: Option<i64>,
    #[serde(default)]
    pub reviews: Vec<ReadReviewBucket>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ReadReviewBucket {
    #[serde(default)]
    pub range: Option<String>,
    #[serde(default, rename = "totalCount")]
    pub total_count: Option<i64>,
    #[serde(default, rename = "hasMore")]
    pub has_more: Option<i32>,
    #[serde(default, rename = "maxIdx")]
    pub max_idx: Option<i32>,
    #[serde(default)]
    pub synckey: Option<i64>,
    #[serde(default, rename = "pageReviews")]
    pub page_reviews: Vec<serde_json::Value>,
}

impl Client {
    pub async fn read_reviews(&self, req: &ReadReviewsRequest) -> Result<ReadReviewsResponse> {
        self.call(API_READ_REVIEWS, req).await
    }
}

// ----- /review/single -----

pub const API_REVIEW_SINGLE: &str = "/review/single";

#[derive(Debug, Clone, Serialize, Default)]
pub struct SingleReviewRequest {
    #[serde(rename = "reviewId")]
    pub review_id: String,
    #[serde(skip_serializing_if = "Option::is_none", rename = "commentsCount")]
    pub comments_count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "commentsDirection")]
    pub comments_direction: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "likesCount")]
    pub likes_count: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "likesDirection")]
    pub likes_direction: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SingleReviewResponse {
    #[serde(default, rename = "reviewId")]
    pub review_id: Option<String>,
    #[serde(default)]
    pub review: Option<serde_json::Value>,
    #[serde(default, rename = "htmlContent")]
    pub html_content: Option<String>,
    #[serde(default)]
    pub synckey: Option<i64>,
}

impl Client {
    pub async fn review_single(&self, req: &SingleReviewRequest) -> Result<SingleReviewResponse> {
        self.call(API_REVIEW_SINGLE, req).await
    }
}
