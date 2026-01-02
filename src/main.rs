pub mod constant;
pub mod types;

use std::{collections::HashMap, time::Duration};

use chrono::Utc;
use crawler::naver_blog::NaverBlogCralwer;
use repository::{
    article::{ArticleRepository, ArticleRepositoryImpl},
    city::{CityRepository, CityRepositoryImpl},
    config::DatabaseServerConfig,
    country::{CountryRepository, CountryRepositoryImpl, entity::Country},
    crawl::CrawlCheckRepositoryImpl,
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
    let crawl_checker_repo = CrawlCheckRepositoryImpl::new(pool.clone());

    loop {
        // db에서 크롤타임 확인
        let crawled_at = crawl_checker_repo.get_last_crawl().await.unwrap();

        if (Utc::now() - crawled_at).num_days() < 7 {
            // 10분마다 체크
            time::sleep(Duration::from_mins(10)).await;
            continue;
        }

        crawl_checker_repo.update().await.unwrap();

        let mut countries = country_repo.find_all().await.unwrap();
        countries.push(Country::new("유럽"));
        countries.push(Country::new("국내"));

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
            .get_blogs(&query.to_string(), page, 20, "week", "recent")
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

        if let Err(e) = article_repo.save_many(post_list.into()).await {
            tracing::error!("save error: {:?}", e);
        }

        page = page + 1;
        time::sleep(Duration::from_secs(1)).await;
    }
}

#[cfg(test)]
mod tests {
    use chrono::{TimeZone, Utc};

    #[tokio::test]
    async fn test_sub_days() {
        let crawled_at = Utc::with_ymd_and_hms(&Utc, 2025, 12, 20, 2, 50, 43).unwrap();
        let now = Utc::now();

        println!("Now           : {}", now.naive_local());
        println!("Crawled_at    : {}", crawled_at.naive_local());
        println!("Days Diff     : {}", (now - crawled_at).num_days());
    }
}
