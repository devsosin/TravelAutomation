pub mod constant;
pub mod types;

use std::{collections::HashMap, time::Duration};

use crawler::naver_blog::NaverBlogCralwer;
use repository::{
    article::{ArticleRepository, ArticleRepositoryImpl},
    city::{CityRepository, CityRepositoryImpl},
    config::DatabaseServerConfig,
    country::{CountryRepository, CountryRepositoryImpl},
    platform::{PlatformRepository, PlatformRepositoryImpl},
};
use tokio::time;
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

    let countries = country_repo.find_all().await.unwrap();

    let id2country = countries
        .iter()
        .map(|c| (c.id, c.name.clone()))
        .collect::<HashMap<i16, String>>();

    for country in countries {
        for subject in Subject::iter() {
            let query = format!("{} 여행 {}", &country.name, &subject.to_string());
            crawl_datas(&blog_crawler, &article_repo, &platform.to_string(), &query).await;
        }
    }

    for city in city_repo.find_all().await.unwrap() {
        let country_name = id2country.get(&city.country_id.unwrap()).unwrap();
        for subject in Subject::iter() {
            let query = format!(
                "{} {} 여행 {}",
                &country_name,
                &city.name,
                &subject.to_string()
            );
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
    let mut last_page = 0;

    loop {
        let post_list = match blog_crawler
            .get_blogs(&query.to_string(), page, 20, "", "")
            .await
        {
            Ok(d) => {
                // tracing::info!("Query: {}, total count: {}", query, d.get_total_count());
                last_page = d.get_total_count() / 3000;
                if last_page > 1000 {
                    last_page = last_page / 10;
                }

                PostList::new(
                    platform,
                    query.to_string().as_str(),
                    d.get_posts().iter().map(|p| p.into()).collect(),
                )
            }
            Err(e) => {
                tracing::error!("Platform: {}, Query: {}", platform, query);
                tracing::error!("Crawl Error: {:?}", e);
                break;
            }
        };

        article_repo.save_many(post_list.into()).await.ok();

        page = page + 1;

        if page > last_page {
            break;
        }

        time::sleep(Duration::from_secs(1)).await;
    }
}
