# What Aidoku offers a source

Every trait, home component, filter, setting and page type in aidoku-rs, with the newest merged
sources that use each. The names, versions and examples come from the code:
`python3 scripts/aidoku-capabilities.py --update` rewrites them, and **Host reference** fails each week
when Aidoku adds or drops something this page doesn't say. Descriptions are written by hand.

- How the app treats each of these, with its defaults: [aidoku-host.md](aidoku-host.md).
- Code to copy: [patterns.md](patterns.md). More users of one: `python3 scripts/upstream-usage.py
  --feature '<regex>'`.
- "none yet" means no merged source uses it, so expect to test it in the app and to explain it in review.

## Traits

What a source can register in `register_source!` beside `Source` itself.

| Name | What it does | Newest merged examples |
|---|---|---|
| `ListingProvider` | Lists by name: the browse tabs in `source.json`, and "see all" on a home row | `en.webnex`, `en.novelbuddy`, `en.chikari` |
| `Home` | The home page | `en.webnex`, `en.atsumaru`, `en.lgbtoon` |
| `DynamicListings` | Browse tabs worked out at run time, added to those in `source.json` | `multi.webtoon`, `multi.mangadotnet`, `multi.mangadex` |
| `DynamicFilters` | Filters worked out at run time, added after `filters.json`. Prefer a static list | `en.novelbuddy`, `en.chikari`, `es.submanhwa` |
| `DynamicSettings` | Settings worked out at run time, added after `settings.json` | `en.atsumaru`, `en.toonkotsu`, `en.novelarchive` |
| `PageImageProcessor` | Changes a page image after it loads: decrypt, descramble, stitch, trim | `ja.mangarawjp`, `en.toonkotsu`, `zh.jmcomic` |
| `CoverImageProcessor` | The same for covers | `en.dynastyscans` |
| `ImageRequestProvider` | Builds the request for covers and pages: `Referer`, renewed links, mirrors | `ja.mangarawjp`, `en.webnex`, `en.lgbtoon` |
| `PageDescriptionProvider` | Text for a page, asked for when the page has `has_description` | none yet |
| `AlternateCoverProvider` | More covers to pick from on the cover page | `multi.mangadex`, `fr.bigsolo` |
| `BaseUrlProvider` | A base url chosen at run time. Discouraged by aidoku-rs; prefer `urls` | `es.olympusscanlation`, `en.comix`, `ko.blacktoon` |
| `NotificationHandler` | Told when a setting that has a `notification` changes, such as a button | `zh.noyacg`, `en.comix`, `zh.jmcomic` |
| `DeepLinkHandler` | Opens a pasted or shared site link in the app | `ja.mangarawjp`, `en.webnex`, `en.novelbuddy` |
| `BasicLoginHandler` | Checks a username and password from a `login` setting | `zh.noyacg`, `zh.jmcomic`, `multi.sumidoku` |
| `WebLoginHandler` | Reads the cookies after a `login` setting opened the site | `en.batcave`, `en.comix`, `multi.mangadotnet` |
| `MigrationHandler` | Turns old series and chapter keys into new ones, with `breakingChangeVersion` | `ja.senmanga`, `en.asurascans`, `ru.desu` |

## Home components

Rows for `get_home`. What each draws is in [aidoku-host.md](aidoku-host.md) under Home.

| Name | What it does | Newest merged examples |
|---|---|---|
| `ImageScroller` | Banner artwork with a link and no text | `ja.comicdays`, `ja.comicaction`, `zh.bilinovel` |
| `BigScroller` | Featured series with author, description and tag pills | `en.atsumaru`, `en.lgbtoon`, `en.baetoon` |
| `Scroller` | A row of covers. The usual choice | `ja.shonenjumpplus`, `ja.comicdays`, `ja.comicaction` |
| `MangaList` | A vertical list, numbered when `ranking` is on | `ja.shonenjumpplus`, `ja.comicdays`, `en.webnex` |
| `MangaChapterList` | Series with their newest chapter and its age. Only for a feed that names a real chapter | `en.webnex`, `en.lgbtoon`, `en.baetoon` |
| `Filters` | Buttons that open a search with a filter set, such as genres | `zh.noyacg`, `en.aquamanga`, `zh.zaimanhuanovel` |
| `Links` | Plain text links | none yet |

## Filters

The `type` of an entry in `filters.json`. The fields each takes are in [conventions.md](conventions.md) and [aidoku-host.md](aidoku-host.md).

| Name | What it does | Newest merged examples |
|---|---|---|
| `text` | A text field, such as an author | `en.webnex`, `en.lagoonscans`, `en.atsumaru` |
| `sort` | Sort options; `canAscend` adds a direction | `ja.mangarawjp`, `en.webnex`, `en.novelbuddy` |
| `check` | One on/off box, with an excluded state when `canExclude` | `en.atsumaru`, `en.toonkotsu`, `en.vymanga` |
| `select` | One choice from a list | `en.webnex`, `en.lagoonscans`, `en.atsumaru` |
| `multi-select` | Several choices, excluded ones when `canExclude` | `en.webnex`, `en.novelbuddy`, `en.lagoonscans` |
| `note` | Text for the reader, such as "ignored while searching" | `zh.noyacg`, `zh.rumanhua`, `en.mangakatana` |
| `range` | A lowest and highest number, such as years or chapters | `en.webnex`, `en.atsumaru`, `en.toonkotsu` |

## Settings

The `type` of an entry in `settings.json`.

| Name | What it does | Newest merged examples |
|---|---|---|
| `group` | A heading and footer around other settings | `ja.shonenjumpplus`, `ja.comicdays`, `ja.comicaction` |
| `select` | One choice, on its own page | `en.webnex`, `en.atsumaru`, `en.lgbtoon` |
| `multi-select` | Several choices, on their own page. A cleared list means nothing, not everything | `en.webnex`, `en.novelbuddy`, `en.chikari` |
| `switch` | On or off | `ja.shonenjumpplus`, `ja.comicdays`, `ja.comicaction` |
| `stepper` | A number with plus and minus | none yet |
| `segment` | One of a few choices side by side, stored as its index | `zh.manhuagui`, `zh.picacomic`, `zh.boylove` |
| `text` | A line of text; `secure` hides it | `es.olympusscanlation`, `ko.blacktoon`, `multi.sumidoku` |
| `button` | Sends its `notification` to the source | `en.comix`, `ko.blacktoon`, `multi.mangadotnet` |
| `link` | Opens a page | `zh.komiic`, `en.madokami` |
| `login` | Signs in by password, OAuth or the site itself (`method: "web"`), which is also how a reader passes a human check | `ja.shonenjumpplus`, `ja.comicdays`, `ja.comicaction` |
| `page` | A page of more settings | `en.comix`, `multi.mangadotnet` |
| `editable-list` | A list the reader types into, such as blocked groups | `en.webnex`, `en.atsumaru`, `en.lgbtoon` |
| `picker` | One choice from a menu in place | `multi.mangadotnet` |

## Page contents

What a `Page` can hold.

| Name | What it does | Newest merged examples |
|---|---|---|
| `Url` | An image link, with a `PageContext` for the image request and processor | `ja.mangarawjp`, `en.webnex`, `en.chikari` |
| `Text` | Markdown, for novels | `en.novelbuddy`, `en.chikari`, `en.atsumaru` |
| `Image` | An image the source already made, such as from a `Canvas` | `zh.zaimanhua` |
| `Zip` | A file inside a zip archive | none yet |

## Newer functions

Using one of these raises the `minAppVersion` that `aidoku verify` accepts. Everything else works from 0.7.

| Name | What it does | App |
|---|---|---|
| `js::webview_eval_async` | `WebView::eval_async`. Crashes before 0.9, and gave MKissa no result in the app; poll with `eval` | 0.9.0 |
| `js::webview_get_cookies` | Cookies of a web view | 0.9.0 |
| `js::webview_delete_cookie` | Removes a web view cookie | 0.9.0 |
| `js::context_eval_async` | `JsContext` code that returns a promise | 0.8.4 |
| `js::webview_set_rule_list` | Blocks requests in a web view, such as ads and images | 0.8.4 |
| `js::webview_add_user_script` | Runs a script before the site's own | 0.8.4 |
| `html::kind` | Whether a node is an element or text | 0.8.3 |
| `html::child_nodes` | Children including text nodes, for novel text | 0.8.3 |
| `net::get_url` | The address a request ended at after redirects | 0.8.3 |
| `net::set_timeout` | A time limit for one request | 0.8.3 |
| `html::remove` | Takes an element out of the page | 0.8.0 |
| `html::add_class` | Adds a class | 0.8.0 |
| `html::remove_class` | Removes a class | 0.8.0 |
| `html::set_attr` | Sets an attribute | 0.8.0 |
| `html::remove_attr` | Removes an attribute | 0.8.0 |
| `std::parse_date` | `parse_date` and `parse_date_with_options` | 0.7.1 |
| `process_cover_image` | Exported by `CoverImageProcessor` | 0.9.0 |
