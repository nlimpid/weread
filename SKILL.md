---
name: 微信读书
description: 微信读书助手 — 搜书、看书架、阅读进度、笔记划线、点评、阅读统计、推荐好书。当用户问“我书架有多少本”“我读到哪了”“给我推荐书”等问题时调用。
version: 0.1.0
---

# WeRead — 微信读书 CLI 助手

一个本地 CLI 工具 `weread`，封装微信读书 Agent Gateway 的所有 API。
所有字段命名、单位、统计口径都已在 CLI 边界归一化——不要做二次推断，直接用 `--help` 学命令、用 `--format json` 拿结构化输出。

## 鉴权

```
export WEREAD_APIKEY=wrk-xxxxxxxxxxxxxxxx
```

CLI 启动时从环境变量读取，未设置会报 `error: WEREAD_APIKEY environment variable is not set`。

## 命令入口

每次需要数据，**直接调用 `weread <子命令>`，输出是 JSON**：

```bash
weread --help                          # 看全部子命令
weread <subcommand> --help             # 看具体参数

weread search 三体 --scope ebook       # 搜书
weread book info <bookId>              # 书籍详情
weread book progress <bookId>          # 阅读进度（progress 字段已带 % 单位）
weread shelf count                     # 书架统计（books + albums + mp 已算好）
weread shelf sync                      # 完整书架
weread notes notebooks                 # 笔记本概览
weread notes bookmarks <bookId>        # 单本书划线
weread notes mine <bookId>             # 个人想法/点评
weread notes best-bookmarks <bookId>   # 热门划线
weread notes underlines <bookId> <chapterUid>
weread notes read-reviews <bookId> <chapterUid> <range1> [range2 ...]
weread notes single <reviewId>
weread reviews <bookId> --filter recommend
weread recommend                       # 为你推荐
weread similar <bookId>
weread read-stats --mode monthly       # 阅读统计；mode: weekly|monthly|annually|overall
weread list-apis                       # 网关全部 API 列表
weread raw /any/path '{"k":"v"}'       # 任意原始调用
```

## 已在 CLI 边界处理的"坑"

下面这些 SKILL 之前要靠 ⚠️ 提醒的事情，现在不需要人记了：

- **书架数量**：`weread shelf count` 输出 `{visible, ebooks, audiobooks, has_articles, private, public}`，`visible = books + albums + (mp 非空 ? 1 : 0)` 已经算好；
- **阅读进度**：`progress` 字段是 `ProgressPct`，JSON 序列化为整数 0-100，Display 时附 `%`，不会再被误读成 100%；
- **阅读时长**：所有以秒为单位的字段（`totalReadTime`、`readTime` 等）都是 `DurationSecs`，可以直接 `.human()` 拿到 `"2h15m"` 形式；
- **时间戳**：所有 Unix 时间字段都是 `UnixTs`，Display 走系统时区转 ISO 日期；
- **评分**：`star` 字段是 `StarRating`，`stars()` 方法直接给 0-5 星；`newRating` 是 `BookRating`，`out_of_10()` 给 `9.3 / 10`；
- **整数序列化为浮点**：网关偶尔会把 `userVid: 66477760` 写成 `66477760.0`，client 在反序列化前会自动 coerce 回整数。

## 工作流速查

| 用户问 | 调什么 |
|---|---|
| "搜一下 XX" | `weread search XX` |
| "我书架有多少本" | `weread shelf count`（直接读 `visible`） |
| "我读到哪了" | `weread shelf sync` 找 bookId → `weread book progress <id>` |
| "三体笔记有多少" | `weread notes notebooks` 找该书 → `reviewCount + noteCount + bookmarkCount` |
| "导出我在 XX 的所有笔记" | `weread notes bookmarks <id>` + `weread notes mine <id>` |
| "这章有什么热门划线" | `weread book chapters <id>` 找 chapterUid → `weread notes best-bookmarks <id> --chapter-uid <uid>` |
| "我本月读了多久" | `weread read-stats --mode monthly`（读 `totalReadTime`） |
| "去年读了多久" | `weread read-stats --mode annually --base-time <2024年内任一时间戳>` |
| "给我推荐书" | `weread recommend` |

## 跨周期组合

`weread read-stats` 只支持自然周/月/年。如果用户问任意起止区间：
- 整年：直接 annually；
- 整月：直接 monthly；
- 跨年区间：每年一次 annually，结果中累加 `totalReadTime`；
- 边界扣减：用月级 monthly 扣除起点前的月份；如果回包含 `dailyReadTimes`，可做日级精确扣减。

## 深度链接（URL Schema）

展示书籍/章节/划线时附带 App 跳转链接：

```
weread://reading?bId=<bookId>                                       # 上次阅读位置
weread://reading?bId=<bookId>&chapterUid=<uid>                      # 指定章节
weread://bestbookmark?bookId=<id>&chapterUid=<uid>&rangeStart=<a>&rangeEnd=<b>  # 划线位置
```

`range` 字段格式为 `"900-2004"`，拆分后填入 `rangeStart`/`rangeEnd`。

## 版本与升级

- CLI 在请求中始终带 `skill_version`（取自 `Cargo.toml`）；
- 如果某次回包出现 `upgrade_info`，CLI 当前会原样传给调用方——agent 应立即停止操作，按 `upgrade_info.message` 升级，然后再重试。
