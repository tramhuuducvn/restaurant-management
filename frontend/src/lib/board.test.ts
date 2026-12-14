import { describe, expect, it } from 'vitest'
import { groupByStatus, isStatus, withStatus } from './board'
import type { Issue } from './types'

const base: Omit<Issue, 'id' | 'status' | 'number' | 'key'> = {
  project_id: 'p',
  title: 't',
  description: '',
  priority: 'medium',
  reporter_id: 'u',
  created_at: '2026-01-01T00:00:00Z',
  updated_at: '2026-01-01T00:00:00Z',
}

const make = (id: string, status: Issue['status'], number: number): Issue => ({
  ...base,
  id,
  status,
  number,
  key: `DEMO-${number}`,
})

describe('groupByStatus', () => {
  it('places each issue in its column, preserving order', () => {
    const board = groupByStatus([
      make('a', 'todo', 1),
      make('b', 'done', 2),
      make('c', 'todo', 3),
    ])
    expect(board.todo.map((i) => i.id)).toEqual(['a', 'c'])
    expect(board.in_progress).toEqual([])
    expect(board.done.map((i) => i.id)).toEqual(['b'])
  })
})

describe('withStatus', () => {
  it('returns a new list with only the target issue changed', () => {
    const original = [make('a', 'todo', 1), make('b', 'todo', 2)]
    const updated = withStatus(original, 'b', 'done')
    expect(updated[1].status).toBe('done')
    expect(updated[0]).toBe(original[0])
    expect(original[1].status).toBe('todo')
  })
})

describe('isStatus', () => {
  it('accepts only known statuses', () => {
    expect(isStatus('in_progress')).toBe(true)
    expect(isStatus('archived')).toBe(false)
  })
})
