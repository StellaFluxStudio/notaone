import { useCallback, useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Clock, Play, Plus, RefreshCw, Trash2, ToggleLeft, ToggleRight } from 'lucide-react'
import { motion } from 'framer-motion'
import { ScheduledTask, TaskExecutionLog } from '../types'

const TASK_TYPES = [
  { value: 'auto_title_sessions', label: '自动命名会话', description: '扫描未命名会话并生成标题' },
  { value: 'cache_refresh', label: '缓存刷新', description: '自动刷新 Gitea/GitHub 和 Wakapi 数据缓存' },
]

export function CronPanel() {
  const [tasks, setTasks] = useState<ScheduledTask[]>([])
  const [logs, setLogs] = useState<Record<string, TaskExecutionLog[]>>({})
  const [loading, setLoading] = useState(false)
  const [message, setMessage] = useState('')
  const [showCreateForm, setShowCreateForm] = useState(false)
  
  // Form state
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [taskType, setTaskType] = useState('auto_title_sessions')
  const [cronExpression, setCronExpression] = useState('0 */6 * * *')
  const [enabled, setEnabled] = useState(true)

  const loadLogs = useCallback(async (taskId: string) => {
    try {
      const data = await invoke<TaskExecutionLog[]>('get_task_execution_logs', { taskId, limit: 10 })
      setLogs(prev => ({ ...prev, [taskId]: data }))
    } catch (error) {
      console.error('Failed to load logs:', error)
    }
  }, [])

  const loadTasks = useCallback(async () => {
    try {
      const data = await invoke<ScheduledTask[]>('list_scheduled_tasks')
      setTasks(data)
      
      // Auto-load logs for all tasks
      for (const task of data) {
        try {
          const taskLogs = await invoke<TaskExecutionLog[]>('get_task_execution_logs', { taskId: task.id, limit: 10 })
          setLogs(prev => ({ ...prev, [task.id]: taskLogs }))
        } catch (error) {
          console.error(`Failed to load logs for task ${task.id}:`, error)
        }
      }
    } catch (error) {
      setMessage(`加载失败: ${error}`)
    }
  }, [])

  useEffect(() => {
    loadTasks()
  }, [loadTasks])

  const handleCreate = async () => {
    if (!name.trim() || !cronExpression.trim()) {
      setMessage('请填写任务名称和 Cron 表达式')
      return
    }
    setLoading(true)
    setMessage('')
    try {
      await invoke('create_scheduled_task', {
        name,
        description: description || null,
        taskType,
        cronExpression,
        enabled,
        config: null,
      })
      setName('')
      setDescription('')
      setCronExpression('0 */6 * * *')
      setEnabled(true)
      setShowCreateForm(false)
      setMessage('创建成功')
      await loadTasks()
    } catch (error) {
      setMessage(`创建失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  const handleToggle = async (task: ScheduledTask) => {
    setLoading(true)
    try {
      await invoke('update_scheduled_task', {
        id: task.id,
        name: null,
        description: null,
        cronExpression: null,
        enabled: !task.enabled,
        config: null,
      })
      await loadTasks()
    } catch (error) {
      setMessage(`更新失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  const handleDelete = async (taskId: string) => {
    if (!window.confirm('确定要删除该任务吗？')) return
    setLoading(true)
    try {
      await invoke('delete_scheduled_task', { id: taskId })
      setMessage('删除成功')
      await loadTasks()
    } catch (error) {
      setMessage(`删除失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  const handleTrigger = async (taskId: string) => {
    setLoading(true)
    setMessage('')
    try {
      const result = await invoke<string>('trigger_task_now', { taskId })
      setMessage(`✓ ${result}`)
    } catch (error) {
      setMessage(`执行失败: ${error}`)
    } finally {
      // Always reload tasks and logs, whether success or failure
      // Backend writes the log before returning, so we always fetch it
      await loadTasks()
      await loadLogs(taskId)
      setLoading(false)
    }
  }

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div className="flex items-end justify-between">
        <div>
          <h1 className="text-5xl font-serif font-medium tracking-tight">定时任务</h1>
          <p className="text-sm text-[#86868B] mt-2">管理 Agent 的自动化任务和调度</p>
        </div>
        <button
          onClick={() => setShowCreateForm(!showCreateForm)}
          className="inline-flex items-center gap-2 px-5 py-3 rounded-xl bg-black text-white hover:bg-[#1D1D1F] transition-colors"
        >
          <Plus size={16} /> 新建任务
        </button>
      </div>

      {message && (
        <motion.div
          initial={{ opacity: 0, scale: 0.95 }}
          animate={{ opacity: 1, scale: 1 }}
          className={`p-4 rounded-xl text-sm ${
            message.includes('失败') || message.includes('错误')
              ? 'bg-red-50 text-red-700 border border-red-200'
              : 'bg-black text-white'
          }`}
        >
          {message}
        </motion.div>
      )}

      {showCreateForm && (
        <div className="apple-card p-8 space-y-4">
          <h2 className="text-xl font-medium">新建定时任务</h2>
          
          <div>
            <label className="block text-sm font-medium text-[#86868B] mb-2">任务名称</label>
            <input
              value={name}
              onChange={e => setName(e.target.value)}
              placeholder="例如：每日会话命名"
              className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-[#86868B] mb-2">描述（可选）</label>
            <input
              value={description}
              onChange={e => setDescription(e.target.value)}
              placeholder="任务说明"
              className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
            />
          </div>

          <div>
            <label className="block text-sm font-medium text-[#86868B] mb-2">任务类型</label>
            <select
              value={taskType}
              onChange={e => setTaskType(e.target.value)}
              className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
            >
              {TASK_TYPES.map(type => (
                <option key={type.value} value={type.value}>
                  {type.label} - {type.description}
                </option>
              ))}
            </select>
          </div>

          <div>
            <label className="block text-sm font-medium text-[#86868B] mb-2">Cron 表达式</label>
            <input
              value={cronExpression}
              onChange={e => setCronExpression(e.target.value)}
              placeholder="0 */6 * * *"
              className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10 font-mono text-sm"
            />
            <p className="text-xs text-[#86868B] mt-1">
              示例：0 */6 * * * (每 6 小时) | 0 0 * * * (每天午夜) | */30 * * * * (每 30 分钟)
            </p>
          </div>

          <label className="flex items-center gap-2 text-sm">
            <input
              type="checkbox"
              checked={enabled}
              onChange={e => setEnabled(e.target.checked)}
              className="w-4 h-4"
            />
            <span className="text-[#86868B]">启用任务</span>
          </label>

          <div className="flex gap-3">
            <button
              onClick={handleCreate}
              disabled={loading}
              className="px-5 py-3 rounded-xl bg-black text-white hover:bg-[#1D1D1F] disabled:bg-[#86868B] transition-colors"
            >
              {loading ? '创建中...' : '创建任务'}
            </button>
            <button
              onClick={() => setShowCreateForm(false)}
              className="px-5 py-3 rounded-xl border border-[#E8E8ED] bg-white text-[#86868B] hover:text-black transition-colors"
            >
              取消
            </button>
          </div>
        </div>
      )}

      <div className="space-y-3">
        {tasks.map(task => (
          <div key={task.id} className="apple-card p-6">
            <div className="flex items-start justify-between gap-4">
              <div className="flex-1">
                <div className="flex items-center gap-3 mb-2">
                  <h3 className="text-lg font-medium">{task.name}</h3>
                  {task.enabled ? (
                    <span className="px-2 py-0.5 rounded text-[10px] font-bold bg-green-50 text-green-600 border border-green-100">
                      启用
                    </span>
                  ) : (
                    <span className="px-2 py-0.5 rounded text-[10px] font-bold bg-gray-50 text-gray-600 border border-gray-100">
                      禁用
                    </span>
                  )}
                </div>
                
                {task.description && (
                  <p className="text-sm text-[#86868B] mb-3">{task.description}</p>
                )}
                
                <div className="flex flex-wrap gap-4 text-xs text-[#86868B]">
                  <div className="flex items-center gap-1.5">
                    <Clock size={14} />
                    <span className="font-mono">{task.cron_expression}</span>
                  </div>
                  <div>类型: {TASK_TYPES.find(t => t.value === task.task_type)?.label || task.task_type}</div>
                  {task.last_run && (
                    <div>上次运行: {new Date(task.last_run).toLocaleString('zh-CN')}</div>
                  )}
                  {logs[task.id] && logs[task.id].length > 0 && logs[task.id][0] && (
                    <div className={`flex items-center gap-1 ${
                      logs[task.id][0].status === 'success' ? 'text-green-600' : 'text-red-600'
                    }`}>
                      {logs[task.id][0].status === 'success' ? '✓' : '✗'} 
                      {logs[task.id][0].output || logs[task.id][0].error || '最近执行'}
                    </div>
                  )}
                </div>
              </div>

              <div className="flex items-center gap-2 shrink-0">
                <button
                  onClick={() => handleToggle(task)}
                  disabled={loading}
                  className="p-2 rounded-lg text-[#86868B] hover:text-black hover:bg-[#F5F5F7] transition-colors"
                  title={task.enabled ? '禁用' : '启用'}
                >
                  {task.enabled ? <ToggleRight size={20} /> : <ToggleLeft size={20} />}
                </button>
                <button
                  onClick={() => handleTrigger(task.id)}
                  disabled={loading}
                  className="p-2 rounded-lg text-[#86868B] hover:text-blue-600 hover:bg-blue-50 transition-colors"
                  title="立即执行"
                >
                  <Play size={16} />
                </button>
                <button
                  onClick={() => handleDelete(task.id)}
                  disabled={loading}
                  className="p-2 rounded-lg text-[#86868B] hover:text-red-600 hover:bg-red-50 transition-colors"
                  title="删除"
                >
                  <Trash2 size={16} />
                </button>
              </div>
            </div>

            {/* Execution Logs Section - Always show */}
            <div className="mt-4 pt-4 border-t border-[#E8E8ED]/60">
              <div className="flex items-center justify-between mb-2">
                <h4 className="text-sm font-medium text-[#86868B]">执行日志</h4>
                <button
                  onClick={() => loadLogs(task.id)}
                  className="text-xs text-[#86868B] hover:text-black transition-colors flex items-center gap-1"
                >
                  <RefreshCw size={12} />
                  刷新
                </button>
              </div>
              
              {logs[task.id] && logs[task.id].length > 0 ? (
                <div className="space-y-2">
                  {logs[task.id].slice(0, 5).map(log => (
                    <div
                      key={log.id}
                      className={`text-xs p-3 rounded-lg ${
                        log.status === 'success'
                          ? 'bg-green-50 text-green-700 border border-green-100'
                          : 'bg-red-50 text-red-700 border border-red-100'
                      }`}
                    >
                      <div className="flex items-center justify-between mb-1">
                        <span className="font-medium">{log.status === 'success' ? '✓ 成功' : '✗ 失败'}</span>
                        <span className="text-[10px] opacity-70">{new Date(log.executed_at).toLocaleString('zh-CN')}</span>
                      </div>
                      {log.output && <div className="mt-1 font-medium">{log.output}</div>}
                      {log.error && <div className="mt-1 text-red-600 font-mono text-[11px]">{log.error}</div>}
                      {log.duration_ms !== null && <div className="mt-1 text-[10px] opacity-70">耗时: {log.duration_ms}ms</div>}
                    </div>
                  ))}
                </div>
              ) : (
                <div className="text-xs text-[#86868B] bg-[#F9F9FB] rounded-lg p-4 text-center">
                  暂无执行记录，点击上方播放按钮立即执行
                </div>
              )}
            </div>
          </div>
        ))}

        {tasks.length === 0 && (
          <div className="apple-card p-16 flex flex-col items-center justify-center text-[#86868B] bg-white/50 backdrop-blur-xl border-dashed">
            <Clock size={48} className="text-[#D2D2D7] mb-4" strokeWidth={1} />
            <p className="text-lg font-medium text-black mb-1">暂无定时任务</p>
            <p className="text-sm">创建任务让 Agent 自动为你工作</p>
          </div>
        )}
      </div>
    </div>
  )
}
