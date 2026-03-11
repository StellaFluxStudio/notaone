'use client'

import { useState, useEffect } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { useRouter } from 'next/navigation'

interface TodoItem {
  id: string
  title: string
  description: string | null
  status: string
  priority: string
  due_date: string | null
  created_at: string
  updated_at: string
}

export default function TodosPage() {
  const router = useRouter()
  const [todos, setTodos] = useState<TodoItem[]>([])
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [priority, setPriority] = useState('medium')
  const [statusFilter, setStatusFilter] = useState<string>('all')

  useEffect(() => {
    loadTodos()
  }, [statusFilter])

  const loadTodos = async () => {
    try {
      const filter = statusFilter === 'all' ? null : statusFilter
      const items = await invoke<TodoItem[]>('list_todos', { status: filter })
      setTodos(items)
    } catch (error) {
      console.error('加载 TODO 失败:', error)
    }
  }

  const handleCreate = async () => {
    if (!title.trim()) return

    try {
      await invoke('create_todo', {
        title,
        description: description || null,
        priority,
        dueDate: null,
      })
      setTitle('')
      setDescription('')
      setPriority('medium')
      loadTodos()
    } catch (error) {
      console.error('创建 TODO 失败:', error)
    }
  }

  const handleStatusChange = async (id: string, newStatus: string) => {
    try {
      await invoke('update_todo_status', { id, status: newStatus })
      loadTodos()
    } catch (error) {
      console.error('更新状态失败:', error)
    }
  }

  const handleDelete = async (id: string) => {
    try {
      await invoke('delete_todo', { id })
      loadTodos()
    } catch (error) {
      console.error('删除 TODO 失败:', error)
    }
  }

  const getPriorityColor = (priority: string) => {
    switch (priority) {
      case 'high': return 'text-red-600 dark:text-red-400'
      case 'medium': return 'text-yellow-600 dark:text-yellow-400'
      case 'low': return 'text-green-600 dark:text-green-400'
      default: return 'text-gray-600 dark:text-gray-400'
    }
  }

  const getStatusBadge = (status: string) => {
    const colors = {
      pending: 'bg-gray-200 text-gray-800 dark:bg-gray-700 dark:text-gray-300',
      in_progress: 'bg-blue-200 text-blue-800 dark:bg-blue-900 dark:text-blue-300',
      completed: 'bg-green-200 text-green-800 dark:bg-green-900 dark:text-green-300',
      cancelled: 'bg-red-200 text-red-800 dark:bg-red-900 dark:text-red-300',
    }
    return colors[status as keyof typeof colors] || colors.pending
  }

  return (
    <div className="min-h-screen bg-gray-50 dark:bg-gray-900">
      <div className="max-w-6xl mx-auto p-6">
        <div className="flex justify-between items-center mb-6">
          <h1 className="text-3xl font-bold text-gray-900 dark:text-white">TODO 列表</h1>
          <button
            onClick={() => router.push('/chat')}
            className="px-4 py-2 bg-gray-600 hover:bg-gray-700 text-white rounded-lg transition-colors"
          >
            返回聊天
          </button>
        </div>

        {/* 创建 TODO */}
        <div className="bg-white dark:bg-gray-800 rounded-lg p-6 mb-6 shadow">
          <h2 className="text-xl font-semibold mb-4 text-gray-900 dark:text-white">新建 TODO</h2>
          <div className="space-y-4">
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              placeholder="标题"
              className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-lg dark:bg-gray-700 dark:text-white"
            />
            <textarea
              value={description}
              onChange={(e) => setDescription(e.target.value)}
              placeholder="描述（可选）"
              className="w-full px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-lg dark:bg-gray-700 dark:text-white"
              rows={3}
            />
            <div className="flex gap-4">
              <select
                value={priority}
                onChange={(e) => setPriority(e.target.value)}
                className="px-4 py-2 border border-gray-300 dark:border-gray-600 rounded-lg dark:bg-gray-700 dark:text-white"
              >
                <option value="low">低优先级</option>
                <option value="medium">中优先级</option>
                <option value="high">高优先级</option>
              </select>
              <button
                onClick={handleCreate}
                className="px-6 py-2 bg-blue-600 hover:bg-blue-700 text-white rounded-lg transition-colors"
              >
                创建
              </button>
            </div>
          </div>
        </div>

        {/* 筛选 */}
        <div className="mb-4 flex gap-2">
          {['all', 'pending', 'in_progress', 'completed', 'cancelled'].map((status) => (
            <button
              key={status}
              onClick={() => setStatusFilter(status)}
              className={`px-4 py-2 rounded-lg transition-colors ${
                statusFilter === status
                  ? 'bg-blue-600 text-white'
                  : 'bg-white dark:bg-gray-800 text-gray-700 dark:text-gray-300 hover:bg-gray-100 dark:hover:bg-gray-700'
              }`}
            >
              {status === 'all' ? '全部' : status === 'pending' ? '待办' : status === 'in_progress' ? '进行中' : status === 'completed' ? '已完成' : '已取消'}
            </button>
          ))}
        </div>

        {/* TODO 列表 */}
        <div className="space-y-4">
          {todos.map((todo) => (
            <div key={todo.id} className="bg-white dark:bg-gray-800 rounded-lg p-4 shadow">
              <div className="flex justify-between items-start">
                <div className="flex-1">
                  <div className="flex items-center gap-2 mb-2">
                    <h3 className="text-lg font-semibold text-gray-900 dark:text-white">{todo.title}</h3>
                    <span className={`text-sm font-medium ${getPriorityColor(todo.priority)}`}>
                      {todo.priority === 'high' ? '高' : todo.priority === 'medium' ? '中' : '低'}
                    </span>
                    <span className={`text-xs px-2 py-1 rounded ${getStatusBadge(todo.status)}`}>
                      {todo.status === 'pending' ? '待办' : todo.status === 'in_progress' ? '进行中' : todo.status === 'completed' ? '已完成' : '已取消'}
                    </span>
                  </div>
                  {todo.description && (
                    <p className="text-gray-600 dark:text-gray-400 mb-2">{todo.description}</p>
                  )}
                  <p className="text-xs text-gray-500 dark:text-gray-500">
                    创建于 {new Date(todo.created_at).toLocaleString('zh-CN')}
                  </p>
                </div>
                <div className="flex gap-2">
                  <select
                    value={todo.status}
                    onChange={(e) => handleStatusChange(todo.id, e.target.value)}
                    className="px-2 py-1 text-sm border border-gray-300 dark:border-gray-600 rounded dark:bg-gray-700 dark:text-white"
                  >
                    <option value="pending">待办</option>
                    <option value="in_progress">进行中</option>
                    <option value="completed">已完成</option>
                    <option value="cancelled">已取消</option>
                  </select>
                  <button
                    onClick={() => handleDelete(todo.id)}
                    className="px-3 py-1 text-sm bg-red-600 hover:bg-red-700 text-white rounded transition-colors"
                  >
                    删除
                  </button>
                </div>
              </div>
            </div>
          ))}
          {todos.length === 0 && (
            <div className="text-center text-gray-500 dark:text-gray-400 py-12">
              暂无 TODO
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
