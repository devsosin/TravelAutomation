use std::slice::Iter;

pub enum Platform {
    NaverBlog,
}

impl ToString for Platform {
    fn to_string(&self) -> String {
        match self {
            Platform::NaverBlog => "NaverBlog",
        }
        .into()
    }
}

pub enum Keyword {
    JapanBudget,
    JapanPlanner,
    JapanRestaurant,
}

impl ToString for Keyword {
    fn to_string(&self) -> String {
        match self {
            Keyword::JapanBudget => "일본여행 예산",
            Keyword::JapanPlanner => "일본여행 계획표",
            Keyword::JapanRestaurant => "일본여행 맛집",
        }
        .into()
    }
}

impl Keyword {
    pub fn iter() -> Iter<'static, Keyword> {
        static KEYWORDS: [Keyword; 3] = [
            Keyword::JapanBudget,
            Keyword::JapanPlanner,
            Keyword::JapanRestaurant,
        ];

        KEYWORDS.iter()
    }
}
