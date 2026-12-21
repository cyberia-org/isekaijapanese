pub const CHANNEL_NAME: &str = "Isekai Japanese School ♡ Certified Teacher Vtuber";
pub const HANDLE: &str = "@IsekaiJapanese";
pub const CREATOR_NAME: &str = "Alisa Saori";
pub const STREAM_SCHEDULE: &str = "12:30～ (JST) Simultaneous YouTube & Twitch";
pub const YOUTUBE_URL: &str = "https://www.youtube.com/@IsekaiJapanese";
pub const TWITCH_URL: &str = "https://www.twitch.tv/cafealisa";
pub const LITLINK_URL: &str = "https://lit.link/japaneseteachervtuber";
pub const MEMBERSHIP_URL: &str = "https://www.youtube.com/channel/UCRFeskPspPBRGGJRc39NMDw/join";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct VideoLesson {
    pub id: u8,
    pub video_id: &'static str,
    pub published: &'static str,
    pub category: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuizItem {
    pub id: u8,
    pub prompt: &'static str,
    pub reading: &'static str,
    pub options: [&'static str; 3],
    pub correct_idx: usize,
    pub explanation: &'static str,
}

pub const CATEGORIES: &[&str] = &[
    "All",
    "Japanese Lessons",
    "Live Quiz",
    "Chat & Tea Time",
    "Immersion",
];

pub const VIDEOS: &[VideoLesson] = &[
    VideoLesson {
        id: 1,
        video_id: "2A0zx7r31kk",
        published: "2026-12-19",
        category: "Japanese Lessons",
        title: "Minna no Nihongo L11-3 — Sentences & Counters",
        summary: "Practice building natural Japanese sentences while keeping counters in mind.",
    },
    VideoLesson {
        id: 2,
        video_id: "v4SkihAM6zk",
        published: "2026-12-16",
        category: "Japanese Lessons",
        title: "Master Onomatopoeia for Natural Phenomena",
        summary: "Learn expressive Japanese sound words for rain, wind, thunder, and sunlight.",
    },
    VideoLesson {
        id: 3,
        video_id: "-ofaIlF5Sr8",
        published: "2026-12-14",
        category: "Japanese Lessons",
        title: "All 3 Japanese Writing Systems with Hololive Names",
        summary: "Understand Kanji, Katakana, and Hiragana together using memorable VTuber names.",
    },
    VideoLesson {
        id: 4,
        video_id: "dI8ZbpgbOP4",
        published: "2026-12-21",
        category: "Live Quiz",
        title: "Can You Get It Right? : Live Quiz Show",
        summary: "Interactive Isekai Japanese School live quiz testing grammar, kanji, and nuance.",
    },
    VideoLesson {
        id: 5,
        video_id: "6Rxp2ekkONE",
        published: "2026-12-07",
        category: "Live Quiz",
        title: "True or False : Live Quiz Show",
        summary: "Fast-paced true-or-false Japanese language challenge with Alisa Saori.",
    },
    VideoLesson {
        id: 6,
        video_id: "Ser7UL--m1Y",
        published: "2026-12-20",
        category: "Chat & Tea Time",
        title: "EN/日本語 Chatting — Season's Greetings",
        summary: "Bilingual chatting stream sharing seasonal greetings and cultural phrases.",
    },
    VideoLesson {
        id: 7,
        video_id: "0vn_jRyejqQ",
        published: "2026-12-18",
        category: "Chat & Tea Time",
        title: "Kemono Tea Time — Studying English at a Café",
        summary: "Cozy café-style bilingual stream balancing Japanese & English study.",
    },
    VideoLesson {
        id: 8,
        video_id: "Sw8sJ1eJgIs",
        published: "2026-12-09",
        category: "Immersion",
        title: "Treasure Hunt in Shashingo (EN/日本語)",
        summary:
            "Learn everyday Japanese vocabulary through photography and exploration in Shashingo.",
    },
];

pub const QUIZ_ITEMS: &[QuizItem] = &[
    QuizItem {
        id: 1,
        prompt: "Which onomatopoeia describes heavy pouring rain?",
        reading: "雨 (あめ · ame)",
        options: ["ざあざあ (zaazaa)", "きらきら (kirakira)", "ふわふわ (fuwafuwa)"],
        correct_idx: 0,
        explanation: "ざあざあ (zaazaa) describes heavy rainfall, while きらきら means sparkling and ふわふわ means fluffy.",
    },
    QuizItem {
        id: 2,
        prompt: "Which counter is used for flat objects like sheets of paper or tickets?",
        reading: "枚 / 冊 / 本",
        options: ["〜本 (-hon)", "〜枚 (-mai)", "〜冊 (-satsu)"],
        correct_idx: 1,
        explanation: "〜枚 (-mai) counts flat items (paper, shirts), 〜本 counts long cylindrical items, and 〜冊 counts bound books.",
    },
    QuizItem {
        id: 3,
        prompt: "What does「お茶 (おちゃ · ocha)」mean in café & tea-ceremony culture?",
        reading: "茶道 (さどう · sadō)",
        options: ["Coffee", "Tea / Green Tea", "Pastry"],
        correct_idx: 1,
        explanation: "お茶 (ocha) means tea (often Japanese green tea); 茶道 (sadō) is the traditional tea ceremony.",
    },
    QuizItem {
        id: 4,
        prompt: "Which script is primarily used for foreign loanwords and many VTuber names?",
        reading: "日本語の文字 (3 Scripts)",
        options: ["カタカナ (Katakana)", "ひらがな (Hiragana)", "漢字 (Kanji)"],
        correct_idx: 0,
        explanation: "カタカナ (Katakana) is used for loanwords, emphasis, and many character/VTuber names.",
    },
];

fn escape_json(input: &str) -> String {
    let mut out = String::with_capacity(input.len() + 8);
    for ch in input.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
    out
}

pub fn filter_videos(category: &str, query: &str) -> Vec<&'static VideoLesson> {
    let cat_norm = category.trim().to_ascii_lowercase();
    let q_norm = query.trim().to_ascii_lowercase();
    VIDEOS
        .iter()
        .filter(|v| {
            cat_norm.is_empty() || cat_norm == "all" || v.category.to_ascii_lowercase() == cat_norm
        })
        .filter(|v| {
            q_norm.is_empty()
                || v.title.to_ascii_lowercase().contains(&q_norm)
                || v.summary.to_ascii_lowercase().contains(&q_norm)
                || v.category.to_ascii_lowercase().contains(&q_norm)
        })
        .collect()
}

pub fn videos_json(category: &str, query: &str) -> String {
    let items = filter_videos(category, query);
    let mut json = String::from("[");
    for (idx, v) in items.iter().enumerate() {
        if idx > 0 {
            json.push(',');
        }
        json.push_str(&format!(
            "{{\"id\":{},\"videoId\":\"{}\",\"published\":\"{}\",\"category\":\"{}\",\"title\":\"{}\",\"summary\":\"{}\"}}",
            v.id,
            escape_json(v.video_id),
            escape_json(v.published),
            escape_json(v.category),
            escape_json(v.title),
            escape_json(v.summary)
        ));
    }
    json.push(']');
    json
}

pub fn playlist_summary_json(ids_csv: &str) -> String {
    let mut unique_ids: Vec<u8> = Vec::new();
    for part in ids_csv.split(',') {
        if let Ok(id) = part.trim().parse::<u8>() {
            if VIDEOS.iter().any(|v| v.id == id) && !unique_ids.contains(&id) {
                unique_ids.push(id);
            }
        }
    }
    let titles: Vec<String> = unique_ids
        .iter()
        .filter_map(|id| VIDEOS.iter().find(|v| v.id == *id))
        .map(|v| format!("\"{}\"", escape_json(v.title)))
        .collect();
    format!(
        "{{\"count\":{},\"items\":[{}]}}",
        unique_ids.len(),
        titles.join(",")
    )
}

pub fn categories_json() -> String {
    let items: Vec<String> = CATEGORIES
        .iter()
        .map(|c| format!("\"{}\"", escape_json(c)))
        .collect();
    format!("[{}]", items.join(","))
}

pub fn quiz_json(index: usize) -> String {
    let item = &QUIZ_ITEMS[index % QUIZ_ITEMS.len()];
    format!(
        "{{\"id\":{},\"total\":{},\"prompt\":\"{}\",\"reading\":\"{}\",\"options\":[\"{}\",\"{}\",\"{}\"]}}",
        item.id,
        QUIZ_ITEMS.len(),
        escape_json(item.prompt),
        escape_json(item.reading),
        escape_json(item.options[0]),
        escape_json(item.options[1]),
        escape_json(item.options[2]),
    )
}

pub fn check_quiz_json(index: usize, choice: usize) -> String {
    let item = &QUIZ_ITEMS[index % QUIZ_ITEMS.len()];
    let correct = choice == item.correct_idx;
    format!(
        "{{\"correct\":{},\"correctIdx\":{},\"explanation\":\"{}\"}}",
        correct,
        item.correct_idx,
        escape_json(item.explanation)
    )
}

pub fn viewport_tier(width: u32) -> &'static str {
    match width {
        0..=359 => "xs",
        360..=639 => "mobile",
        640..=1023 => "tablet",
        1024..=1919 => "desktop",
        _ => "ultrawide",
    }
}

pub fn channel_meta_json() -> String {
    format!(
        "{{\"name\":\"{}\",\"handle\":\"{}\",\"creator\":\"{}\",\"schedule\":\"{}\",\"youtubeUrl\":\"{}\",\"twitchUrl\":\"{}\",\"litlinkUrl\":\"{}\",\"membershipUrl\":\"{}\"}}",
        escape_json(CHANNEL_NAME),
        escape_json(HANDLE),
        escape_json(CREATOR_NAME),
        escape_json(STREAM_SCHEDULE),
        escape_json(YOUTUBE_URL),
        escape_json(TWITCH_URL),
        escape_json(LITLINK_URL),
        escape_json(MEMBERSHIP_URL),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn channel_metadata_matches_verified_youtube_data() {
        assert_eq!(HANDLE, "@IsekaiJapanese");
        assert_eq!(CREATOR_NAME, "Alisa Saori");
        assert!(TWITCH_URL.contains("cafealisa"));
        assert!(LITLINK_URL.contains("japaneseteachervtuber"));
    }

    #[test]
    fn category_filter_returns_expected_counts() {
        assert_eq!(filter_videos("All", "").len(), 8);
        assert_eq!(filter_videos("Japanese Lessons", "").len(), 3);
        assert_eq!(filter_videos("Live Quiz", "").len(), 2);
        assert_eq!(filter_videos("Chat & Tea Time", "").len(), 2);
        assert_eq!(filter_videos("Immersion", "").len(), 1);
    }

    #[test]
    fn search_filter_matches_case_insensitively() {
        let onom = filter_videos("All", "onomatopoeia");
        assert_eq!(onom.len(), 1);
        assert_eq!(onom[0].id, 2);

        let shashingo = filter_videos("Immersion", "shashingo");
        assert_eq!(shashingo.len(), 1);
        assert_eq!(shashingo[0].id, 8);
    }

    #[test]
    fn playlist_summary_deduplicates_and_ignores_invalid_ids() {
        let summary = playlist_summary_json("1, 2, 1, 99, abc, 6");
        assert!(summary.contains("\"count\":3"));
        assert!(summary.contains("Minna no Nihongo"));
        assert!(summary.contains("Onomatopoeia"));
        assert!(summary.contains("Season's Greetings"));
    }

    #[test]
    fn quiz_questions_and_answer_check_work() {
        let q0 = quiz_json(0);
        assert!(q0.contains("pouring rain"));
        assert!(q0.contains("\"total\":4"));

        let ok = check_quiz_json(0, 0);
        assert!(ok.contains("\"correct\":true"));

        let bad = check_quiz_json(0, 2);
        assert!(bad.contains("\"correct\":false"));
    }

    #[test]
    fn viewport_tiers_and_meta_json_work() {
        assert_eq!(viewport_tier(320), "xs");
        assert_eq!(viewport_tier(390), "mobile");
        assert_eq!(viewport_tier(768), "tablet");
        assert_eq!(viewport_tier(1440), "desktop");
        assert_eq!(viewport_tier(2560), "ultrawide");

        let meta = channel_meta_json();
        assert!(meta.starts_with('{') && meta.ends_with('}'));
        assert!(meta.contains("Alisa Saori"));
    }
}
