use crate::news::{NewsArticle, NewsImage};
use crate::{Request, Result};
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::sync::LazyLock;

static YOUTUBE_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"youtube(-nocookie)?\.com/embed/(?P<id>[a-zA-Z0-9_-]+)").unwrap());
static TWEET_REGEX: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"https://(twitter|x)\.com/[^"?/]+/status/[0-9]+"#).unwrap());

/// Text with a consistent formatting.
#[derive(Clone, Debug, Default, Serialize)]
pub struct NewsText {
    pub text: String,

    /// Url the text links to. May be a relative url or a fragment (`#...`) if it points to another
    /// Crunchyroll page or to a section within the article.
    pub link: Option<String>,
    pub bold: bool,
    pub italic: bool,
    pub underline: bool,
    pub strikethrough: bool,
}

/// Element of the content of a news article.
#[allow(clippy::large_enum_variant)]
#[derive(Clone, Debug, Serialize)]
pub enum NewsBlock {
    /// A paragraph. Line breaks are represented by a [`NewsText`] which only contains `\n`.
    Paragraph(Vec<NewsText>),
    Heading {
        /// Level of the heading, like the `h1` - `h6` html elements.
        level: u8,
        text: Vec<NewsText>,
    },
    List {
        ordered: bool,
        items: Vec<Vec<NewsBlock>>,
    },
    Quote(Vec<NewsBlock>),
    Image {
        image: NewsImage,
        caption: Vec<NewsBlock>,
    },
    /// Url of a YouTube video.
    YoutubeVideo(String),
    /// Url of a post on X / Twitter.
    Tweet(String),
    /// A table as raw html.
    Table(String),
    /// Any other embedded content as raw html, e.g. a Spotify player or a quiz.
    Embed(String),
    HorizontalRule,
}

/// Content of a news article. Promotional elements like banners and links to related articles are
/// not included.
#[derive(Clone, Debug, Default, Serialize, Request)]
pub struct NewsArticleContent {
    pub body: Vec<NewsBlock>,
    /// Text which is shown below the article, usually a short description of the author.
    pub footnote: Vec<NewsBlock>,
}

impl<'de> Deserialize<'de> for NewsArticleContent {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct RawResult {
            story: RawStory,
        }

        #[derive(Deserialize)]
        struct RawStory {
            content: RawContent,
        }

        #[derive(Deserialize)]
        struct RawContent {
            body: Vec<RawComponent>,
            footnote: RawNode,
        }

        let content = RawResult::deserialize(deserializer)?.story.content;

        Ok(Self {
            body: content
                .body
                .into_iter()
                .flat_map(RawComponent::into_blocks)
                .collect(),
            footnote: content.footnote.into_blocks(),
        })
    }
}

/// The components out of which an article is built.
#[allow(clippy::large_enum_variant)]
#[derive(Deserialize)]
#[serde(tag = "component", rename_all = "lowercase")]
enum RawComponent {
    RichText {
        #[serde(default)]
        headline: String,
        content: RawNode,
    },
    RichTextIndention {
        content: RawNode,
    },
    /// A collapsible text.
    SummaryDetail {
        summary: String,
        description: RawNode,
    },
    ColumnsWidget {
        items: Vec<RawComponent>,
    },
    Image {
        image: NewsImage,
        caption: RawNode,
    },
    YoutubeEmbed {
        youtube: String,
    },
    TwitterEmbed {
        tweet: String,
    },
    TablePanel {
        table: RawTable,
    },
    IframeEmbed {
        iframe: String,
    },
    HtmlEmbed {
        htmlembed: String,
    },
    RiddleEmbed {
        riddle: String,
    },
    CardPanel,
    #[serde(rename = "article_banner_panel")]
    ArticleBannerPanel,
    #[cfg(not(feature = "__test_strict"))]
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
struct RawTable {
    content: String,
}

/// The nodes out of which a rich text is built.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawNode {
    Doc {
        #[serde(default)]
        content: Vec<RawNode>,
    },
    Paragraph {
        #[serde(default)]
        content: Vec<RawNode>,
    },
    Heading {
        attrs: RawHeadingAttrs,
        #[serde(default)]
        content: Vec<RawNode>,
    },
    BulletList {
        #[serde(default)]
        content: Vec<RawNode>,
    },
    OrderedList {
        #[serde(default)]
        content: Vec<RawNode>,
    },
    ListItem {
        #[serde(default)]
        content: Vec<RawNode>,
    },
    Blockquote {
        #[serde(default)]
        content: Vec<RawNode>,
    },
    Text {
        text: String,
        #[serde(default)]
        marks: Vec<RawMark>,
    },
    Emoji {
        attrs: RawEmojiAttrs,
    },
    HardBreak,
    HorizontalRule,
    Image {
        attrs: RawImageAttrs,
    },
    Blok {
        attrs: RawBlokAttrs,
    },
    #[cfg(not(feature = "__test_strict"))]
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
struct RawHeadingAttrs {
    level: u8,
}

#[derive(Deserialize)]
struct RawImageAttrs {
    src: String,
    /// Usually a string but some older articles have a boolean here.
    #[serde(default)]
    alt: Value,
}

#[derive(Deserialize)]
struct RawEmojiAttrs {
    emoji: String,
}

#[derive(Deserialize)]
struct RawBlokAttrs {
    #[serde(deserialize_with = "crate::internal::serde::deserialize_maybe_null_to_default")]
    body: Vec<RawComponent>,
}

/// Formatting of a text node.
#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
enum RawMark {
    Bold,
    Italic,
    Underline,
    Strike,
    Link {
        attrs: RawLinkAttrs,
    },
    /// Color and other formatting which only has a visual purpose on the website.
    #[serde(
        alias = "textStyle",
        alias = "anchor",
        alias = "superscript",
        alias = "subscript"
    )]
    Styled,
    #[cfg(not(feature = "__test_strict"))]
    #[serde(other)]
    Unknown,
}

#[derive(Deserialize)]
struct RawLinkAttrs {
    href: Option<String>,
}

impl RawComponent {
    fn into_blocks(self) -> Vec<NewsBlock> {
        match self {
            RawComponent::RichText { headline, content } => with_headline(headline, content),
            RawComponent::RichTextIndention { content } => {
                vec![NewsBlock::Quote(content.into_blocks())]
            }
            RawComponent::SummaryDetail {
                summary,
                description,
            } => with_headline(summary, description),
            RawComponent::ColumnsWidget { items } => {
                items.into_iter().flat_map(Self::into_blocks).collect()
            }
            RawComponent::Image { image, caption } => vec![NewsBlock::Image {
                image,
                caption: caption.into_blocks(),
            }],
            RawComponent::YoutubeEmbed { youtube } => match YOUTUBE_REGEX.captures(&youtube) {
                Some(capture) => vec![NewsBlock::YoutubeVideo(format!(
                    "https://www.youtube.com/watch?v={}",
                    &capture["id"]
                ))],
                None => into_embed(youtube),
            },
            RawComponent::TwitterEmbed { tweet } => match TWEET_REGEX.find(&tweet) {
                Some(url) => vec![NewsBlock::Tweet(url.as_str().to_string())],
                None => into_embed(tweet),
            },
            RawComponent::TablePanel { table } => vec![NewsBlock::Table(table.content)],
            RawComponent::IframeEmbed { iframe } => into_embed(iframe),
            RawComponent::HtmlEmbed { htmlembed } => into_embed(htmlembed),
            RawComponent::RiddleEmbed { riddle } => into_embed(riddle),
            RawComponent::CardPanel | RawComponent::ArticleBannerPanel => vec![],
            #[cfg(not(feature = "__test_strict"))]
            RawComponent::Unknown => vec![],
        }
    }
}

impl RawNode {
    fn into_blocks(self) -> Vec<NewsBlock> {
        match self {
            RawNode::Doc { content } | RawNode::ListItem { content } => {
                content.into_iter().flat_map(Self::into_blocks).collect()
            }
            RawNode::Paragraph { content } => into_text_blocks(content, NewsBlock::Paragraph),
            RawNode::Heading { attrs, content } => {
                into_text_blocks(content, |text| NewsBlock::Heading {
                    level: attrs.level,
                    text,
                })
            }
            RawNode::BulletList { content } => vec![into_list(content, false)],
            RawNode::OrderedList { content } => vec![into_list(content, true)],
            RawNode::Blockquote { content } => vec![NewsBlock::Quote(
                content.into_iter().flat_map(Self::into_blocks).collect(),
            )],
            RawNode::Text { .. } | RawNode::Emoji { .. } | RawNode::HardBreak => {
                into_text_blocks(vec![self], NewsBlock::Paragraph)
            }
            RawNode::HorizontalRule => vec![NewsBlock::HorizontalRule],
            RawNode::Image { attrs } => vec![NewsBlock::Image {
                image: NewsImage::new(
                    attrs.src,
                    attrs.alt.as_str().unwrap_or_default().to_string(),
                ),
                caption: vec![],
            }],
            RawNode::Blok { attrs } => attrs
                .body
                .into_iter()
                .flat_map(RawComponent::into_blocks)
                .collect(),
            #[cfg(not(feature = "__test_strict"))]
            RawNode::Unknown => vec![],
        }
    }
}

fn with_headline(headline: String, content: RawNode) -> Vec<NewsBlock> {
    let headline = (!headline.is_empty()).then(|| NewsBlock::Heading {
        level: 2,
        text: vec![into_text(headline, vec![])],
    });
    headline.into_iter().chain(content.into_blocks()).collect()
}

fn into_embed(html: String) -> Vec<NewsBlock> {
    if html.is_empty() {
        vec![]
    } else {
        vec![NewsBlock::Embed(html)]
    }
}

fn into_list(items: Vec<RawNode>, ordered: bool) -> NewsBlock {
    NewsBlock::List {
        ordered,
        items: items.into_iter().map(RawNode::into_blocks).collect(),
    }
}

/// Nodes like images can be placed within a text. The text is split at these nodes to not lose the
/// order. Texts which are only used as spacer are removed.
fn into_text_blocks(
    nodes: Vec<RawNode>,
    into_block: impl Fn(Vec<NewsText>) -> NewsBlock,
) -> Vec<NewsBlock> {
    let mut blocks = vec![];
    let mut text = vec![];

    let into_block = |text: Vec<NewsText>| {
        text.iter()
            .any(|t| !t.text.trim().is_empty())
            .then(|| into_block(text))
    };

    for node in nodes {
        match node {
            RawNode::Text { text: raw, marks } => text.push(into_text(raw, marks)),
            RawNode::Emoji { attrs } => text.push(into_text(attrs.emoji, vec![])),
            RawNode::HardBreak => text.push(into_text("\n".to_string(), vec![])),
            node => {
                blocks.extend(into_block(std::mem::take(&mut text)));
                blocks.extend(node.into_blocks());
            }
        }
    }
    blocks.extend(into_block(text));

    blocks
}

fn into_text(text: String, marks: Vec<RawMark>) -> NewsText {
    let mut news_text = NewsText {
        text,
        ..Default::default()
    };

    for mark in marks {
        match mark {
            RawMark::Bold => news_text.bold = true,
            RawMark::Italic => news_text.italic = true,
            RawMark::Underline => news_text.underline = true,
            RawMark::Strike => news_text.strikethrough = true,
            RawMark::Link { attrs } => news_text.link = attrs.href.filter(|h| !h.is_empty()),
            RawMark::Styled => (),
            #[cfg(not(feature = "__test_strict"))]
            RawMark::Unknown => (),
        }
    }

    news_text
}

impl NewsArticle {
    /// Get the content of this article.
    pub async fn content(&self) -> Result<NewsArticleContent> {
        let endpoint = format!(
            "https://cr-news-api-service.prd.crunchyrollsvc.com/v1/{}/stories",
            self.executor.details.locale
        );
        self.executor
            .get(endpoint)
            .query(&[("slug", &self.slug)])
            .request()
            .await
    }
}
