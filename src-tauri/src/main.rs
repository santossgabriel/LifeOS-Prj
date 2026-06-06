use chrono::{Datelike, Duration, Local};
use serde::{Deserialize, Serialize};
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use sqlx::{FromRow, SqlitePool};
use std::str::FromStr;
use tauri::{Manager, State};
use uuid::Uuid;

#[derive(Clone)]
struct AppState {
    db: SqlitePool,
}

fn now() -> String {
    Local::now().to_rfc3339()
}

fn new_id() -> String {
    Uuid::new_v4().to_string()
}

async fn init_db(app: &tauri::App) -> Result<SqlitePool, String> {
    let dir = app
        .path()
        .app_data_dir()
        .map_err(|err| format!("Diretório de dados indisponível: {err}"))?;
    std::fs::create_dir_all(&dir).map_err(|err| format!("Falha ao criar app data dir: {err}"))?;
    let db_path = dir.join("lifeos.db");
    let options = SqliteConnectOptions::from_str(db_path.to_string_lossy().as_ref())
        .map_err(|err| format!("SQLite path inválido: {err}"))?
        .create_if_missing(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await
        .map_err(|err| format!("Falha ao conectar SQLite: {err}"))?;
    migrate(&pool).await?;
    seed(&pool).await?;
    Ok(pool)
}

async fn migrate(db: &SqlitePool) -> Result<(), String> {
    let statements = [
        "PRAGMA foreign_keys = ON",
        "CREATE TABLE IF NOT EXISTS weeks (id TEXT PRIMARY KEY, title TEXT NOT NULL, start_date TEXT NOT NULL, end_date TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS weekly_reviews (id TEXT PRIMARY KEY, week_id TEXT NOT NULL, worked TEXT NOT NULL, did_not_work TEXT NOT NULL, improve TEXT NOT NULL, keep TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS goals (id TEXT PRIMARY KEY, week_id TEXT, title TEXT NOT NULL, description TEXT NOT NULL, category TEXT NOT NULL, horizon TEXT NOT NULL, progress INTEGER NOT NULL, due_date TEXT, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE SET NULL)",
        "CREATE TABLE IF NOT EXISTS time_blocks (id TEXT PRIMARY KEY, week_id TEXT NOT NULL, title TEXT NOT NULL, description TEXT NOT NULL, date TEXT NOT NULL, start_time TEXT NOT NULL, end_time TEXT NOT NULL, category TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS tasks (id TEXT PRIMARY KEY, week_id TEXT NOT NULL, title TEXT NOT NULL, description TEXT NOT NULL, priority TEXT NOT NULL, status TEXT NOT NULL, due_date TEXT, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS study_areas (id TEXT PRIMARY KEY, name TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS courses (id TEXT PRIMARY KEY, area_id TEXT NOT NULL, title TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(area_id) REFERENCES study_areas(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS study_modules (id TEXT PRIMARY KEY, course_id TEXT NOT NULL, title TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(course_id) REFERENCES courses(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS lessons (id TEXT PRIMARY KEY, module_id TEXT NOT NULL, title TEXT NOT NULL, completed INTEGER NOT NULL DEFAULT 0, notes TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(module_id) REFERENCES study_modules(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS study_sessions (id TEXT PRIMARY KEY, week_id TEXT NOT NULL, lesson_id TEXT, date TEXT NOT NULL, hours REAL NOT NULL, completed INTEGER NOT NULL DEFAULT 0, notes TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE CASCADE, FOREIGN KEY(lesson_id) REFERENCES lessons(id) ON DELETE SET NULL)",
        "CREATE TABLE IF NOT EXISTS notes (id TEXT PRIMARY KEY, title TEXT NOT NULL, content TEXT NOT NULL, tags TEXT NOT NULL, category TEXT NOT NULL, created_at TEXT NOT NULL, updated_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS habits (id TEXT PRIMARY KEY, title TEXT NOT NULL, description TEXT NOT NULL, active INTEGER NOT NULL DEFAULT 1, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS habit_logs (id TEXT PRIMARY KEY, week_id TEXT NOT NULL, habit_id TEXT NOT NULL, date TEXT NOT NULL, completed INTEGER NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE CASCADE, FOREIGN KEY(habit_id) REFERENCES habits(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS workouts (id TEXT PRIMARY KEY, title TEXT NOT NULL, description TEXT NOT NULL, created_at TEXT NOT NULL)",
        "CREATE TABLE IF NOT EXISTS exercises (id TEXT PRIMARY KEY, workout_id TEXT NOT NULL, title TEXT NOT NULL, sets INTEGER NOT NULL, reps INTEGER NOT NULL, load REAL NOT NULL, observation TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(workout_id) REFERENCES workouts(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS workout_sessions (id TEXT PRIMARY KEY, week_id TEXT NOT NULL, workout_id TEXT NOT NULL, date TEXT NOT NULL, notes TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(week_id) REFERENCES weeks(id) ON DELETE CASCADE, FOREIGN KEY(workout_id) REFERENCES workouts(id) ON DELETE CASCADE)",
        "CREATE TABLE IF NOT EXISTS exercise_logs (id TEXT PRIMARY KEY, session_id TEXT NOT NULL, exercise_id TEXT NOT NULL, sets INTEGER NOT NULL, reps INTEGER NOT NULL, load REAL NOT NULL, notes TEXT NOT NULL, created_at TEXT NOT NULL, FOREIGN KEY(session_id) REFERENCES workout_sessions(id) ON DELETE CASCADE, FOREIGN KEY(exercise_id) REFERENCES exercises(id) ON DELETE CASCADE)"
    ];
    for statement in statements {
        sqlx::query(statement).execute(db).await.map_err(|err| err.to_string())?;
    }
    Ok(())
}

async fn seed(db: &SqlitePool) -> Result<(), String> {
    let week_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM weeks")
        .fetch_one(db)
        .await
        .map_err(|err| err.to_string())?;
    if week_count.0 == 0 {
        let today = Local::now().date_naive();
        let start = today - Duration::days(today.weekday().num_days_from_monday() as i64);
        let end = start + Duration::days(6);
        sqlx::query("INSERT INTO weeks (id, title, start_date, end_date, created_at) VALUES (?, ?, ?, ?, ?)")
            .bind(new_id())
            .bind("Semana atual")
            .bind(start.to_string())
            .bind(end.to_string())
            .bind(now())
            .execute(db)
            .await
            .map_err(|err| err.to_string())?;
    }
    let habit_count: (i64,) = sqlx::query_as("SELECT COUNT(*) FROM habits")
        .fetch_one(db)
        .await
        .map_err(|err| err.to_string())?;
    if habit_count.0 == 0 {
        for title in ["Ler", "Beber água", "Dormir 8h", "Alongamento"] {
            sqlx::query("INSERT INTO habits (id, title, description, active, created_at) VALUES (?, ?, ?, 1, ?)")
                .bind(new_id())
                .bind(title)
                .bind("")
                .bind(now())
                .execute(db)
                .await
                .map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

#[derive(Serialize, FromRow, Clone)]
struct Week {
    id: String,
    title: String,
    start_date: String,
    end_date: String,
    created_at: String,
}

#[derive(Deserialize)]
struct CreateWeekInput {
    title: String,
    start_date: String,
    end_date: String,
}

#[derive(Serialize, FromRow)]
struct Goal {
    id: String,
    week_id: Option<String>,
    title: String,
    description: String,
    category: String,
    horizon: String,
    progress: i64,
    due_date: Option<String>,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveGoalInput {
    id: Option<String>,
    week_id: Option<String>,
    title: String,
    description: String,
    category: String,
    horizon: String,
    progress: i64,
    due_date: Option<String>,
}

#[derive(Serialize, FromRow)]
struct TimeBlock {
    id: String,
    week_id: String,
    title: String,
    description: String,
    date: String,
    start_time: String,
    end_time: String,
    category: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveTimeBlockInput {
    id: Option<String>,
    week_id: String,
    title: String,
    description: String,
    date: String,
    start_time: String,
    end_time: String,
    category: String,
}

#[derive(Serialize, FromRow)]
struct Task {
    id: String,
    week_id: String,
    title: String,
    description: String,
    priority: String,
    status: String,
    due_date: Option<String>,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveTaskInput {
    id: Option<String>,
    week_id: String,
    title: String,
    description: String,
    priority: String,
    status: String,
    due_date: Option<String>,
}

#[derive(Serialize, FromRow)]
struct Note {
    id: String,
    title: String,
    content: String,
    tags: String,
    category: String,
    created_at: String,
    updated_at: String,
}

#[derive(Deserialize)]
struct SaveNoteInput {
    id: Option<String>,
    title: String,
    content: String,
    tags: String,
    category: String,
}

#[derive(Serialize, FromRow)]
struct Habit {
    id: String,
    title: String,
    description: String,
    active: i64,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveHabitInput {
    id: Option<String>,
    title: String,
    description: String,
    active: i64,
}

#[derive(Serialize, FromRow)]
struct HabitLog {
    id: String,
    week_id: String,
    habit_id: String,
    date: String,
    completed: i64,
    created_at: String,
}

#[derive(Deserialize)]
struct LogHabitInput {
    week_id: String,
    habit_id: String,
    date: String,
    completed: i64,
}

#[derive(Serialize, FromRow)]
struct StudyArea {
    id: String,
    name: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveStudyAreaInput {
    id: Option<String>,
    name: String,
}

#[derive(Serialize, FromRow)]
struct Course {
    id: String,
    area_id: String,
    title: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveCourseInput {
    id: Option<String>,
    area_id: String,
    title: String,
}

#[derive(Serialize, FromRow)]
struct StudyModule {
    id: String,
    course_id: String,
    title: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveStudyModuleInput {
    id: Option<String>,
    course_id: String,
    title: String,
}

#[derive(Serialize, FromRow)]
struct Lesson {
    id: String,
    module_id: String,
    title: String,
    completed: i64,
    notes: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveLessonInput {
    id: Option<String>,
    module_id: String,
    title: String,
    completed: i64,
    notes: String,
}

#[derive(Serialize, FromRow)]
struct StudySession {
    id: String,
    week_id: String,
    lesson_id: Option<String>,
    date: String,
    hours: f64,
    completed: i64,
    notes: String,
    created_at: String,
}

#[derive(Deserialize)]
struct LogStudySessionInput {
    week_id: String,
    lesson_id: Option<String>,
    date: String,
    hours: f64,
    completed: i64,
    notes: String,
}

#[derive(Serialize, FromRow)]
struct Workout {
    id: String,
    title: String,
    description: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveWorkoutInput {
    id: Option<String>,
    title: String,
    description: String,
}

#[derive(Serialize, FromRow)]
struct Exercise {
    id: String,
    workout_id: String,
    title: String,
    sets: i64,
    reps: i64,
    load: f64,
    observation: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveExerciseInput {
    id: Option<String>,
    workout_id: String,
    title: String,
    sets: i64,
    reps: i64,
    load: f64,
    observation: String,
}

#[derive(Serialize, FromRow)]
struct WorkoutSession {
    id: String,
    week_id: String,
    workout_id: String,
    date: String,
    notes: String,
    created_at: String,
}

#[derive(Deserialize)]
struct LogWorkoutSessionInput {
    week_id: String,
    workout_id: String,
    date: String,
    notes: String,
}

#[derive(Serialize, FromRow)]
struct WeeklyReview {
    id: String,
    week_id: String,
    worked: String,
    did_not_work: String,
    improve: String,
    keep: String,
    created_at: String,
}

#[derive(Deserialize)]
struct SaveWeeklyReviewInput {
    id: Option<String>,
    week_id: String,
    worked: String,
    did_not_work: String,
    improve: String,
    keep: String,
}

#[derive(Deserialize)]
struct CloneWeekOptions {
    source_week_id: String,
    title: String,
    start_date: String,
    end_date: String,
    keep_schedule: bool,
    keep_habits: bool,
    keep_workouts: bool,
    keep_goals: bool,
    keep_completed_tasks: bool,
}

#[tauri::command]
async fn list_weeks(state: State<'_, AppState>) -> Result<Vec<Week>, String> {
    sqlx::query_as::<_, Week>("SELECT * FROM weeks ORDER BY start_date DESC")
        .fetch_all(&state.db)
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
async fn create_week(input: CreateWeekInput, state: State<'_, AppState>) -> Result<Week, String> {
    let id = new_id();
    sqlx::query("INSERT INTO weeks (id, title, start_date, end_date, created_at) VALUES (?, ?, ?, ?, ?)")
        .bind(&id)
        .bind(input.title)
        .bind(input.start_date)
        .bind(input.end_date)
        .bind(now())
        .execute(&state.db)
        .await
        .map_err(|err| err.to_string())?;
    get_week(id, state).await
}

#[tauri::command]
async fn get_week(id: String, state: State<'_, AppState>) -> Result<Week, String> {
    sqlx::query_as::<_, Week>("SELECT * FROM weeks WHERE id = ?")
        .bind(id)
        .fetch_one(&state.db)
        .await
        .map_err(|err| err.to_string())
}

#[tauri::command]
async fn create_next_week(input: CloneWeekOptions, state: State<'_, AppState>) -> Result<Week, String> {
    let week = create_week(
        CreateWeekInput {
            title: input.title,
            start_date: input.start_date,
            end_date: input.end_date,
        },
        state.clone(),
    )
    .await?;

    if input.keep_schedule {
        let blocks = sqlx::query_as::<_, TimeBlock>("SELECT * FROM time_blocks WHERE week_id = ?")
            .bind(&input.source_week_id)
            .fetch_all(&state.db)
            .await
            .map_err(|err| err.to_string())?;
        for block in blocks {
            sqlx::query("INSERT INTO time_blocks (id, week_id, title, description, date, start_time, end_time, category, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(new_id())
                .bind(&week.id)
                .bind(block.title)
                .bind(block.description)
                .bind(block.date)
                .bind(block.start_time)
                .bind(block.end_time)
                .bind(block.category)
                .bind(now())
                .execute(&state.db)
                .await
                .map_err(|err| err.to_string())?;
        }
    }
    if input.keep_goals {
        let goals = sqlx::query_as::<_, Goal>("SELECT * FROM goals WHERE week_id = ?")
            .bind(&input.source_week_id)
            .fetch_all(&state.db)
            .await
            .map_err(|err| err.to_string())?;
        for goal in goals {
            sqlx::query("INSERT INTO goals (id, week_id, title, description, category, horizon, progress, due_date, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)")
                .bind(new_id())
                .bind(&week.id)
                .bind(goal.title)
                .bind(goal.description)
                .bind(goal.category)
                .bind(goal.horizon)
                .bind(goal.progress)
                .bind(goal.due_date)
                .bind(now())
                .execute(&state.db)
                .await
                .map_err(|err| err.to_string())?;
        }
    }
    if input.keep_completed_tasks {
        sqlx::query("INSERT INTO tasks (id, week_id, title, description, priority, status, due_date, created_at) SELECT lower(hex(randomblob(4))) || '-' || lower(hex(randomblob(2))) || '-4' || substr(lower(hex(randomblob(2))),2) || '-' || substr('89ab',abs(random()) % 4 + 1, 1) || substr(lower(hex(randomblob(2))),2) || '-' || lower(hex(randomblob(6))), ?, title, description, priority, status, due_date, ? FROM tasks WHERE week_id = ?")
            .bind(&week.id)
            .bind(now())
            .bind(&input.source_week_id)
            .execute(&state.db)
            .await
            .map_err(|err| err.to_string())?;
    } else {
        sqlx::query("INSERT INTO tasks (id, week_id, title, description, priority, status, due_date, created_at) SELECT lower(hex(randomblob(4))) || '-' || lower(hex(randomblob(2))) || '-4' || substr(lower(hex(randomblob(2))),2) || '-' || substr('89ab',abs(random()) % 4 + 1, 1) || substr(lower(hex(randomblob(2))),2) || '-' || lower(hex(randomblob(6))), ?, title, description, priority, 'pendente', due_date, ? FROM tasks WHERE week_id = ? AND status != 'concluida'")
            .bind(&week.id)
            .bind(now())
            .bind(&input.source_week_id)
            .execute(&state.db)
            .await
            .map_err(|err| err.to_string())?;
    }
    let _ = input.keep_habits;
    let _ = input.keep_workouts;
    Ok(week)
}

macro_rules! list_cmd {
    ($fn_name:ident, $ty:ty, $sql:expr) => {
        #[tauri::command]
        async fn $fn_name(state: State<'_, AppState>) -> Result<Vec<$ty>, String> {
            sqlx::query_as::<_, $ty>($sql)
                .fetch_all(&state.db)
                .await
                .map_err(|err| err.to_string())
        }
    };
}

list_cmd!(list_goals, Goal, "SELECT * FROM goals ORDER BY created_at DESC");
list_cmd!(list_time_blocks, TimeBlock, "SELECT * FROM time_blocks ORDER BY date, start_time");
list_cmd!(list_tasks, Task, "SELECT * FROM tasks ORDER BY status, due_date");
list_cmd!(list_notes, Note, "SELECT * FROM notes ORDER BY updated_at DESC");
list_cmd!(list_habits, Habit, "SELECT * FROM habits ORDER BY title");
list_cmd!(list_habit_logs, HabitLog, "SELECT * FROM habit_logs ORDER BY date DESC");
list_cmd!(list_study_areas, StudyArea, "SELECT * FROM study_areas ORDER BY name");
list_cmd!(list_courses, Course, "SELECT * FROM courses ORDER BY title");
list_cmd!(list_study_modules, StudyModule, "SELECT * FROM study_modules ORDER BY title");
list_cmd!(list_lessons, Lesson, "SELECT * FROM lessons ORDER BY created_at DESC");
list_cmd!(list_study_sessions, StudySession, "SELECT * FROM study_sessions ORDER BY date DESC");
list_cmd!(list_workouts, Workout, "SELECT * FROM workouts ORDER BY title");
list_cmd!(list_exercises, Exercise, "SELECT * FROM exercises ORDER BY title");
list_cmd!(list_workout_sessions, WorkoutSession, "SELECT * FROM workout_sessions ORDER BY date DESC");
list_cmd!(list_weekly_reviews, WeeklyReview, "SELECT * FROM weekly_reviews ORDER BY created_at DESC");

#[tauri::command]
async fn save_goal(input: SaveGoalInput, state: State<'_, AppState>) -> Result<Goal, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO goals (id, week_id, title, description, category, horizon, progress, due_date, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET week_id = excluded.week_id, title = excluded.title, description = excluded.description, category = excluded.category, horizon = excluded.horizon, progress = excluded.progress, due_date = excluded.due_date")
        .bind(&id).bind(input.week_id).bind(input.title).bind(input.description).bind(input.category).bind(input.horizon).bind(input.progress).bind(input.due_date).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Goal>("SELECT * FROM goals WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_time_block(input: SaveTimeBlockInput, state: State<'_, AppState>) -> Result<TimeBlock, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO time_blocks (id, week_id, title, description, date, start_time, end_time, category, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET week_id = excluded.week_id, title = excluded.title, description = excluded.description, date = excluded.date, start_time = excluded.start_time, end_time = excluded.end_time, category = excluded.category")
        .bind(&id).bind(input.week_id).bind(input.title).bind(input.description).bind(input.date).bind(input.start_time).bind(input.end_time).bind(input.category).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, TimeBlock>("SELECT * FROM time_blocks WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_task(input: SaveTaskInput, state: State<'_, AppState>) -> Result<Task, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO tasks (id, week_id, title, description, priority, status, due_date, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET week_id = excluded.week_id, title = excluded.title, description = excluded.description, priority = excluded.priority, status = excluded.status, due_date = excluded.due_date")
        .bind(&id).bind(input.week_id).bind(input.title).bind(input.description).bind(input.priority).bind(input.status).bind(input.due_date).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Task>("SELECT * FROM tasks WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn complete_task(id: String, state: State<'_, AppState>) -> Result<(), String> {
    sqlx::query("UPDATE tasks SET status = 'concluida' WHERE id = ?")
        .bind(id)
        .execute(&state.db)
        .await
        .map(|_| ())
        .map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_note(input: SaveNoteInput, state: State<'_, AppState>) -> Result<Note, String> {
    let id = input.id.unwrap_or_else(new_id);
    let timestamp = now();
    sqlx::query("INSERT INTO notes (id, title, content, tags, category, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET title = excluded.title, content = excluded.content, tags = excluded.tags, category = excluded.category, updated_at = excluded.updated_at")
        .bind(&id).bind(input.title).bind(input.content).bind(input.tags).bind(input.category).bind(&timestamp).bind(&timestamp)
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Note>("SELECT * FROM notes WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_habit(input: SaveHabitInput, state: State<'_, AppState>) -> Result<Habit, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO habits (id, title, description, active, created_at) VALUES (?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET title = excluded.title, description = excluded.description, active = excluded.active")
        .bind(&id).bind(input.title).bind(input.description).bind(input.active).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Habit>("SELECT * FROM habits WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn log_habit(input: LogHabitInput, state: State<'_, AppState>) -> Result<HabitLog, String> {
    let id = new_id();
    sqlx::query("INSERT INTO habit_logs (id, week_id, habit_id, date, completed, created_at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&id).bind(input.week_id).bind(input.habit_id).bind(input.date).bind(input.completed).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, HabitLog>("SELECT * FROM habit_logs WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_study_area(input: SaveStudyAreaInput, state: State<'_, AppState>) -> Result<StudyArea, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO study_areas (id, name, created_at) VALUES (?, ?, ?) ON CONFLICT(id) DO UPDATE SET name = excluded.name")
        .bind(&id).bind(input.name).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, StudyArea>("SELECT * FROM study_areas WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_course(input: SaveCourseInput, state: State<'_, AppState>) -> Result<Course, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO courses (id, area_id, title, created_at) VALUES (?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET area_id = excluded.area_id, title = excluded.title")
        .bind(&id).bind(input.area_id).bind(input.title).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Course>("SELECT * FROM courses WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_study_module(input: SaveStudyModuleInput, state: State<'_, AppState>) -> Result<StudyModule, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO study_modules (id, course_id, title, created_at) VALUES (?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET course_id = excluded.course_id, title = excluded.title")
        .bind(&id).bind(input.course_id).bind(input.title).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, StudyModule>("SELECT * FROM study_modules WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_lesson(input: SaveLessonInput, state: State<'_, AppState>) -> Result<Lesson, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO lessons (id, module_id, title, completed, notes, created_at) VALUES (?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET module_id = excluded.module_id, title = excluded.title, completed = excluded.completed, notes = excluded.notes")
        .bind(&id).bind(input.module_id).bind(input.title).bind(input.completed).bind(input.notes).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Lesson>("SELECT * FROM lessons WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn log_study_session(input: LogStudySessionInput, state: State<'_, AppState>) -> Result<StudySession, String> {
    let id = new_id();
    sqlx::query("INSERT INTO study_sessions (id, week_id, lesson_id, date, hours, completed, notes, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)")
        .bind(&id).bind(input.week_id).bind(input.lesson_id).bind(input.date).bind(input.hours).bind(input.completed).bind(input.notes).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, StudySession>("SELECT * FROM study_sessions WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_workout(input: SaveWorkoutInput, state: State<'_, AppState>) -> Result<Workout, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO workouts (id, title, description, created_at) VALUES (?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET title = excluded.title, description = excluded.description")
        .bind(&id).bind(input.title).bind(input.description).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Workout>("SELECT * FROM workouts WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_exercise(input: SaveExerciseInput, state: State<'_, AppState>) -> Result<Exercise, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO exercises (id, workout_id, title, sets, reps, load, observation, created_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET workout_id = excluded.workout_id, title = excluded.title, sets = excluded.sets, reps = excluded.reps, load = excluded.load, observation = excluded.observation")
        .bind(&id).bind(input.workout_id).bind(input.title).bind(input.sets).bind(input.reps).bind(input.load).bind(input.observation).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, Exercise>("SELECT * FROM exercises WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn log_workout_session(input: LogWorkoutSessionInput, state: State<'_, AppState>) -> Result<WorkoutSession, String> {
    let id = new_id();
    sqlx::query("INSERT INTO workout_sessions (id, week_id, workout_id, date, notes, created_at) VALUES (?, ?, ?, ?, ?, ?)")
        .bind(&id).bind(input.week_id).bind(input.workout_id).bind(input.date).bind(input.notes).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, WorkoutSession>("SELECT * FROM workout_sessions WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn save_weekly_review(input: SaveWeeklyReviewInput, state: State<'_, AppState>) -> Result<WeeklyReview, String> {
    let id = input.id.unwrap_or_else(new_id);
    sqlx::query("INSERT INTO weekly_reviews (id, week_id, worked, did_not_work, improve, keep, created_at) VALUES (?, ?, ?, ?, ?, ?, ?) ON CONFLICT(id) DO UPDATE SET week_id = excluded.week_id, worked = excluded.worked, did_not_work = excluded.did_not_work, improve = excluded.improve, keep = excluded.keep")
        .bind(&id).bind(input.week_id).bind(input.worked).bind(input.did_not_work).bind(input.improve).bind(input.keep).bind(now())
        .execute(&state.db).await.map_err(|err| err.to_string())?;
    sqlx::query_as::<_, WeeklyReview>("SELECT * FROM weekly_reviews WHERE id = ?").bind(id).fetch_one(&state.db).await.map_err(|err| err.to_string())
}

#[tauri::command]
async fn delete_record(table: String, id: String, state: State<'_, AppState>) -> Result<(), String> {
    let allowed = [
        "goals", "time_blocks", "tasks", "notes", "habits", "study_areas", "lessons",
        "courses", "study_modules", "study_sessions", "workouts", "exercises",
        "workout_sessions", "weekly_reviews",
    ];
    if !allowed.contains(&table.as_str()) {
        return Err("Tabela não permitida".into());
    }
    let sql = format!("DELETE FROM {table} WHERE id = ?");
    sqlx::query(&sql)
        .bind(id)
        .execute(&state.db)
        .await
        .map(|_| ())
        .map_err(|err| err.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let db = tauri::async_runtime::block_on(init_db(app))?;
            app.manage(AppState { db });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            list_weeks,
            get_week,
            create_week,
            create_next_week,
            list_goals,
            list_time_blocks,
            list_tasks,
            list_notes,
            list_habits,
            list_habit_logs,
            list_study_areas,
            list_courses,
            list_study_modules,
            list_lessons,
            list_study_sessions,
            list_workouts,
            list_exercises,
            list_workout_sessions,
            list_weekly_reviews,
            save_goal,
            save_time_block,
            save_task,
            complete_task,
            save_note,
            save_habit,
            log_habit,
            save_study_area,
            save_course,
            save_study_module,
            save_lesson,
            log_study_session,
            save_workout,
            save_exercise,
            log_workout_session,
            save_weekly_review,
            delete_record
        ])
        .run(tauri::generate_context!())
        .expect("erro ao executar LifeOS");
}
