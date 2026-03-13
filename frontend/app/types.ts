export interface Message {
  id: string
  session_id: string
  role: string
  content: string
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
  created_at: string
  updated_at: string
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

export type AppView = 'home' | 'skills' | 'todos' | 'sessions' | 'settings' | 'profile'
