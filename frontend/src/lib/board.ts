import { STATUSES, type Issue, type Status } from './types'

export type Board = Record<Status, Issue[]>

/** Groups issues into kanban columns, keeping the order they arrived in. */
export function groupByStatus(issues: readonly Issue[]): Board {
  const board: Board = { todo: [], in_progress: [], done: [] }
  for (const issue of issues) {
    board[issue.status].push(issue)
  }
  return board
}

/** Returns a new issue list with one issue's status replaced (optimistic update). */
export function withStatus(issues: readonly Issue[], id: string, status: Status): Issue[] {
  return issues.map((issue) => (issue.id === id ? { ...issue, status } : issue))
}

export function isStatus(value: string): value is Status {
  return (STATUSES as readonly string[]).includes(value)
}
