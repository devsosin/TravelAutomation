pub mod constant;
pub mod types;

use crawler::naver_blog::NaverBlogCralwer;
use repository::{
    article::{ArticleRepository, ArticleRepositoryImpl},
    config::DatabaseServerConfig,
    keyword::{KeywordRepository, KeywordRepositoryImpl},
    platform::{PlatformRepository, PlatformRepositoryImpl},
};

use crate::{
    constant::{Keyword, Platform},
    types::PostList,
};

#[tokio::main]
async fn main() {
    let db_config = DatabaseServerConfig::from_env();
    let pool = db_config.get_pool().await;

    let platform = Platform::NaverBlog;
    let blog_crawler = NaverBlogCralwer::new();

    let platform_repo = PlatformRepositoryImpl::new(pool.clone());
    platform_repo.save(platform.to_string().as_str()).await.ok();

    let keyword_repo = KeywordRepositoryImpl::new(pool.clone());
    for keyword in Keyword::iter() {
        keyword_repo.save(keyword.to_string().as_str()).await.ok();
    }

    let article_repo = ArticleRepositoryImpl::new(pool.clone());

    for query in Keyword::iter() {
        let mut page = 1;
        loop {
            let post_list = match blog_crawler
                .get_blogs(&query.to_string(), page, 7, "", "")
                .await
            {
                Ok(d) => PostList::new(
                    platform.to_string().as_str(),
                    query.to_string().as_str(),
                    d.get_posts().iter().map(|p| p.into()).collect(),
                ),
                Err(e) => break,
            };

            article_repo.save_many(post_list.into()).await.ok();

            page = page + 1;

            // if page > 5 {
            //     break;
            // }
        }
    }
}
