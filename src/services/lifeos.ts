import { invoke } from "@tauri-apps/api/core";
import type {
  Course,
  Exercise,
  Goal,
  Habit,
  HabitLog,
  Lesson,
  LifeOSData,
  Note,
  ResourceKey,
  StudyArea,
  StudyModule,
  StudySession,
  Task,
  TimeBlock,
  Week,
  WeeklyReview,
  Workout,
  WorkoutSession
} from "../types/lifeos";

declare global {
  interface Window {
    __TAURI_INTERNALS__?: unknown;
  }
}

const storageKey = "lifeos.local.v1";
const today = new Date().toISOString().slice(0, 10);

function id() {
  return crypto.randomUUID();
}

function now() {
  return new Date().toISOString();
}

function weekBounds() {
  const date = new Date();
  const day = (date.getDay() + 6) % 7;
  const start = new Date(date);
  start.setDate(date.getDate() - day);
  const end = new Date(start);
  end.setDate(start.getDate() + 6);
  return {
    start: start.toISOString().slice(0, 10),
    end: end.toISOString().slice(0, 10)
  };
}

function createSeed(): LifeOSData {
  const bounds = weekBounds();
  const weekId = id();
  const areaId = id();
  const courseId = id();
  const moduleId = id();
  const workoutId = id();
  const exerciseId = id();
  const habits: Habit[] = ["Ler", "Beber água", "Dormir 8h", "Alongamento"].map((title) => ({
    id: id(),
    title,
    description: "",
    active: 1,
    created_at: now()
  }));

  return {
    weeks: [
      {
        id: weekId,
        title: "Semana atual",
        start_date: bounds.start,
        end_date: bounds.end,
        created_at: now()
      }
    ],
    goals: [
      {
        id: id(),
        week_id: weekId,
        title: "Organizar o LifeOS",
        description: "Definir rotina de uso e alimentar os módulos principais.",
        category: "Projetos",
        horizon: "curto",
        progress: 35,
        due_date: bounds.end,
        created_at: now()
      }
    ],
    timeBlocks: [
      {
        id: id(),
        week_id: weekId,
        title: "Bloco de estudos",
        description: "Foco profundo sem interrupções.",
        date: today,
        start_time: "09:00",
        end_time: "11:00",
        category: "Estudos",
        created_at: now()
      }
    ],
    tasks: [
      {
        id: id(),
        week_id: weekId,
        title: "Planejar a próxima semana",
        description: "Revisar prioridades e ajustar blocos.",
        priority: "alta",
        status: "pendente",
        due_date: bounds.end,
        created_at: now()
      }
    ],
    notes: [
      {
        id: id(),
        title: "Primeira nota",
        content: "<p>Use este espaço como Second Brain offline.</p>",
        tags: "lifeos,ideias",
        category: "Reflexões",
        created_at: now(),
        updated_at: now()
      }
    ],
    habits,
    habitLogs: [],
    studyAreas: [{ id: areaId, name: "Programação", created_at: now() }],
    courses: [{ id: courseId, area_id: areaId, title: "React + TypeScript", created_at: now() }],
    studyModules: [{ id: moduleId, course_id: courseId, title: "Fundamentos", created_at: now() }],
    lessons: [
      {
        id: id(),
        module_id: moduleId,
        title: "Componentes e estado",
        completed: 0,
        notes: "",
        created_at: now()
      }
    ],
    studySessions: [],
    workouts: [{ id: workoutId, title: "Treino A", description: "Peito, ombro e tríceps", created_at: now() }],
    exercises: [
      {
        id: exerciseId,
        workout_id: workoutId,
        title: "Supino reto",
        sets: 4,
        reps: 8,
        load: 40,
        observation: "",
        created_at: now()
      }
    ],
    workoutSessions: [],
    weeklyReviews: []
  };
}

function isTauri() {
  return Boolean(window.__TAURI_INTERNALS__);
}

function readLocal(): LifeOSData {
  const raw = localStorage.getItem(storageKey);
  if (!raw) {
    const seed = createSeed();
    localStorage.setItem(storageKey, JSON.stringify(seed));
    return seed;
  }
  return JSON.parse(raw) as LifeOSData;
}

function writeLocal(data: LifeOSData) {
  localStorage.setItem(storageKey, JSON.stringify(data));
}

function tableFor(key: ResourceKey) {
  return {
    goals: "goals",
    timeBlocks: "time_blocks",
    tasks: "tasks",
    notes: "notes",
    habits: "habits",
    studyAreas: "study_areas",
    courses: "courses",
    studyModules: "study_modules",
    lessons: "lessons",
    studySessions: "study_sessions",
    workouts: "workouts",
    exercises: "exercises",
    workoutSessions: "workout_sessions",
    weeklyReviews: "weekly_reviews"
  }[key];
}

function commandForList(key: ResourceKey | "weeks" | "habitLogs") {
  return {
    weeks: "list_weeks",
    goals: "list_goals",
    timeBlocks: "list_time_blocks",
    tasks: "list_tasks",
    notes: "list_notes",
    habits: "list_habits",
    habitLogs: "list_habit_logs",
    studyAreas: "list_study_areas",
    courses: "list_courses",
    studyModules: "list_study_modules",
    lessons: "list_lessons",
    studySessions: "list_study_sessions",
    workouts: "list_workouts",
    exercises: "list_exercises",
    workoutSessions: "list_workout_sessions",
    weeklyReviews: "list_weekly_reviews"
  }[key];
}

function commandForSave(key: ResourceKey) {
  return {
    goals: "save_goal",
    timeBlocks: "save_time_block",
    tasks: "save_task",
    notes: "save_note",
    habits: "save_habit",
    studyAreas: "save_study_area",
    courses: "save_course",
    studyModules: "save_study_module",
    lessons: "save_lesson",
    studySessions: "log_study_session",
    workouts: "save_workout",
    exercises: "save_exercise",
    workoutSessions: "log_workout_session",
    weeklyReviews: "save_weekly_review"
  }[key];
}

export const lifeosService = {
  async load(): Promise<LifeOSData> {
    if (!isTauri()) return readLocal();
    const [
      weeks,
      goals,
      timeBlocks,
      tasks,
      notes,
      habits,
      habitLogs,
      studyAreas,
      courses,
      studyModules,
      lessons,
      studySessions,
      workouts,
      exercises,
      workoutSessions,
      weeklyReviews
    ] = await Promise.all([
      invoke<Week[]>(commandForList("weeks")),
      invoke<Goal[]>(commandForList("goals")),
      invoke<TimeBlock[]>(commandForList("timeBlocks")),
      invoke<Task[]>(commandForList("tasks")),
      invoke<Note[]>(commandForList("notes")),
      invoke<Habit[]>(commandForList("habits")),
      invoke<HabitLog[]>(commandForList("habitLogs")),
      invoke<StudyArea[]>(commandForList("studyAreas")),
      invoke<Course[]>(commandForList("courses")),
      invoke<StudyModule[]>(commandForList("studyModules")),
      invoke<Lesson[]>(commandForList("lessons")),
      invoke<StudySession[]>(commandForList("studySessions")),
      invoke<Workout[]>(commandForList("workouts")),
      invoke<Exercise[]>(commandForList("exercises")),
      invoke<WorkoutSession[]>(commandForList("workoutSessions")),
      invoke<WeeklyReview[]>(commandForList("weeklyReviews"))
    ]);
    return {
      weeks,
      goals,
      timeBlocks,
      tasks,
      notes,
      habits,
      habitLogs,
      studyAreas,
      courses,
      studyModules,
      lessons,
      studySessions,
      workouts,
      exercises,
      workoutSessions,
      weeklyReviews
    };
  },

  async save<T extends { id?: string }>(key: ResourceKey, input: T): Promise<T & { id: string }> {
    if (isTauri()) {
      return invoke<T & { id: string }>(commandForSave(key), { input });
    }
    const data = readLocal();
    const rows = data[key] as Array<T & { id: string; created_at?: string; updated_at?: string }>;
    const record = {
      ...input,
      id: input.id || id(),
      created_at: "created_at" in input ? input.created_at : now(),
      updated_at: key === "notes" ? now() : (input as { updated_at?: string }).updated_at
    } as T & { id: string; created_at?: string; updated_at?: string };
    const existing = rows.findIndex((row) => row.id === record.id);
    if (existing >= 0) rows[existing] = record;
    else rows.unshift(record);
    writeLocal(data);
    return record;
  },

  async delete(key: ResourceKey, recordId: string): Promise<void> {
    if (isTauri()) {
      await invoke("delete_record", { table: tableFor(key), id: recordId });
      return;
    }
    const data = readLocal();
    data[key] = (data[key] as Array<{ id: string }>).filter((item) => item.id !== recordId) as never;
    writeLocal(data);
  },

  async completeTask(recordId: string): Promise<void> {
    if (isTauri()) {
      await invoke("complete_task", { id: recordId });
      return;
    }
    const data = readLocal();
    data.tasks = data.tasks.map((task) =>
      task.id === recordId ? { ...task, status: "concluida" } : task
    );
    writeLocal(data);
  },

  async logHabit(input: Omit<HabitLog, "id" | "created_at">): Promise<HabitLog> {
    if (isTauri()) return invoke<HabitLog>("log_habit", { input });
    return lifeosService.save("habitLogs" as ResourceKey, input) as Promise<HabitLog>;
  },

  async createNextWeek(input: {
    source_week_id: string;
    title: string;
    start_date: string;
    end_date: string;
    keep_schedule: boolean;
    keep_habits: boolean;
    keep_workouts: boolean;
    keep_goals: boolean;
    keep_completed_tasks: boolean;
  }): Promise<Week> {
    if (isTauri()) return invoke<Week>("create_next_week", { input });
    const data = readLocal();
    const next: Week = { id: id(), title: input.title, start_date: input.start_date, end_date: input.end_date, created_at: now() };
    data.weeks.unshift(next);
    if (input.keep_schedule) {
      data.timeBlocks.unshift(
        ...data.timeBlocks
          .filter((block) => block.week_id === input.source_week_id)
          .map((block) => ({ ...block, id: id(), week_id: next.id, created_at: now() }))
      );
    }
    data.tasks.unshift(
      ...data.tasks
        .filter((task) => task.week_id === input.source_week_id)
        .filter((task) => input.keep_completed_tasks || task.status !== "concluida")
        .map((task) => ({ ...task, id: id(), week_id: next.id, status: task.status === "concluida" ? "pendente" : task.status, created_at: now() }))
    );
    if (input.keep_goals) {
      data.goals.unshift(
        ...data.goals
          .filter((goal) => goal.week_id === input.source_week_id)
          .map((goal) => ({ ...goal, id: id(), week_id: next.id, created_at: now() }))
      );
    }
    writeLocal(data);
    return next;
  }
};
