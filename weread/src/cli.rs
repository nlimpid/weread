// Copyright 2026 JieShuang
//
// Licensed under the Apache License, Version 2.0 (the "License");

//! clap-derived CLI surface. One subcommand per gateway API, plus a few
//! composed shortcuts (`shelf count`, `book notes`) that bake in the
//! "right" workflow described in the original SKILL.md.

use clap::Parser;
use clap::Subcommand;
use serde_json::Value;

use crate::Client;
use crate::Result;
use crate::models;
use crate::output::Format;
use crate::output::emit;

#[derive(Debug, Parser)]
#[command(name = "weread", about = "LLM-friendly CLI for WeRead", version)]
pub struct Cli {
    /// Output format. Default JSON is LLM-friendly.
    #[arg(global = true, long, value_enum, default_value_t = Format::Json)]
    pub format: Format,

    /// Verbose logging (debug level).
    #[arg(global = true, short, long)]
    pub verbose: bool,

    /// Override the gateway URL (defaults to `https://i.weread.qq.com/api/agent/gateway`).
    #[arg(global = true, long, env = "WEREAD_GATEWAY")]
    pub gateway: Option<String>,

    #[command(subcommand)]
    pub cmd: Cmd,
}

#[derive(Debug, Subcommand)]
pub enum Cmd {
    /// Search across catalog scopes (books, audiobooks, authors, ...).
    Search(SearchArgs),

    /// Book-related queries.
    #[command(subcommand)]
    Book(BookCmd),

    /// Bookshelf queries.
    #[command(subcommand)]
    Shelf(ShelfCmd),

    /// Personal notes / reviews / highlights.
    #[command(subcommand)]
    Notes(NotesCmd),

    /// Public reviews on a book.
    Reviews(ReviewsArgs),

    /// Personalized recommendations.
    Recommend(RecommendArgs),

    /// Books similar to a given one.
    Similar(SimilarArgs),

    /// Reading-time stats (weekly/monthly/annually/overall).
    ReadStats(ReadStatsArgs),

    /// List all gateway APIs (calls `/_list`).
    ListApis,

    /// Send a raw `api_name + JSON` request. Escape hatch for new endpoints.
    Raw(RawArgs),
}

#[derive(Debug, Parser)]
pub struct SearchArgs {
    /// Search keyword.
    pub keyword: String,
    /// Scope: all|ebook|webnovel|audiobook|author|full-text|booklist|official-account|article.
    #[arg(long, default_value = "ebook")]
    pub scope: ScopeArg,
    /// Page offset (server-side `maxIdx`).
    #[arg(long)]
    pub max_idx: Option<i32>,
    /// Page size.
    #[arg(long)]
    pub count: Option<i32>,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum ScopeArg {
    All,
    Ebook,
    Webnovel,
    Audiobook,
    Author,
    FullText,
    Booklist,
    OfficialAccount,
    Article,
}

impl ScopeArg {
    fn code(self) -> i32 {
        use models::search::Scope;
        let s = match self {
            ScopeArg::All => Scope::All,
            ScopeArg::Ebook => Scope::EBook,
            ScopeArg::Webnovel => Scope::Webnovel,
            ScopeArg::Audiobook => Scope::Audiobook,
            ScopeArg::Author => Scope::Author,
            ScopeArg::FullText => Scope::FullText,
            ScopeArg::Booklist => Scope::Booklist,
            ScopeArg::OfficialAccount => Scope::OfficialAccount,
            ScopeArg::Article => Scope::Article,
        };
        s.code()
    }
}

#[derive(Debug, Subcommand)]
pub enum BookCmd {
    /// Book metadata (title, author, ISBN, etc).
    Info { book_id: String },
    /// Chapter list.
    Chapters { book_id: String },
    /// Reading progress for the current user.
    Progress { book_id: String },
}

#[derive(Debug, Subcommand)]
pub enum ShelfCmd {
    /// Raw `/shelf/sync` response.
    Sync,
    /// Counts derived from the shelf (books + albums + mp).
    Count,
}

#[derive(Debug, Subcommand)]
pub enum NotesCmd {
    /// Notebook overview — every book with notes.
    Notebooks {
        #[arg(long)]
        count: Option<i32>,
        #[arg(long)]
        last_sort: Option<i64>,
    },
    /// Highlight list for a single book (no bookmark content).
    Bookmarks { book_id: String },
    /// Personal reviews/comments for a single book.
    Mine {
        book_id: String,
        #[arg(long)]
        count: Option<i32>,
        #[arg(long)]
        synckey: Option<i64>,
    },
    /// Underline heat counts for a chapter.
    Underlines {
        book_id: String,
        chapter_uid: i64,
        #[arg(long)]
        synckey: Option<i64>,
    },
    /// Book-wide top highlights.
    BestBookmarks {
        book_id: String,
        #[arg(long)]
        chapter_uid: Option<i64>,
        #[arg(long)]
        synckey: Option<i64>,
    },
    /// Thoughts attached to a chapter's highlight ranges.
    ReadReviews {
        book_id: String,
        chapter_uid: i64,
        /// One or more `range` values (e.g. `393-401`).
        #[arg(required = true)]
        ranges: Vec<String>,
        #[arg(long)]
        count: Option<i32>,
    },
    /// Full details of a single thought/review.
    Single {
        review_id: String,
        #[arg(long)]
        comments_count: Option<i32>,
        #[arg(long)]
        likes_count: Option<i32>,
    },
}

#[derive(Debug, Parser)]
pub struct ReviewsArgs {
    pub book_id: String,
    /// Filter: all|recommend|bad|latest|average.
    #[arg(long, default_value = "all")]
    pub filter: ReviewFilterArg,
    #[arg(long)]
    pub count: Option<i32>,
    #[arg(long)]
    pub max_idx: Option<i64>,
    #[arg(long)]
    pub synckey: Option<i64>,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum ReviewFilterArg {
    All,
    Recommend,
    Bad,
    Latest,
    Average,
}

impl ReviewFilterArg {
    fn code(self) -> i32 {
        use models::review::ReviewFilter;
        let f = match self {
            ReviewFilterArg::All => ReviewFilter::All,
            ReviewFilterArg::Recommend => ReviewFilter::Recommend,
            ReviewFilterArg::Bad => ReviewFilter::BadReview,
            ReviewFilterArg::Latest => ReviewFilter::Latest,
            ReviewFilterArg::Average => ReviewFilter::Average,
        };
        f.code()
    }
}

#[derive(Debug, Parser)]
pub struct RecommendArgs {
    #[arg(long)]
    pub count: Option<i32>,
    #[arg(long)]
    pub max_idx: Option<i64>,
}

#[derive(Debug, Parser)]
pub struct SimilarArgs {
    pub book_id: String,
    #[arg(long)]
    pub count: Option<i32>,
    #[arg(long)]
    pub max_idx: Option<i64>,
    #[arg(long)]
    pub session_id: Option<String>,
}

#[derive(Debug, Parser)]
pub struct ReadStatsArgs {
    /// Period: weekly|monthly|annually|overall. Defaults to monthly.
    #[arg(long, default_value = "monthly")]
    pub mode: ReadModeArg,
    /// Optional Unix timestamp to query a historical period.
    #[arg(long)]
    pub base_time: Option<i64>,
}

#[derive(Debug, Clone, Copy, clap::ValueEnum)]
pub enum ReadModeArg {
    Weekly,
    Monthly,
    Annually,
    Overall,
}

impl ReadModeArg {
    fn as_str(self) -> &'static str {
        match self {
            ReadModeArg::Weekly => "weekly",
            ReadModeArg::Monthly => "monthly",
            ReadModeArg::Annually => "annually",
            ReadModeArg::Overall => "overall",
        }
    }
}

#[derive(Debug, Parser)]
pub struct RawArgs {
    /// Gateway path, e.g. `/store/search`.
    pub api_name: String,
    /// JSON object string with the params (defaults to `{}`).
    #[arg(default_value = "{}")]
    pub body: String,
}

// ---------- dispatch ----------

pub async fn run(cli: Cli) -> Result<()> {
    let client = {
        let c = Client::from_env()?;
        if let Some(gw) = &cli.gateway {
            c.with_gateway(gw.clone())
        } else {
            c
        }
    };

    match cli.cmd {
        Cmd::Search(a) => {
            let req = models::search::Request {
                keyword: a.keyword,
                scope: Some(a.scope.code()),
                max_idx: a.max_idx,
                count: a.count,
            };
            emit(cli.format, &client.search(&req).await?)
        }
        Cmd::Book(BookCmd::Info { book_id }) => {
            emit(cli.format, &client.book_info(&book_id).await?)
        }
        Cmd::Book(BookCmd::Chapters { book_id }) => {
            emit(cli.format, &client.book_chapters(&book_id).await?)
        }
        Cmd::Book(BookCmd::Progress { book_id }) => {
            emit(cli.format, &client.book_progress(&book_id).await?)
        }
        Cmd::Shelf(ShelfCmd::Sync) => emit(cli.format, &client.shelf().await?),
        Cmd::Shelf(ShelfCmd::Count) => emit(cli.format, &client.shelf().await?.counts()),
        Cmd::Notes(NotesCmd::Notebooks { count, last_sort }) => {
            let req = models::notes::NotebooksRequest { count, last_sort };
            emit(cli.format, &client.notebooks(&req).await?)
        }
        Cmd::Notes(NotesCmd::Bookmarks { book_id }) => {
            emit(cli.format, &client.bookmark_list(&book_id).await?)
        }
        Cmd::Notes(NotesCmd::Mine {
            book_id,
            count,
            synckey,
        }) => {
            let req = models::notes::MineReviewsRequest {
                bookid: book_id,
                synckey,
                count,
            };
            emit(cli.format, &client.mine_reviews(&req).await?)
        }
        Cmd::Notes(NotesCmd::Underlines {
            book_id,
            chapter_uid,
            synckey,
        }) => {
            let req = models::notes::UnderlinesRequest {
                book_id,
                chapter_uid,
                synckey,
            };
            emit(cli.format, &client.underlines(&req).await?)
        }
        Cmd::Notes(NotesCmd::BestBookmarks {
            book_id,
            chapter_uid,
            synckey,
        }) => {
            let req = models::notes::BestBookmarksRequest {
                book_id,
                chapter_uid,
                synckey,
            };
            emit(cli.format, &client.best_bookmarks(&req).await?)
        }
        Cmd::Notes(NotesCmd::ReadReviews {
            book_id,
            chapter_uid,
            ranges,
            count,
        }) => {
            let selectors = ranges
                .into_iter()
                .map(|r| models::notes::ReadReviewSelector {
                    range: r,
                    max_idx: None,
                    count,
                    synckey: None,
                })
                .collect();
            let req = models::notes::ReadReviewsRequest {
                book_id,
                chapter_uid,
                reviews: selectors,
            };
            emit(cli.format, &client.read_reviews(&req).await?)
        }
        Cmd::Notes(NotesCmd::Single {
            review_id,
            comments_count,
            likes_count,
        }) => {
            let req = models::notes::SingleReviewRequest {
                review_id,
                comments_count,
                comments_direction: None,
                likes_count,
                likes_direction: None,
                synckey: None,
            };
            emit(cli.format, &client.review_single(&req).await?)
        }
        Cmd::Reviews(a) => {
            let req = models::review::Request {
                book_id: a.book_id,
                review_list_type: Some(a.filter.code()),
                count: a.count,
                max_idx: a.max_idx,
                synckey: a.synckey,
            };
            emit(cli.format, &client.reviews(&req).await?)
        }
        Cmd::Recommend(a) => {
            let req = models::discover::RecommendRequest {
                count: a.count,
                max_idx: a.max_idx,
            };
            emit(cli.format, &client.recommend(&req).await?)
        }
        Cmd::Similar(a) => {
            let req = models::discover::SimilarRequest {
                book_id: a.book_id,
                count: a.count,
                max_idx: a.max_idx,
                session_id: a.session_id,
            };
            emit(cli.format, &client.similar(&req).await?)
        }
        Cmd::ReadStats(a) => {
            let req = models::readdata::Request {
                mode: Some(a.mode.as_str().to_string()),
                base_time: a.base_time,
            };
            emit(cli.format, &client.read_detail(&req).await?)
        }
        Cmd::ListApis => {
            let v: Value = client.call_raw("/_list", serde_json::Map::new()).await?;
            emit(cli.format, &v)
        }
        Cmd::Raw(a) => {
            let body: Value = serde_json::from_str(&a.body).map_err(|e| {
                crate::Error::invalid_arg(format!("--body is not valid JSON object: {e}"))
            })?;
            let v: Value = client.call_raw(&a.api_name, body).await?;
            emit(cli.format, &v)
        }
    }
}
