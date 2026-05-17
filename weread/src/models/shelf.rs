// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! `/shelf/sync` — bookshelf listing. The SKILL.md flagged this as a constant
//! source of off-by-one counting bugs because the server returns three parallel
//! collections (`books`, `albums`, `mp`) and "total shelf size" is the sum of
//! all three. We bake that arithmetic into [`ShelfResponse::counts`].

use serde::Deserialize;
use serde::Serialize;

use crate::Client;
use crate::Result;
use crate::models::common::UnixTs;

pub const API: &str = "/shelf/sync";

#[derive(Debug, Clone, Deserialize, Serialize, Default)]
pub struct ShelfResponse {
    #[serde(default)]
    pub books: Vec<BookRow>,
    #[serde(default)]
    pub albums: Vec<AlbumRow>,
    #[serde(default)]
    pub mp: Option<serde_json::Value>,
    #[serde(default)]
    pub archive: Vec<ArchiveRow>,
    #[serde(default, rename = "bookCount")]
    pub book_count: Option<i64>,
}

impl ShelfResponse {
    /// Authoritative counts — handles the `books + albums + (mp?1:0)` formula
    /// that the SKILL.md insisted every consumer must remember.
    pub fn counts(&self) -> ShelfCounts {
        let mp_present = self
            .mp
            .as_ref()
            .is_some_and(|v| !v.is_null() && !is_empty_object(v));
        let visible =
            self.books.len() as u64 + self.albums.len() as u64 + if mp_present { 1 } else { 0 };

        let private_books = self.books.iter().filter(|b| b.secret == Some(1)).count() as u64;
        let public_books = self.books.iter().filter(|b| b.secret == Some(0)).count() as u64;
        let private_albums = self
            .albums
            .iter()
            .filter(|a| {
                a.album_info_extra
                    .as_ref()
                    .and_then(|e| e.secret)
                    .map(|v| v == 1)
                    .unwrap_or(false)
            })
            .count() as u64;
        let public_albums = self
            .albums
            .iter()
            .filter(|a| {
                a.album_info_extra
                    .as_ref()
                    .and_then(|e| e.secret)
                    .map(|v| v == 0)
                    .unwrap_or(false)
            })
            .count() as u64;
        let private = private_books + private_albums + if mp_present { 1 } else { 0 };
        let public = public_books + public_albums;

        ShelfCounts {
            visible,
            ebooks: self.books.len() as u64,
            audiobooks: self.albums.len() as u64,
            has_articles: mp_present,
            private,
            public,
        }
    }
}

fn is_empty_object(v: &serde_json::Value) -> bool {
    matches!(v, serde_json::Value::Object(m) if m.is_empty())
}

#[derive(Debug, Clone, Copy, Serialize)]
pub struct ShelfCounts {
    /// Total entries the user sees: `books + albums + (mp ? 1 : 0)`.
    pub visible: u64,
    pub ebooks: u64,
    pub audiobooks: u64,
    pub has_articles: bool,
    pub private: u64,
    pub public: u64,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct BookRow {
    #[serde(default, rename = "bookId")]
    pub book_id: Option<String>,
    #[serde(default)]
    pub title: Option<String>,
    #[serde(default)]
    pub author: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default, rename = "readUpdateTime")]
    pub read_update_time: Option<UnixTs>,
    #[serde(default, rename = "finishReading")]
    pub finish_reading: Option<i64>,
    #[serde(default, rename = "updateTime")]
    pub update_time: Option<UnixTs>,
    #[serde(default, rename = "isTop")]
    pub is_top: Option<serde_json::Value>,
    #[serde(default)]
    pub secret: Option<i64>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AlbumRow {
    #[serde(default, rename = "albumInfo")]
    pub album_info: Option<AlbumInfo>,
    #[serde(default, rename = "albumInfoExtra")]
    pub album_info_extra: Option<AlbumInfoExtra>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AlbumInfo {
    #[serde(default, rename = "albumId")]
    pub album_id: Option<String>,
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "authorName")]
    pub author_name: Option<String>,
    #[serde(default)]
    pub cover: Option<String>,
    #[serde(default, rename = "trackCount")]
    pub track_count: Option<i64>,
    #[serde(default, rename = "finishStatus")]
    pub finish_status: Option<String>,
    #[serde(default)]
    pub finish: Option<i64>,
    #[serde(default, rename = "payType")]
    pub pay_type: Option<i64>,
    #[serde(default)]
    pub intro: Option<String>,
    #[serde(default, rename = "updateTime")]
    pub update_time: Option<UnixTs>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct AlbumInfoExtra {
    #[serde(default)]
    pub secret: Option<i64>,
    #[serde(default, rename = "lecturePaid")]
    pub lecture_paid: Option<i64>,
    #[serde(default, rename = "lectureReadUpdateTime")]
    pub lecture_read_update_time: Option<UnixTs>,
    #[serde(default, rename = "isTop")]
    pub is_top: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ArchiveRow {
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default, rename = "bookIds")]
    pub book_ids: Vec<String>,
}

impl Client {
    pub async fn shelf(&self) -> Result<ShelfResponse> {
        self.call(API, serde_json::Map::new()).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample(books: u64, albums: u64, mp: Option<serde_json::Value>) -> ShelfResponse {
        ShelfResponse {
            books: (0..books)
                .map(|i| BookRow {
                    book_id: Some(format!("b{i}")),
                    title: None,
                    author: None,
                    cover: None,
                    category: None,
                    read_update_time: None,
                    finish_reading: None,
                    update_time: None,
                    is_top: None,
                    secret: Some(0),
                })
                .collect(),
            albums: (0..albums)
                .map(|_| AlbumRow {
                    album_info: None,
                    album_info_extra: Some(AlbumInfoExtra {
                        secret: Some(0),
                        lecture_paid: None,
                        lecture_read_update_time: None,
                        is_top: None,
                    }),
                })
                .collect(),
            mp,
            archive: vec![],
            book_count: None,
        }
    }

    #[test]
    fn shelf_count_books_only() {
        let c = sample(10, 0, None).counts();
        assert_eq!(c.visible, 10);
        assert_eq!(c.ebooks, 10);
        assert_eq!(c.audiobooks, 0);
        assert!(!c.has_articles);
    }

    #[test]
    fn shelf_count_books_albums() {
        let c = sample(10, 3, None).counts();
        assert_eq!(c.visible, 13);
    }

    #[test]
    fn shelf_count_books_articles() {
        let mp = serde_json::json!({"show": 1, "book": {"bookId": "mpbook"}});
        let c = sample(15, 0, Some(mp)).counts();
        assert_eq!(c.visible, 16);
        assert!(c.has_articles);
    }

    #[test]
    fn shelf_count_full_combo() {
        let mp = serde_json::json!({"show": 1});
        let c = sample(130, 3, Some(mp)).counts();
        assert_eq!(c.visible, 134);
    }

    #[test]
    fn empty_mp_object_is_not_present() {
        let mp = serde_json::json!({});
        let c = sample(5, 0, Some(mp)).counts();
        assert_eq!(c.visible, 5);
        assert!(!c.has_articles);
    }

    #[test]
    fn null_mp_is_not_present() {
        let c = sample(5, 0, Some(serde_json::Value::Null)).counts();
        assert_eq!(c.visible, 5);
        assert!(!c.has_articles);
    }
}
