mod curriculum;
mod models;
mod validator;

use std::fs;
use std::path::PathBuf;
use std::sync::Arc;

use axum::{
    extract::State,
    http::StatusCode,
    response::{Html, IntoResponse},
    routing::{get, post},
    Json, Router,
};
use tokio::sync::RwLock;
use tower_http::services::ServeDir;

use models::{
    CheatItem, Module, ProgressData, SaveDraftRequest, SaveQuizRequest, ValidateRequest,
    ValidateResponse,
};

#[derive(Clone)]
struct AppState {
    modules: Arc<Vec<Module>>,
    cheatsheet: Arc<Vec<CheatItem>>,
    progress: Arc<RwLock<ProgressData>>,
    progress_path: PathBuf,
}

fn load_progress(path: &PathBuf) -> ProgressData {
    match fs::read_to_string(path) {
        Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
        Err(_) => ProgressData::default(),
    }
}

fn persist_progress(path: &PathBuf, data: &ProgressData) {
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(data) {
        let _ = fs::write(path, json);
    }
}

async fn index() -> impl IntoResponse {
    match fs::read_to_string("static/index.html") {
        Ok(content) => Html(content).into_response(),
        Err(_) => (StatusCode::INTERNAL_SERVER_ERROR, "Missing static/index.html").into_response(),
    }
}

async fn get_modules(State(state): State<AppState>) -> Json<Vec<Module>> {
    Json((*state.modules).clone())
}

async fn get_cheatsheet(State(state): State<AppState>) -> Json<Vec<CheatItem>> {
    Json((*state.cheatsheet).clone())
}

async fn get_progress(State(state): State<AppState>) -> Json<ProgressData> {
    let guard = state.progress.read().await;
    Json(guard.clone())
}

async fn save_draft(
    State(state): State<AppState>,
    Json(payload): Json<SaveDraftRequest>,
) -> Json<ProgressData> {
    let mut guard = state.progress.write().await;
    guard.drafts.insert(payload.module_id, payload.html);
    persist_progress(&state.progress_path, &guard);
    Json(guard.clone())
}

async fn save_quiz(
    State(state): State<AppState>,
    Json(payload): Json<SaveQuizRequest>,
) -> Json<ProgressData> {
    let mut guard = state.progress.write().await;
    if !guard.quizzes_passed.contains(&payload.module_id) {
        guard.quizzes_passed.push(payload.module_id);
        guard.xp += 25;
        persist_progress(&state.progress_path, &guard);
    }
    Json(guard.clone())
}

async fn reset_progress(State(state): State<AppState>) -> Json<ProgressData> {
    let mut guard = state.progress.write().await;
    *guard = ProgressData::default();
    persist_progress(&state.progress_path, &guard);
    Json(guard.clone())
}

async fn validate_html(
    State(state): State<AppState>,
    Json(payload): Json<ValidateRequest>,
) -> Json<ValidateResponse> {
    let (rules, xp, module_id) = match &payload.module_id {
        Some(id) => match state.modules.iter().find(|m| &m.id == id) {
            Some(m) => (m.practice.rules.clone(), m.xp, Some(m.id.clone())),
            None => (Vec::new(), 0, None),
        },
        None => (Vec::new(), 0, None),
    };

    let mut result = validator::evaluate_html(&payload.html, &rules, xp);

    if let Some(id) = module_id {
        let mut guard = state.progress.write().await;
        guard.drafts.insert(id.clone(), payload.html);
        if result.passed_all && !guard.completed_modules.contains(&id) {
            guard.completed_modules.push(id);
            guard.xp += xp;
        } else if result.passed_all {
            result.xp_awarded = 0;
        }
        persist_progress(&state.progress_path, &guard);
    }

    Json(result)
}

async fn health() -> &'static str {
    "ok"
}

#[tokio::main]
async fn main() {
    let progress_path = PathBuf::from("data/progress.json");
    let progress = load_progress(&progress_path);

    let state = AppState {
        modules: Arc::new(curriculum::build_curriculum()),
        cheatsheet: Arc::new(curriculum::build_cheatsheet()),
        progress: Arc::new(RwLock::new(progress)),
        progress_path,
    };

    let app = Router::new()
        .route("/", get(index))
        .route("/health", get(health))
        .route("/api/modules", get(get_modules))
        .route("/api/cheatsheet", get(get_cheatsheet))
        .route("/api/progress", get(get_progress))
        .route("/api/progress/draft", post(save_draft))
        .route("/api/progress/quiz", post(save_quiz))
        .route("/api/progress/reset", post(reset_progress))
        .route("/api/validate", post(validate_html))
        .nest_service("/static", ServeDir::new("static"))
        .with_state(state);

    let port: u16 = std::env::var("PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(3000);
    let addr = format!("0.0.0.0:{port}");
    let listener = tokio::net::TcpListener::bind(&addr)
        .await
        .expect("Failed to bind port");

    println!("OtterHTML corriendo en http://localhost:{port}");
    axum::serve(listener, app).await.expect("Server error");
}
