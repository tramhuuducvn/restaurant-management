export type Status = 'todo' | 'in_progress' | 'done'
export type Priority = 'low' | 'medium' | 'high'

export const STATUSES: readonly Status[] = ['todo', 'in_progress', 'done'] as const
export const PRIORITIES: readonly Priority[] = ['low', 'medium', 'high'] as const

export const STATUS_LABELS: Record<Status, string> = {
  todo: 'To do',
  in_progress: 'In progress',
  done: 'Done',
}

export const PRIORITY_LABELS: Record<Priority, string> = {
  low: 'Low',
  medium: 'Medium',
  high: 'High',
}

export interface User {
  id: string
  email: string
  display_name: string
  created_at: string
}

export interface AuthResponse {
  token: string
  user: User
}

export interface Project {
  id: string
  key: string
  name: string
  created_at: string
}

export interface Issue {
  id: string
  project_id: string
  key: string
  number: number
  title: string
  description: string
  status: Status
  priority: Priority
  reporter_id: string
  created_at: string
  updated_at: string
}

export interface CreateIssueInput {
  title: string
  description?: string
  status?: Status
  priority?: Priority
}

export interface UpdateIssueInput {
  title?: string
  description?: string
  status?: Status
  priority?: Priority
}
