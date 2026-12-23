use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize)]
pub struct Module {
    pub id: String,
    pub order: usize,
    pub title: String,
    pub subtitle: String,
    pub duration_min: u32,
    pub xp: u32,
    pub analogy: String,
    pub learn_cards: Vec<LessonCard>,
    pub common_mistake: CommonMistake,
    pub quick_quiz: QuickQuiz,
    pub practice: PracticeSpec,
}

#[derive(Debug, Clone, Serialize)]
pub struct LessonCard {
    pub title: String,
    pub explanation: String,
    pub code_example: String,
    pub live_note: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommonMistake {
    pub title: String,
    pub bad_code: String,
    pub good_code: String,
    pub why: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct QuickQuiz {
    pub question: String,
    pub options: Vec<String>,
    pub correct_index: usize,
    pub explanation: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct PracticeSpec {
    pub goal_title: String,
    pub instructions: String,
    pub checklist: Vec<String>,
    pub starter_code: String,
    pub solution_code: String,
    pub hints: Vec<String>,
    pub snippets: Vec<SnippetButton>,
    pub rules: Vec<CheckRule>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SnippetButton {
    pub label: String,
    pub insert: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum CheckRule {
    BalancedTags {
        label: String,
    },
    HasTag {
        tag: String,
        label: String,
    },
    HasTagAtLeast {
        tag: String,
        min: usize,
        label: String,
    },
    HasAttr {
        tag: String,
        attr: String,
        label: String,
    },
    HasAttrContaining {
        tag: String,
        attr: String,
        value: String,
        label: String,
    },
    HasAttrNonEmpty {
        tag: String,
        attr: String,
        label: String,
    },
    SingleH1 {
        label: String,
    },
    HasDoctype {
        label: String,
    },
    HasSubstring {
        text: String,
        label: String,
    },
}

#[derive(Debug, Clone, Serialize)]
pub struct CheatItem {
    pub tag: String,
    pub category: String,
    pub summary: String,
    pub example: String,
    pub tip: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ValidateRequest {
    pub module_id: Option<String>,
    pub html: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CheckResult {
    pub label: String,
    pub passed: bool,
    pub detail: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ValidateResponse {
    pub passed_all: bool,
    pub score: u32,
    pub total: u32,
    pub xp_awarded: u32,
    pub mascot_message: String,
    pub checks: Vec<CheckResult>,
    pub warnings: Vec<String>,
    pub stats: HtmlStats,
}

#[derive(Debug, Clone, Serialize)]
pub struct HtmlStats {
    pub total_tags: usize,
    pub unique_tags: usize,
    pub has_doctype: bool,
    pub unclosed_tags: Vec<String>,
    pub mismatched_tags: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProgressData {
    pub completed_modules: Vec<String>,
    pub xp: u32,
    pub drafts: HashMap<String, String>,
    pub quizzes_passed: Vec<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveDraftRequest {
    pub module_id: String,
    pub html: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct SaveQuizRequest {
    pub module_id: String,
}
