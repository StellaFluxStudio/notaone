import { useCallback, useEffect, useState } from 'react'
import { Trash2 } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { TodoItem } from '../types'

const STATUS_OPTIONS = [
  { key: 'all', label: '全部' },
  { key: 'pending', label: '待办' },
  { key: 'in_progress', label: '进行中' },
  { key: 'completed', label: '已完成' },
  { key: 'cancelled', label: '已取消' },
]

const SCOPE_OPTIONS = [
  { key: 'all', label: '全部周期' },
  { key: 'short_term', label: '短期' },
  { key: 'long_term', label: '长期' },
]

export function TodosPanel() {
  const [todos, setTodos] = useState<TodoItem[]>([])
  const [title, setTitle] = useState('')
  const [description, setDescription] = useState('')
  const [priority, setPriority] = useState('medium')
  const [scope, setScope] = useState('short_term')
  const [statusFilter, setStatusFilter] = useState<string>('all')
  const [scopeFilter, setScopeFilter] = useState<string>('all')

  const loadTodos = useCallback(async () => {
    try {
      const status = statusFilter === 'all' ? null : statusFilter
      const scopeParam = scopeFilter === 'all' ? null : scopeFilter
      const items = await invoke<TodoItem[]>('list_todos', { status, scope: scopeParam })
      setTodos(items)
    } catch (error) {
      console.error('加载 TODO 失败:', error)
    }
  }, [statusFilter, scopeFilter])

  useEffect(() => {
    loadTodos()
  }, [loadTodos])

  useEffect(() => {
    let mounted = true
    let unlisten: null | (() => void) = null

    listen('todo-changed', () => {
      if (mounted) loadTodos()
    }).then(fn => {
      unlisten = fn
    })

    return () => {
      mounted = false
      if (unlisten) unlisten()
    }
  }, [loadTodos])

  const handleCreate = async () => {
    if (!title.trim()) return
    try {
      await invoke('create_todo', {
        title,
        description: description || null,
        priority,
        scope,
        dueDate: null,
      })
      setTitle('')
      setDescription('')
      setPriority('medium')
      setScope('short_term')
      await loadTodos()
    } catch (error) {
      console.error('创建 TODO 失败:', error)
    }
  }

  const handleStatusChange = async (id: string, newStatus: string) => {
    try {
      await invoke('update_todo_status', { id, status: newStatus })
      await loadTodos()
    } catch (error) {
      console.error('更新状态失败:', error)
    }
  }

  const handleDelete = async (id: string) => {
    try {
      await invoke('delete_todo', { id })
      await loadTodos()
    } catch (error) {
      console.error('删除 TODO 失败:', error)
    }
  }

  return (
    <div className="max-w-5xl mx-auto">
      <h1 className="text-5xl font-serif font-medium mb-2 tracking-tight">任务列表</h1>
      <p className="text-[#86868B] mb-10 font-medium">管理你的待办事项，也可以直接让 Stella 帮你操作</p>

      <div className="apple-card p-8 mb-6 space-y-4">
        <h2 className="text-xl font-medium">新建任务</h2>
        <input
          type="text"
          value={title}
          onChange={e => setTitle(e.target.value)}
          onKeyDown={e => e.key === 'Enter' && handleCreate()}
          placeholder="任务标题"
          className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
        />
        <textarea
          value={description}
          onChange={e => setDescription(e.target.value)}
          placeholder="描述（可选）"
          rows={3}
          className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10 resize-none"
        />
        <div className="flex gap-3">
          <select
            value={priority}
            onChange={e => setPriority(e.target.value)}
            className="px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
          >
            <option value="low">低优先级</option>
            <option value="medium">中优先级</option>
            <option value="high">高优先级</option>
          </select>
          <select
            value={scope}
            onChange={e => setScope(e.target.value)}
            className="px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
          >
            <option value="short_term">短期</option>
            <option value="long_term">长期</option>
          </select>
          <button
            onClick={handleCreate}
            className="px-6 py-3 rounded-xl bg-black text-white hover:bg-[#1D1D1F] transition-colors"
          >
            创建
          </button>
        </div>
      </div>

      <div className="mb-3 flex gap-2 flex-wrap">
        {STATUS_OPTIONS.map(s => (
          <button
            key={s.key}
            onClick={() => setStatusFilter(s.key)}
            className={`px-4 py-2 rounded-xl text-sm transition-colors ${
              statusFilter === s.key
                ? 'bg-black text-white'
                : 'bg-white border border-[#E8E8ED] text-[#86868B] hover:text-black'
            }`}
          >
            {s.label}
          </button>
        ))}
      </div>

      <div className="mb-4 flex gap-2 flex-wrap">
        {SCOPE_OPTIONS.map(s => (
          <button
            key={s.key}
            onClick={() => setScopeFilter(s.key)}
            className={`px-4 py-2 rounded-xl text-sm transition-colors ${
              scopeFilter === s.key
                ? 'bg-black text-white'
                : 'bg-white border border-[#E8E8ED] text-[#86868B] hover:text-black'
            }`}
          >
            {s.label}
          </button>
        ))}
      </div>

      <div className="space-y-3">
        {todos.filter(t => !t.parent_id).map(todo => (
          <div key={todo.id}>
            <div className="apple-card p-5 flex items-start justify-between gap-4">
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2 mb-1">
                  <h3 className="font-medium text-lg truncate">{todo.title}</h3>
                  <span
                    className={`text-[10px] px-2 py-0.5 rounded-full font-medium shrink-0 ${
                      todo.priority === 'high'
                        ? 'bg-red-50 text-red-600'
                        : todo.priority === 'medium'
                        ? 'bg-yellow-50 text-yellow-700'
                        : 'bg-[#F5F5F7] text-[#86868B]'
                    }`}
                  >
                    {todo.priority === 'high' ? '高' : todo.priority === 'medium' ? '中' : '低'}
                  </span>
                  <span className="text-[10px] px-2 py-0.5 rounded-full font-medium shrink-0 bg-[#F5F5F7] text-[#86868B]">
                    {todo.scope === 'long_term' ? '长期' : '短期'}
                  </span>
                  {todo.progress !== undefined && todo.progress !== null && (
                    <span className="text-[10px] px-2 py-0.5 rounded-full font-medium shrink-0 bg-blue-50 text-blue-600">
                      {todo.progress.toFixed(0)}%
                    </span>
                  )}
                </div>
                {todo.description && <p className="text-sm text-[#86868B] mt-1">{todo.description}</p>}
                {todo.progress !== undefined && todo.progress !== null && (
                  <div className="mt-2 w-full bg-[#F5F5F7] rounded-full h-1.5">
                    <div 
                      className="bg-blue-600 h-1.5 rounded-full transition-all duration-300"
                      style={{ width: `${todo.progress}%` }}
                    />
                  </div>
                )}
                <p className="text-xs text-[#86868B] mt-2">{new Date(todo.created_at).toLocaleString('zh-CN')}</p>
              </div>
              <div className="flex gap-2 items-center shrink-0">
                <select
                  value={todo.status}
                  onChange={e => handleStatusChange(todo.id, e.target.value)}
                  className="px-3 py-2 text-xs bg-[#F9F9FB] border border-[#E8E8ED] rounded-lg"
                >
                  <option value="pending">待办</option>
                  <option value="in_progress">进行中</option>
                  <option value="completed">已完成</option>
                  <option value="cancelled">已取消</option>
                </select>
                <button
                  onClick={() => handleDelete(todo.id)}
                  className="p-2 rounded-lg text-[#86868B] hover:text-red-600 hover:bg-red-50 transition-colors"
                >
                  <Trash2 size={16} />
                </button>
              </div>
            </div>
            
            {/* Subtasks */}
            {todos.filter(st => st.parent_id === todo.id).map(subtask => (
              <div key={subtask.id} className="ml-8 mt-2 apple-card p-4 flex items-start justify-between gap-4 bg-[#FAFAFC]">
                <div className="flex-1 min-w-0">
                  <div className="flex items-center gap-2 mb-1">
                    <span className="text-[#86868B] text-xs">└</span>
                    <h4 className="font-medium text-sm truncate">{subtask.title}</h4>
                    <span
                      className={`text-[10px] px-2 py-0.5 rounded-full font-medium shrink-0 ${
                        subtask.priority === 'high'
                          ? 'bg-red-50 text-red-600'
                          : subtask.priority === 'medium'
                          ? 'bg-yellow-50 text-yellow-700'
                          : 'bg-[#F5F5F7] text-[#86868B]'
                      }`}
                    >
                      {subtask.priority === 'high' ? '高' : subtask.priority === 'medium' ? '中' : '低'}
                    </span>
                    <span className="text-[10px] px-2 py-0.5 rounded-full font-medium shrink-0 bg-[#F5F5F7] text-[#86868B]">
                      权重: {subtask.weight}
                    </span>
                  </div>
                  {subtask.description && <p className="text-xs text-[#86868B] mt-1 ml-4">{subtask.description}</p>}
                </div>
                <div className="flex gap-2 items-center shrink-0">
                  <select
                    value={subtask.status}
                    onChange={e => handleStatusChange(subtask.id, e.target.value)}
                    className="px-2 py-1 text-xs bg-white border border-[#E8E8ED] rounded-lg"
                  >
                    <option value="pending">待办</option>
                    <option value="in_progress">进行中</option>
                    <option value="completed">已完成</option>
                    <option value="cancelled">已取消</option>
                  </select>
                  <button
                    onClick={() => handleDelete(subtask.id)}
                    className="p-1.5 rounded-lg text-[#86868B] hover:text-red-600 hover:bg-red-50 transition-colors"
                  >
                    <Trash2 size={14} />
                  </button>
                </div>
              </div>
            ))}
          </div>
        ))}
        {todos.filter(t => !t.parent_id).length === 0 && (
          <div className="apple-card p-10 text-center text-[#86868B]">暂无任务</div>
        )}
      </div>
    </div>
  )
}
