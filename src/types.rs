use chrono::{DateTime, Utc};
use crawler::naver_blog::dto::response::Post as PostData;
use repository::article::model::{NewArticle, NewArticleList};

pub struct PostList {
    platform: String,
    keyword: String,
    posts: Vec<Post>,
}

impl PostList {
    pub fn new(platform: &str, keyword: &str, posts: Vec<Post>) -> Self {
        Self {
            platform: platform.into(),
            keyword: keyword.into(),
            posts,
        }
    }
}

impl Into<NewArticleList> for PostList {
    fn into(self) -> NewArticleList {
        NewArticleList::new(
            &self.platform,
            &self.keyword,
            self.posts.iter().map(|p| p.into()).collect(),
        )
    }
}

pub struct Post {
    article_id: String,
    title: String,
    description: String,
    link: String,
    writer: String,
    writed_at: DateTime<Utc>,
}

impl Post {
    pub fn new(
        article_id: &str,
        title: &str,
        description: &str,
        link: &str,
        writer: &str,
        writed_at: DateTime<Utc>,
    ) -> Self {
        Self {
            article_id: article_id.into(),
            title: title.into(),
            description: description.into(),
            link: link.into(),
            writer: writer.into(),
            writed_at,
        }
    }
}

impl From<&PostData> for Post {
    fn from(p: &PostData) -> Self {
        Post {
            article_id: p.get_log_no().to_string(),
            title: p
                .get_title()
                .replace("<strong class=\"search_keyword\">", "")
                .replace("</strong>", ""),
            description: p
                .get_contents()
                .replace("<strong class=\"search_keyword\">", "")
                .replace("</strong>", ""),
            link: p.get_url().into(),
            // p.get_nickname(), p.get_blog_name()
            writer: p.get_blog_id().into(),
            writed_at: p.get_add_date(),
        }
    }
}

impl Into<NewArticle> for &Post {
    fn into(self) -> NewArticle {
        NewArticle::new(
            &self.article_id,
            &self.title,
            &self.description,
            &self.link,
            &self.writer,
            self.writed_at,
        )
    }
}
