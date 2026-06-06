export type Week = {
  id: string;
  title: string;
  start_date: string;
  end_date: string;
  created_at: string;
};

export type Goal = {
  id: string;
  week_id?: string | null;
  title: string;
  description: string;
  category: string;
  horizon: string;
  progress: number;
  due_date?: string | null;
  created_at: string;
};

export type TimeBlock = {
  id: string;
  week_id: string;
  title: string;
  description: string;
  date: string;
  start_time: string;
  end_time: string;
  category: string;
  created_at: string;
};

export type Task = {
  id: string;
  week_id: string;
  title: string;
  description: string;
  priority: string;
  status: string;
  due_date?: string | null;
  created_at: string;
};

export type Note = {
  id: string;
  title: string;
  content: string;
  tags: string;
  category: string;
  created_at: string;
  updated_at: string;
};

export type Habit = {
  id: string;
  title: string;
  description: string;
  active: number;
  created_at: string;
};

export type HabitLog = {
  id: string;
  week_id: string;
  habit_id: string;
  date: string;
  completed: number;
  created_at: string;
};

export type StudyArea = {
  id: string;
  name: string;
  created_at: string;
};

export type Course = {
  id: string;
  area_id: string;
  title: string;
  created_at: string;
};

export type StudyModule = {
  id: string;
  course_id: string;
  title: string;
  created_at: string;
};

export type Lesson = {
  id: string;
  module_id: string;
  title: string;
  completed: number;
  notes: string;
  created_at: string;
};

export type StudySession = {
  id: string;
  week_id: string;
  lesson_id?: string | null;
  date: string;
  hours: number;
  completed: number;
  notes: string;
  created_at: string;
};

export type Workout = {
  id: string;
  title: string;
  description: string;
  created_at: string;
};

export type Exercise = {
  id: string;
  workout_id: string;
  title: string;
  sets: number;
  reps: number;
  load: number;
  observation: string;
  created_at: string;
};

export type WorkoutSession = {
  id: string;
  week_id: string;
  workout_id: string;
  date: string;
  notes: string;
  created_at: string;
};

export type WeeklyReview = {
  id: string;
  week_id: string;
  worked: string;
  did_not_work: string;
  improve: string;
  keep: string;
  created_at: string;
};

export type LifeOSData = {
  weeks: Week[];
  goals: Goal[];
  timeBlocks: TimeBlock[];
  tasks: Task[];
  notes: Note[];
  habits: Habit[];
  habitLogs: HabitLog[];
  studyAreas: StudyArea[];
  courses: Course[];
  studyModules: StudyModule[];
  lessons: Lesson[];
  studySessions: StudySession[];
  workouts: Workout[];
  exercises: Exercise[];
  workoutSessions: WorkoutSession[];
  weeklyReviews: WeeklyReview[];
};

export type ResourceKey = keyof Omit<LifeOSData, "weeks" | "habitLogs">;
