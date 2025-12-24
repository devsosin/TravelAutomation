pub mod constant;
pub mod types;

use crawler::naver_blog::NaverBlogCralwer;
use repository::{
    article::{ArticleRepository, ArticleRepositoryImpl},
    city::{CityRepository, CityRepositoryImpl},
    config::DatabaseServerConfig,
    country::{CountryRepository, CountryRepositoryImpl},
    platform::{PlatformRepository, PlatformRepositoryImpl},
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    constant::{Platform, Subject},
    types::PostList,
};

#[tokio::main]
async fn main() {
    // logging
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| format!("{}=debug", env!("CARGO_CRATE_NAME")).into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    let db_config = DatabaseServerConfig::from_env();
    let pool = db_config.get_pool().await;

    let platform = Platform::NaverBlog;
    let blog_crawler = NaverBlogCralwer::new();

    let platform_repo = PlatformRepositoryImpl::new(pool.clone());
    platform_repo.save(platform.to_string().as_str()).await.ok();

    let article_repo = ArticleRepositoryImpl::new(pool.clone());
    let country_repo = CountryRepositoryImpl::new(pool.clone());
    let city_repo = CityRepositoryImpl::new(pool.clone());

    for country in country_repo.find_all().await.unwrap() {
        for subject in Subject::iter() {
            let query = format!("{}여행 {}", &country.name, &subject.to_string());
            crawl_datas(&blog_crawler, &article_repo, &platform.to_string(), &query).await;
        }
    }

    for city in city_repo.find_all().await.unwrap() {
        for subject in Subject::iter() {
            let query = format!("{}여행 {}", &city.name, &subject.to_string());
            crawl_datas(&blog_crawler, &article_repo, &platform.to_string(), &query).await;
        }
    }
}

async fn crawl_datas(
    blog_crawler: &NaverBlogCralwer,
    article_repo: &ArticleRepositoryImpl,
    platform: &str,
    query: &str,
) {
    let mut page = 1;
    loop {
        let post_list = match blog_crawler
            .get_blogs(&query.to_string(), page, 7, "", "")
            .await
        {
            Ok(d) => PostList::new(
                platform,
                query.to_string().as_str(),
                d.get_posts().iter().map(|p| p.into()).collect(),
            ),
            Err(e) => {
                tracing::error!("Platform: {}, Query: {}", platform, query);
                tracing::error!("Crawl Error: {:?}", e);
                break;
            }
        };

        article_repo.save_many(post_list.into()).await.ok();

        page = page + 1;

        if page > 100 {
            break;
        }
    }
}
