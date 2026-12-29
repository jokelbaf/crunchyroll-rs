use crate::utils::SESSION;
use crunchyroll_rs::news::{NewsArticleType, NewsCategory, NewsOptions};
use futures_util::StreamExt;

mod utils;

#[tokio::test]
async fn news() {
    let crunchy = SESSION.get().await.unwrap();

    assert_result!(crunchy.news(Default::default()).next().await.unwrap())
}

#[tokio::test]
async fn news_by_category() {
    let crunchy = SESSION.get().await.unwrap();

    let article = crunchy
        .news(NewsOptions::default().categories(vec![NewsCategory::Announcements]))
        .next()
        .await
        .unwrap();
    assert_result!(article);
    assert_eq!(
        article.unwrap().article_type,
        NewsArticleType::Announcements
    )
}

#[tokio::test]
async fn news_content() {
    let crunchy = SESSION.get().await.unwrap();

    let article = crunchy
        .news(Default::default())
        .next()
        .await
        .unwrap()
        .unwrap();
    assert_result!(article.content().await)
}
