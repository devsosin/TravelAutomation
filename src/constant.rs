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

pub enum Subject {
    Planner,
    Course,
    Place,
    Budget,
    Restaurant,
    Accommodation,
    Shopping,
}

impl ToString for Subject {
    fn to_string(&self) -> String {
        match self {
            Subject::Planner => "계획표",
            Subject::Course => "코스",
            Subject::Place => "가볼만한 곳",
            Subject::Budget => "예산", // 경비
            Subject::Restaurant => "맛집",
            Subject::Accommodation => "숙소",
            Subject::Shopping => "쇼핑",
        }
        .into()
    }
}

impl Subject {
    pub fn iter() -> Iter<'static, Subject> {
        static SUBJECTS: [Subject; 7] = [
            Subject::Planner,
            Subject::Course,
            Subject::Place,
            Subject::Budget,
            Subject::Restaurant,
            Subject::Accommodation,
            Subject::Shopping,
        ];

        SUBJECTS.iter()
    }
}
