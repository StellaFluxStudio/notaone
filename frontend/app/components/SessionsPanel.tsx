import { useCallback, useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { Plus, RefreshCcw } from 'lucide-react'
import { Session } from '../types'

export function SessionsPanel({
  currentSessionId,
  onSelectSession,
}: {
  currentSessionId: string | null
  onSelectSession: (sessionId: string) => void
}) {
  const [sessions, setSessions] = useState<Session[]>([])
  const [newTitle, setNewTitle] = useState('')
  const [loading, setLoading] = useState(false)
  const [message, setMessage] = useState('')

  const loadSessions = useCallback(async () => {
    try {
      const data = await invoke<Session[]>('list_sessions')
      setSessions(data)
    } catch (error) {
      setMessage(`加载会话失败: ${error}`)
    }
  }, [])

  useEffect(() => {
    loadSessions()
  }, [loadSessions])

  const handleCreate = async () => {
    const title = newTitle.trim() || `Session ${new Date().toLocaleString('zh-CN')}`
    setLoading(true)
    setMessage('')
    try {
      const session = await invoke<Session>('create_session', { title })
      setNewTitle('')
      await loadSessions()
      onSelectSession(session.id)
      setMessage('已创建并切换到新会话')
    } catch (error) {
      setMessage(`创建会话失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div>
        <h1 className="text-5xl font-serif font-medium tracking-tight">Session 管理</h1>
        <p className="text-sm text-[#86868B] mt-2">管理聊天会话，切换上下文，保持任务讨论分组清晰</p>
      </div>

      <div className="apple-card p-8 space-y-4">
        <h2 className="text-xl font-medium">新建会话</h2>
        <div className="flex gap-3">
          <input
            value={newTitle}
            onChange={e => setNewTitle(e.target.value)}
            onKeyDown={e => e.key === 'Enter' && handleCreate()}
            placeholder="例如：本周目标拆解"
            className="flex-1 px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
          />
          <button
            onClick={handleCreate}
            disabled={loading}
            className="px-5 py-3 rounded-xl bg-black text-white hover:bg-[#1D1D1F] disabled:bg-[#86868B] transition-colors inline-flex items-center gap-2"
          >
            <Plus size={16} /> 创建
          </button>
          <button
            onClick={loadSessions}
            className="px-4 py-3 rounded-xl border border-[#E8E8ED] bg-white text-[#86868B] hover:text-black transition-colors"
          >
            <RefreshCcw size={16} />
          </button>
        </div>
        {message && (
          <div className="text-sm px-4 py-3 rounded-xl bg-[#F9F9FB] border border-[#E8E8ED] text-[#4B4B50]">
            {message}
          </div>
        )}
      </div>

      <div className="space-y-3">
        {sessions.map(session => (
          <button
            key={session.id}
            onClick={() => onSelectSession(session.id)}
            className={`w-full text-left apple-card p-5 border transition-colors ${
              currentSessionId === session.id
                ? 'border-black/20 bg-white'
                : 'border-transparent hover:border-[#E8E8ED]'
            }`}
          >
            <div className="flex items-center justify-between gap-3">
              <h3 className="font-medium text-lg truncate flex-1">{session.title}</h3>
              <div className="flex items-center gap-2 shrink-0">
                {(session.title.startsWith('New Chat') || session.title.startsWith('Session')) && (
                  <span className="text-[10px] uppercase tracking-wider px-2 py-1 rounded-full bg-amber-50 text-amber-600 border border-amber-100">
                    待命名
                  </span>
                )}
                {currentSessionId === session.id && (
                  <span className="text-[10px] uppercase tracking-wider px-2 py-1 rounded-full bg-black text-white">
                    当前
                  </span>
                )}
              </div>
            </div>
            <p className="text-xs text-[#86868B] mt-2">{new Date(session.updated_at).toLocaleString('zh-CN')}</p>
            <p className="text-[11px] text-[#86868B] mt-1 font-mono truncate">{session.id}</p>
          </button>
        ))}
        {sessions.length === 0 && (
          <div className="apple-card p-10 text-center text-[#86868B] text-sm">暂无会话，先创建一个吧。</div>
        )}
      </div>
    </div>
  )
}
