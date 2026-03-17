export interface Message {
  id: string
  session_id: string
  role: string
  content: string
  reasoning_content?: string
  created_at: string
}

export interface Session {
  id: string
  title: string
  created_at: string
  updated_at: string
}

export interface TodoItem {
  id: string
  title: string
  description: string | null
  status: string
  priority: string
  scope: string
  due_date: string | null
  parent_id: string | null
  weight: number
  tags: string[] | null
  progress?: number
  created_at: string
  updated_at: string
}

export interface Config {
  id: number
  base_url: string
  model: string
  api_key: string
  assistant_shortcut?: string | null
  wakapi_url?: string | null
  wakapi_api_key?: string | null
  gitea_url?: string | null
  gitea_token?: string | null
  github_token?: string | null
  gitlab_url?: string | null
  gitlab_token?: string | null
  code_host_provider?: string | null
  bocha_api_key?: string | null
  active_model_config_id?: number | null
  created_at: string
  updated_at: string
}

export interface ModelConfig {
  id: number
  name: string
  api_type: string // "openai", "anthropic", "google"
  base_url: string
  model: string
  api_key: string
  created_at: string
  updated_at: string
}

export interface AssistantSettings {
  shortcut: string
}

export interface WorkspaceConfig {
  workspace_dir: string
  default_workspace_dir: string
  data_dir: string
  skills_dir: string
}

export interface SkillItem {
  name: string
  description: string
  file_path: string
  disable_model_invocation: boolean
  tools?: string[]
}

export interface WakapiItem {
  name: string
  total_seconds: number
  percent: number
  text: string
}

export interface WakapiStatsData {
  username: string
  total_seconds: number
  daily_average: number
  human_readable_total: string
  human_readable_daily_average: string
  range: string
  languages: WakapiItem[]
  editors: WakapiItem[]
  projects: WakapiItem[]
  operating_systems: WakapiItem[]
  categories: WakapiItem[]
}

export interface WakapiStats {
  data: WakapiStatsData
}

export interface WakapiAllTimeData {
  total_seconds: number
  text: string
}

export interface WakapiAllTime {
  data: WakapiAllTimeData
}

export interface ScheduledTask {
  id: string
  name: string
  description: string | null
  task_type: string
  cron_expression: string
  enabled: boolean
  config: string | null
  last_run: string | null
  next_run: string | null
  created_at: string
  updated_at: string
}

export interface TaskExecutionLog {
  id: number
  task_id: string
  status: string
  output: string | null
  error: string | null
  duration_ms: number | null
  executed_at: string
}

export interface FocusSession {
  id: string
  planned_minutes: number
  duration_seconds: number
  started_at: string
  completed_at: string
  created_at: string
}

export interface FocusStats {
  total_sessions: number
  total_focus_seconds: number
  today_sessions: number
  today_focus_seconds: number
  week_sessions: number
  week_focus_seconds: number
  average_focus_seconds: number
  longest_focus_seconds: number
}

export interface AlarmItem {
  id: string
  title: string
  trigger_at: string
  note: string | null
  status: string
  created_at: string
  triggered_at: string | null
}

export interface GiteaUser {
  id: number
  login: string
  full_name: string
  email: string
  avatar_url: string
}

export interface GiteaRepository {
  id: number
  name: string
  full_name: string
  description: string | null
  private: boolean
  html_url: string
  language: string | null
  stars_count: number
  forks_count: number
  open_issues_count: number
  updated_at: string
}

export interface GiteaHeatmapPoint {
  timestamp: number
  contributions: number
}

export interface GiteaActivityRepo {
  id: number
  name: string
  full_name: string
}

export interface GiteaActivity {
  id: number
  op_type: string
  act_user: GiteaUser
  repo: GiteaActivityRepo | null
  ref_name: string | null
  created: string
}

export interface GiteaStats {
  total_repos: number
  total_commits_week: number
  total_additions_week: number
  total_deletions_week: number
  commits_per_day: number
  lines_per_commit: number
  active_days_week: number
  top_repos: GiteaRepository[]
  repo_stats: RepoStats[]
  recent_activities: GiteaActivity[]
  heatmap: GiteaHeatmapPoint[]
}

export interface RepoStats {
  repo_name: string
  repo_full_name: string
  commits_week: number
  additions_week: number
  deletions_week: number
  total_changes_week: number
  last_commit_date: string | null
}

export interface Note {
  id: string
  title: string
  file_path: string
  folder_id: string | null
  tags: string[] | null
  created_at: string
  updated_at: string
  last_accessed_at: string | null
  last_retrieved_at: string | null
  access_count: number
  retrieval_count: number
}

export interface Folder {
  id: string
  name: string
  parent_id: string | null
  created_at: string
}

export interface NoteSearchResult {
  note: Note
  snippet: string
  rank: number
  weight: number
}

export type AppView = 'home' | 'skills' | 'todos' | 'sessions' | 'settings' | 'profile' | 'cron' | 'gitea' | 'notes' | 'pomodoro'
