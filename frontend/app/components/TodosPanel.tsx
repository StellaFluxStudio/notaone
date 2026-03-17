import { useCallback, useEffect, useState } from 'react'
import { Trash2, CheckCircle2, Circle, Clock, Target, CalendarDays, ChevronDown, ChevronRight, BarChart3 } from 'lucide-react'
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

export function TodosPanel({ onDataReady }: { onDataReady?: (data: unknown) => void }) {
  const [todos, setTodos] = useState<TodoItem[]>([])
  const [statusFilter, setStatusFilter] = useState<string>('all')
  const [scopeFilter, setScopeFilter] = useState<string>('all')
  const [expandedTasks, setExpandedTasks] = useState<Set<string>>(new Set())
  const [message, setMessage] = useState<string>('')

  const loadTodos = useCallback(async () => {
    try {
      const status = statusFilter === 'all' ? null : statusFilter
      const scopeParam = scopeFilter === 'all' ? null : scopeFilter
      const items = await invoke<TodoItem[]>('list_todos', { status, scope: scopeParam })
      setTodos(items)
      onDataReady?.(items)
      
      // Auto-expand all tasks by default
      const parentIds = items.filter(t => !t.parent_id).map(t => t.id)
      setExpandedTasks(prev => {
        if (prev.size === 0) return new Set(parentIds)
        return prev
      })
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
      setTodos(prev => prev.filter(todo => todo.id !== id && todo.parent_id !== id))
      setExpandedTasks(prev => {
        const next = new Set(prev)
        next.delete(id)
        return next
      })
      setMessage('删除成功')
      await loadTodos()
    } catch (error) {
      setMessage(`删除失败: ${error}`)
      console.error('删除 TODO 失败:', error)
    }
  }

  const toggleExpand = (id: string) => {
    setExpandedTasks(prev => {
      const next = new Set(prev)
      if (next.has(id)) next.delete(id)
      else next.add(id)
      return next
    })
  }

  // 计算任务指标
  const parentTodos = todos.filter(t => !t.parent_id)
  const allSubtasks = todos.filter(t => t.parent_id)
  
  const completedTasksCount = todos.filter(t => t.status === 'completed').length
  const totalTasksCount = todos.length

  return (
    <div className="max-w-4xl mx-auto pb-20">
      <div className="mb-10">
        <h1 className="text-4xl font-serif font-medium mb-3 tracking-tight">任务大厅</h1>
        <div className="flex items-center gap-4 text-[#86868B] text-sm">
          <p>Stella 专属任务代理为您服务</p>
          <div className="h-4 w-[1px] bg-[#E8E8ED]"></div>
          <p className="flex items-center gap-1"><BarChart3 size={14} /> 完成度: {totalTasksCount > 0 ? Math.round((completedTasksCount / totalTasksCount) * 100) : 0}% ({completedTasksCount}/{totalTasksCount})</p>
        </div>
        {message && (
          <div className={`mt-4 inline-flex items-center rounded-full px-4 py-2 text-sm font-medium ${
            message.includes('成功') ? 'bg-green-50 text-green-700 border border-green-100' : 'bg-red-50 text-red-700 border border-red-100'
          }`}>
            {message}
          </div>
        )}
      </div>

      <div className="flex flex-col gap-6">
        {/* 过滤器 */}
        <div className="apple-card p-4 flex flex-col sm:flex-row gap-4 items-start sm:items-center justify-between bg-white/50 backdrop-blur-xl">
          <div className="flex gap-2 flex-wrap">
            {STATUS_OPTIONS.map(s => (
              <button
                key={s.key}
                onClick={() => setStatusFilter(s.key)}
                className={`px-4 py-1.5 rounded-full text-sm font-medium transition-all ${
                  statusFilter === s.key
                    ? 'bg-black text-white shadow-md'
                    : 'bg-transparent text-[#86868B] hover:bg-[#F5F5F7] hover:text-black'
                }`}
              >
                {s.label}
              </button>
            ))}
          </div>
          <div className="flex gap-2 flex-wrap sm: border-l border-[#E8E8ED] sm:pl-4">
            {SCOPE_OPTIONS.map(s => (
              <button
                key={s.key}
                onClick={() => setScopeFilter(s.key)}
                className={`px-4 py-1.5 rounded-full text-sm font-medium transition-all ${
                  scopeFilter === s.key
                    ? 'bg-black text-white shadow-md'
                    : 'bg-transparent text-[#86868B] hover:bg-[#F5F5F7] hover:text-black'
                }`}
              >
                {s.label}
              </button>
            ))}
          </div>
        </div>

        {/* 任务列表 */}
        <div className="space-y-4">
          {parentTodos.map(todo => {
            const subtasks = allSubtasks.filter(st => st.parent_id === todo.id)
            const hasSubtasks = subtasks.length > 0
            const isExpanded = expandedTasks.has(todo.id)
            
            // 计算进度
            const totalWeight = subtasks.reduce((acc, st) => acc + (st.weight || 1), 0)
            const completedWeight = subtasks.filter(st => st.status === 'completed').reduce((acc, st) => acc + (st.weight || 1), 0)
            const progress = hasSubtasks 
              ? (totalWeight > 0 ? (completedWeight / totalWeight) * 100 : 0)
              : (todo.status === 'completed' ? 100 : (todo.status === 'in_progress' ? 50 : 0))
              
            const isCompleted = todo.status === 'completed'

            return (
              <div key={todo.id} className="apple-card overflow-hidden bg-white shadow-sm border border-[#E8E8ED]/60 hover:shadow-md transition-shadow">
                {/* 任务主行 */}
                <div className={`p-5 flex items-start gap-4 ${isCompleted ? 'opacity-70' : ''}`}>
                  <button 
                    onClick={() => handleStatusChange(todo.id, isCompleted ? 'pending' : 'completed')}
                    className={`mt-1 shrink-0 transition-colors ${isCompleted ? 'text-green-500' : 'text-[#86868B] hover:text-black'}`}
                  >
                    {isCompleted ? <CheckCircle2 size={24} /> : <Circle size={24} />}
                  </button>
                  
                  <div className="flex-1 min-w-0">
                    <div className="flex items-center gap-3 mb-1.5">
                      <h3 className={`font-medium text-lg truncate flex-1 ${isCompleted ? 'line-through text-[#86868B]' : 'text-black'}`}>
                        {todo.title}
                      </h3>
                      {todo.priority === 'high' && <span className="px-2 py-0.5 rounded text-[10px] font-bold bg-red-50 text-red-600 border border-red-100">紧急</span>}
                      {todo.priority === 'medium' && <span className="px-2 py-0.5 rounded text-[10px] font-bold bg-yellow-50 text-yellow-700 border border-yellow-100">中优</span>}
                      <span className="px-2 py-0.5 rounded text-[10px] font-bold bg-gray-50 text-gray-600 border border-gray-100">
                        {todo.scope === 'long_term' ? '长期' : '短期'}
                      </span>
                    </div>
                    
                    {todo.description && (
                      <p className={`text-sm mb-3 line-clamp-2 ${isCompleted ? 'text-[#A1A1A6]' : 'text-[#86868B]'}`}>
                        {todo.description}
                      </p>
                    )}
                    
                    {todo.tags && todo.tags.length > 0 && (
                      <div className="flex flex-wrap gap-1.5 mb-3">
                        {todo.tags.map((tag, idx) => (
                          <span key={idx} className="px-2 py-0.5 text-[10px] font-medium bg-purple-50 text-purple-700 rounded-full">
                            {tag}
                          </span>
                        ))}
                      </div>
                    )}
                    
                    <div className="flex flex-wrap items-center gap-4 text-xs font-medium text-[#86868B]">
                      <div className="flex items-center gap-1.5">
                        <Clock size={14} />
                        <span>{new Date(todo.created_at).toLocaleDateString('zh-CN')}</span>
                      </div>
                      
                      {hasSubtasks && (
                        <button 
                          onClick={() => toggleExpand(todo.id)}
                          className={`flex items-center gap-1.5 px-2 py-1 rounded-md transition-colors ${
                            isCompleted ? 'bg-green-50 text-green-700 hover:bg-green-100' : 'bg-blue-50 text-blue-700 hover:bg-blue-100'
                          }`}
                        >
                          <Target size={14} />
                          <span>{subtasks.filter(s => s.status === 'completed').length}/{subtasks.length} 子任务</span>
                          {isExpanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
                        </button>
                      )}

                      <div className="flex items-center gap-2 flex-1 min-w-[12rem] max-w-xs ml-auto">
                        <span className="text-[10px] w-6 text-right">{Math.round(progress)}%</span>
                        <div className="flex-1 h-2 bg-[#F5F5F7] rounded-full overflow-hidden">
                          <div 
                            className={`h-full rounded-full transition-all duration-500 ${isCompleted ? 'bg-green-500' : 'bg-blue-600'}`}
                            style={{ width: `${progress}%` }}
                          />
                        </div>
                      </div>
                    </div>
                  </div>
                  
                  <div className="flex items-center gap-2 shrink-0">
                    <select
                      value={todo.status}
                      onChange={e => handleStatusChange(todo.id, e.target.value)}
                      className="px-2.5 py-1.5 text-xs bg-[#F5F5F7] border-none rounded-lg text-[#86868B] cursor-pointer hover:bg-[#E8E8ED] hover:text-black transition-colors focus:ring-0"
                    >
                      <option value="pending">待办</option>
                      <option value="in_progress">进行中</option>
                      <option value="completed">已完成</option>
                      <option value="cancelled">已取消</option>
                    </select>
                    <button
                      type="button"
                      onClick={(e) => {
                        e.preventDefault()
                        e.stopPropagation()
                        handleDelete(todo.id)
                      }}
                      className="p-1.5 rounded-lg text-[#86868B] hover:text-red-500 hover:bg-red-50 transition-colors"
                      title="删除任务"
                    >
                      <Trash2 size={16} />
                    </button>
                  </div>
                </div>

                {/* 子任务列表 */}
                {hasSubtasks && isExpanded && (
                  <div className="bg-[#F9F9FB] border-t border-[#E8E8ED]/60 p-4 pl-14">
                    <div className="space-y-2">
                      {subtasks.map(subtask => {
                        const isSubtaskCompleted = subtask.status === 'completed'
                        return (
                          <div key={subtask.id} className={`group flex items-start justify-between gap-3 p-2.5 bg-white rounded-xl border border-[#E8E8ED]/60 hover:border-[#D2D2D7] transition-colors ${
                            isSubtaskCompleted ? 'opacity-70' : ''
                          }`}>
                            <button 
                              onClick={() => handleStatusChange(subtask.id, isSubtaskCompleted ? 'pending' : 'completed')}
                              className={`mt-0.5 shrink-0 transition-colors ${isSubtaskCompleted ? 'text-green-500' : 'text-[#86868B] hover:text-black'}`}
                            >
                              {isSubtaskCompleted ? <CheckCircle2 size={16} /> : <Circle size={16} />}
                            </button>
                            
                            <div className="flex-1 min-w-0">
                              <div className="flex items-center gap-2">
                                <h4 className={`font-medium text-sm truncate ${isSubtaskCompleted ? 'line-through text-[#86868B]' : 'text-black'}`}>
                                  {subtask.title}
                                </h4>
                                {subtask.priority === 'high' && <span className="w-1.5 h-1.5 rounded-full bg-red-500" title="高优" />}
                              </div>
                              {subtask.description && (
                                <p className="text-xs text-[#86868B] mt-1 truncate">{subtask.description}</p>
                              )}
                            </div>
                            
                            <div className="flex items-center gap-2 shrink-0 md:opacity-0 group-hover:opacity-100 transition-opacity">
                              <span className="text-[10px] text-[#A1A1A6] mr-1 border border-[#E8E8ED] px-1.5 py-0.5 rounded">权: {subtask.weight}</span>
                              <select
                                value={subtask.status}
                                onChange={e => handleStatusChange(subtask.id, e.target.value)}
                                className="px-2 py-1 text-[11px] bg-[#F5F5F7] rounded-md text-[#86868B] cursor-pointer"
                              >
                                <option value="pending">待办</option>
                                <option value="in_progress">进行中</option>
                                <option value="completed">已完成</option>
                                <option value="cancelled">取消</option>
                              </select>
                              <button
                                type="button"
                                onClick={(e) => {
                                  e.preventDefault()
                                  e.stopPropagation()
                                  handleDelete(subtask.id)
                                }}
                                className="p-1 text-[#86868B] hover:text-red-500 transition-colors"
                              >
                                <Trash2 size={14} />
                              </button>
                            </div>
                          </div>
                        )
                      })}
                    </div>
                  </div>
                )}
              </div>
            )
          })}
          
          {parentTodos.length === 0 && (
            <div className="apple-card p-16 flex flex-col items-center justify-center text-[#86868B] bg-white/50 backdrop-blur-xl border-dashed">
              <CalendarDays size={48} className="text-[#D2D2D7] mb-4" strokeWidth={1} />
              <p className="text-lg font-medium text-black mb-1">所有任务已清空</p>
              <p className="text-sm border shadow-sm px-4 py-2 mt-2 rounded bg-[#FAFAFC]">你可以召唤 Stella 为你安排新的计划</p>
            </div>
          )}
        </div>
      </div>
    </div>
  )
}
