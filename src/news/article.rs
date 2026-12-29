use crate::common::{Pagination, PaginationData, PaginationNextType};
use crate::date::DateTime;
use crate::{Crunchyroll, Executor, Request, enum_values, options};
use futures_util::FutureExt;
use serde::de::Error;
use serde::{Deserialize, Deserializer, Serialize};
use serde_json::{Map, Value};
use std::collections::HashMap;
use std::sync::Arc;

enum_values! {
    /// Categories to filter news articles by. Every category contains the articles of the
    /// [`NewsArticleType`] with the same name.
    pub enum NewsCategory {
        LatestNews = "Latest News"
        Announcements = "Announcements"
        DeepDives = "Deep Dives"
        Features = "Features"
        Guides = "Guides"
        Interviews = "Interviews"
        Quizzes = "Quizzes"
        SeasonalLineup = "Seasonal Lineup"
    }
}

enum_values! {
    /// Type of a news article.
    pub enum NewsArticleType {
        LatestNews = "generalnews"
        Announcements = "announcement"
        DeepDives = "deepdives"
        Features = "generalfeature"
        Guides = "guides"
        Interviews = "interviews"
        Quizzes = "quizzes"
        SeasonalLineup = "seasonallineup"
    }
}

enum_values! {
    /// Topic a news article is about.
    pub enum NewsTopic {
        AnimeAwards = "animeawards"
        CrunchyrollExpo = "crunchyrollexpo"
        Games = "games"
        Manga = "manga"
        Merch = "merch"
        Movies = "movies"
        Music = "music"
        Podcasts = "podcasts"
    }
}

/// Image of a [`NewsArticle`] or [`NewsAuthor`].
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "__test_strict", serde(deny_unknown_fields))]
#[cfg_attr(not(feature = "__test_strict"), serde(default))]
pub struct NewsImage {
    #[serde(rename = "filename")]
    pub source: String,
    /// Alternative text which describes the image. Not set on all images.
    #[serde(default)]
    #[serde(deserialize_with = "crate::internal::serde::deserialize_maybe_null_to_default")]
    pub alt: String,

    #[cfg(feature = "__test_strict")]
    id: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    fieldtype: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    name: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    title: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    focus: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    copyright: Option<crate::StrictValue>,
    // the field has the same name as the public one but contains the origin of the image, which is
    // always empty
    #[cfg(feature = "__test_strict")]
    #[serde(rename = "source")]
    image_origin: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    content_type: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    is_external_url: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    is_private: Option<crate::StrictValue>,
    #[cfg(feature = "__test_strict")]
    meta_data: Option<crate::StrictValue>,
}

impl NewsImage {
    // the update is only needed for the additional fields of the `__test_strict` feature
    #[allow(clippy::needless_update)]
    pub(crate) fn new(source: String, alt: String) -> Self {
        Self {
            source,
            alt,
            ..Default::default()
        }
    }
}

/// Author of a [`NewsArticle`].
#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[cfg_attr(feature = "__test_strict", serde(deny_unknown_fields))]
#[cfg_attr(not(feature = "__test_strict"), serde(default))]
pub struct NewsAuthor {
    #[serde(rename = "uuid")]
    pub id: String,
    /// Path of the author page, relative to `https://www.crunchyroll.com/news/`.
    pub slug: String,

    pub name: String,
    /// Job title of the author, e.g. `Contributing Writer`. May be empty.
    #[serde(default)]
    pub title: String,
    /// Profile picture of the author.
    #[serde(default)]
    #[serde(deserialize_with = "deserialize_maybe_empty_image")]
    pub headshot: Option<NewsImage>,

    #[cfg(feature = "__test_strict")]
    component: crate::StrictValue,
}

/// A news article. Use [`NewsArticle::content`] to get the actual text of it.
#[derive(Clone, Debug, Deserialize, Serialize, smart_default::SmartDefault, Request)]
#[cfg_attr(feature = "__test_strict", serde(deny_unknown_fields))]
#[cfg_attr(not(feature = "__test_strict"), serde(default))]
pub struct NewsArticle {
    #[serde(skip)]
    pub(crate) executor: Arc<Executor>,

    #[serde(rename = "uuid")]
    pub id: String,
    /// Path of the article, relative to `https://www.crunchyroll.com/news/`.
    pub slug: String,

    #[serde(rename = "headline")]
    pub title: String,
    /// Short sentence which summarizes the article.
    #[serde(rename = "lead")]
    pub description: String,

    pub article_type: NewsArticleType,
    /// Topic of the article. Is [`None`] for most articles as it's only set if the article isn't
    /// about anime in general.
    #[serde(rename = "category")]
    #[serde(deserialize_with = "crate::internal::serde::deserialize_empty_pre_string_to_none")]
    pub topic: Option<NewsTopic>,
    /// Human-readable tags, mostly the names of the series the article is about.
    #[serde(rename = "tag_list")]
    pub tags: Vec<String>,

    pub authors: Vec<NewsAuthor>,
    /// Is [`None`] for a few articles.
    #[serde(deserialize_with = "deserialize_maybe_empty_image")]
    pub thumbnail: Option<NewsImage>,

    #[serde(rename = "created_at")]
    #[default(crate::date::epoch())]
    pub publish_date: DateTime,
    #[serde(rename = "updated_at")]
    #[default(crate::date::epoch())]
    pub update_date: DateTime,

    #[cfg(feature = "__test_strict")]
    component: crate::StrictValue,
    // same as `created_at` but without timezone
    #[cfg(feature = "__test_strict")]
    article_date: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    legacyid: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    crcms_guid: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    has_comments: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    has_social_sharing: crate::StrictValue,
    #[cfg(feature = "__test_strict")]
    legacy_thumbnail_background: crate::StrictValue,
}

/// The api only delivers the ids of the authors within an article. The authors itself are
/// delivered separately and are getting merged into the articles while deserializing.
#[derive(Clone, Debug, Default, Request)]
#[request(executor(articles))]
struct NewsBulkResult {
    articles: Vec<NewsArticle>,
    total: u32,
}

impl<'de> Deserialize<'de> for NewsBulkResult {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[cfg_attr(feature = "__test_strict", serde(deny_unknown_fields))]
        struct RawNewsBulkResult {
            stories: Vec<Map<String, Value>>,
            rels: Vec<Map<String, Value>>,
            total: u32,
        }

        let raw = RawNewsBulkResult::deserialize(deserializer)?;

        let rels: HashMap<String, Value> = raw
            .rels
            .into_iter()
            .map(flatten_content)
            .filter_map(|rel| Some((rel.get("uuid")?.as_str()?.to_string(), rel.into())))
            .collect();

        let articles = raw
            .stories
            .into_iter()
            .map(|story| {
                let mut story = flatten_content(story);
                if let Some(Value::Array(authors)) = story.get_mut("authors") {
                    *authors = authors
                        .iter()
                        .filter_map(|id| rels.get(id.as_str()?).cloned())
                        .collect()
                }
                serde_json::from_value(story.into())
            })
            .collect::<Result<Vec<NewsArticle>, _>>()
            .map_err(|e| Error::custom(e.to_string()))?;

        Ok(Self {
            articles,
            total: raw.total,
        })
    }
}

impl From<NewsBulkResult> for PaginationData<NewsArticle> {
    fn from(value: NewsBulkResult) -> Self {
        Self {
            data: value.articles,
            next_type: PaginationNextType::Total(value.total),
        }
    }
}

/// Move all fields of the nested `content` object to the top level.
fn flatten_content(mut map: Map<String, Value>) -> Map<String, Value> {
    if let Some(Value::Object(mut content)) = map.remove("content") {
        map.append(&mut content)
    }
    map
}

/// Images which aren't set are either an empty object or have an empty source.
fn deserialize_maybe_empty_image<'de, D>(deserializer: D) -> Result<Option<NewsImage>, D::Error>
where
    D: Deserializer<'de>,
{
    let Some(map) = Option::<Map<String, Value>>::deserialize(deserializer)? else {
        return Ok(None);
    };

    match map.get("filename").and_then(Value::as_str) {
        Some(source) if !source.is_empty() => serde_json::from_value(map.into())
            .map(Some)
            .map_err(|e| Error::custom(e.to_string())),
        _ => Ok(None),
    }
}

options! {
    /// Options how to query news articles.
    NewsOptions;
    /// Specifies the categories of the articles. Articles of all categories are returned if not
    /// set.
    categories(Vec<NewsCategory>, "category") = None
}

impl Crunchyroll {
    /// Returns news articles, sorted from newest to oldest. The articles are returned in the
    /// language which is set via [`crate::auth::CrunchyrollBuilder::locale`] or in english if
    /// Crunchyroll doesn't publish news in this language.
    ///
    /// *Note*: The maximum [`Pagination::page_size`] is 20, Crunchyroll returns an error for higher
    /// values.
    pub fn news(&self, options: NewsOptions) -> Pagination<NewsArticle> {
        Pagination::new(
            |options| {
                async move {
                    let endpoint = format!(
                        "https://cr-news-api-service.prd.crunchyrollsvc.com/v1/{}/stories/search",
                        options.executor.details.locale
                    );
                    let result: NewsBulkResult = options
                        .executor
                        .get(endpoint)
                        .query(&options.query)
                        .query(&[("page", options.page), ("page_size", options.page_size)])
                        .request()
                        .await?;
                    Ok(result.into())
                }
                .boxed()
            },
            self.executor.clone(),
            Some(options.into_query()),
            None,
        )
    }
}
