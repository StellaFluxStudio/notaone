'use client'

import React, { useCallback, useEffect, useRef, useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import { Box, Command, LayoutGrid, MessagesSquare, Plus, Settings, Sparkles, Wrench, PanelRightClose, PanelRightOpen, User, Clock, GitBranch, BookOpen, Square, TimerReset } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification'

import { Message, Session, AppView } from './types'
import { NavItem } from './components/ui/NavItem'
import { AIResponse, MetaMessage, ReasoningMessage, ToolCallMessage, UserMessage } from './components/ui/ChatBubbles'
import { HomePanel } from './components/HomePanel'
import { TodosPanel } from './components/TodosPanel'
import { SessionsPanel } from './components/SessionsPanel'
import { SkillsPanel } from './components/SkillsPanel'
import { SettingsPanel } from './components/SettingsPanel'
import { ProfilePanel } from './components/ProfilePanel'
import { CronPanel } from './components/CronPanel'
import { GiteaPanel } from './components/GiteaPanel'
import { NotesPanel } from './components/NotesPanel'
import { PomodoroPanel } from './components/PomodoroPanel'

export default function AppLayout() {
  const INACTIVITY_MS = 30 * 60 * 1000
  const [activeView, setActiveView] = useState<AppView>('home')
  const [isChatOpen, setIsChatOpen] = useState(true)
  const [mounted, setMounted] = useState(false)
  const [currentSessionId, setCurrentSessionId] = useState<string | null>(null)
  const [currentSessionTitle, setCurrentSessionTitle] = useState<string>('New Chat')
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [loading, setLoading] = useState(false)
  const [streamingContent, setStreamingContent] = useState('')
  const [streamingReasoning, setStreamingReasoning] = useState('')
  const [isStreaming, setIsStreaming] = useState(false)
  const [requiresNewSession, setRequiresNewSession] = useState(false)
  const [abortController, setAbortController] = useState<AbortController | null>(null)
  const messagesEndRef = useRef<HTMLDivElement>(null)
  const streamListenerReadyRef = useRef(false)
  const inactivityTimerRef = useRef<number | null>(null)
  const currentSessionIdRef = useRef<string | null>(null)

  const resetInactivityTimer = useCallback(() => {
    if (inactivityTimerRef.current) {
      window.clearTimeout(inactivityTimerRef.current)
    }
    inactivityTimerRef.current = window.setTimeout(() => {
      setMessages([])
      setStreamingContent('')
      setStreamingReasoning('')
      setIsStreaming(false)
      setLoading(false)
      setRequiresNewSession(true)
    }, INACTIVITY_MS)
  }, [INACTIVITY_MS])

  const initSession = useCallback(async () => {
    try {
      const sessions = await invoke<Session[]>('list_sessions')
      if (sessions.length > 0) {
        setCurrentSessionId(sessions[0].id)
      } else {
        const session = await invoke<Session>('create_session', { title: 'New Chat' })
        setCurrentSessionId(session.id)
      }
    } catch (error) {
      console.error('Init session failed:', error)
    }
  }, [])

  const loadMessages = useCallback(async (sessionId: string) => {
    try {
      const [msgs, session] = await Promise.all([
        invoke<Message[]>('get_messages', { sessionId }),
        invoke<Session>('get_session', { id: sessionId })
      ])
      setMessages(msgs)
      setCurrentSessionTitle(session?.title || 'New Chat')
      setRequiresNewSession(false)
      resetInactivityTimer()
    } catch (error) {
      console.error('Load messages failed:', error)
    }
  }, [resetInactivityTimer])

  useEffect(() => {
    currentSessionIdRef.current = currentSessionId
  }, [currentSessionId])

  useEffect(() => {
    setMounted(true)
    initSession()
    resetInactivityTimer()

    if (streamListenerReadyRef.current) return
    streamListenerReadyRef.current = true

    let unlistenChunk: null | (() => void) = null
    let unlistenReasoning: null | (() => void) = null
    let unlistenMessageAdded: null | (() => void) = null
    let unlistenAlarmTriggered: null | (() => void) = null

    listen<{ content: string; session_id: string }>('stream-chunk', event => {
      if (event.payload.session_id === currentSessionIdRef.current) {
        setStreamingContent(event.payload.content ?? '')
        setIsStreaming(true)
        resetInactivityTimer()
      }
    }).then(fn => {
      unlistenChunk = fn
    })

    listen<{ content: string; session_id: string }>('stream-reasoning', event => {
      if (event.payload.session_id === currentSessionIdRef.current) {
        setStreamingReasoning(event.payload.content ?? '')
        setIsStreaming(true)
        resetInactivityTimer()
      }
    }).then(fn => {
      unlistenReasoning = fn
    })

    listen<{ session_id: string }>('message-added', async event => {
      if (event.payload.session_id === currentSessionIdRef.current) {
        try {
          const msgs = await invoke<Message[]>('get_messages', { sessionId: event.payload.session_id })
          setMessages(msgs)
          setRequiresNewSession(false)
          resetInactivityTimer()
        } catch (error) {
          console.error('Failed to reload messages:', error)
        }
      }
    }).then(fn => {
      unlistenMessageAdded = fn
    })

    listen<{ title: string; note?: string | null }>('alarm-triggered', async event => {
      try {
        let permissionGranted = await isPermissionGranted()
        if (!permissionGranted) {
          const permission = await requestPermission()
          permissionGranted = permission === 'granted'
        }
        if (permissionGranted) {
          await sendNotification({
            title: event.payload.title || '闹钟提醒',
            body: event.payload.note || '你设置的提醒时间到了。',
          })
        }
      } catch (error) {
        console.error('Alarm notification failed:', error)
      }
    }).then(fn => {
      unlistenAlarmTriggered = fn
    })

    return () => {
      if (unlistenChunk) unlistenChunk()
      if (unlistenReasoning) unlistenReasoning()
      if (unlistenMessageAdded) unlistenMessageAdded()
      if (unlistenAlarmTriggered) unlistenAlarmTriggered()
      if (inactivityTimerRef.current) window.clearTimeout(inactivityTimerRef.current)
    }
  }, [initSession, resetInactivityTimer])

  useEffect(() => {
    if (currentSessionId) loadMessages(currentSessionId)
  }, [currentSessionId, loadMessages])

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }, [messages, streamingContent, streamingReasoning])

  const createNewSession = async () => {
    const session = await invoke<Session>('create_session', {
      title: `New Chat ${new Date().toLocaleString('zh-CN')}`,
    })
    setCurrentSessionId(session.id)
    setMessages([])
    setStreamingContent('')
    setStreamingReasoning('')
    setIsStreaming(false)
    setRequiresNewSession(false)
    resetInactivityTimer()
    return session.id
  }

  const handleSend = async () => {
    if (!input.trim() || loading) return

    let targetSessionId = currentSessionId
    if (!targetSessionId || requiresNewSession) {
      targetSessionId = await createNewSession()
    }
    if (!targetSessionId) return

    resetInactivityTimer()

    const userMessage = input
    setInput('')
    setLoading(true)
    setStreamingContent('')
    setStreamingReasoning('')
    setIsStreaming(false)

    setMessages(prev => [...prev, {
      id: 'temp-' + Date.now(),
      session_id: targetSessionId,
      role: 'user',
      content: userMessage,
      created_at: new Date().toISOString(),
    }])

    try {
      await invoke<string>('send_message', { sessionId: targetSessionId, content: userMessage })
    } catch (error) {
      // Show error inline in the chat
      setMessages(prev => [...prev, {
        id: 'err-' + Date.now(),
        session_id: targetSessionId,
        role: 'assistant',
        content: `**错误**: ${error}`,
        created_at: new Date().toISOString(),
      }])
    } finally {
      setStreamingContent('')
      setStreamingReasoning('')
      setIsStreaming(false)
      setLoading(false)
      await loadMessages(targetSessionId)
      resetInactivityTimer()
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    const nativeEvent = e.nativeEvent as KeyboardEvent & { isComposing?: boolean; keyCode?: number }
    if (nativeEvent.isComposing || nativeEvent.keyCode === 229) {
      return
    }

    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      resetInactivityTimer()
      handleSend()
    }
  }

  const handleSetActiveView = useCallback(async (view: AppView) => {
    setActiveView(view)
    try {
      // Clear data first, each panel will push its own data when loaded
      await invoke('set_active_view', { view, data: null })
    } catch (e) {
      console.error('set_active_view failed:', e)
    }
  }, [])

  const handlePageData = useCallback(async (view: AppView, data: unknown) => {
    try {
      await invoke('set_active_view', { view, data })
    } catch (e) {
      console.error('set_active_view with data failed:', e)
    }
  }, [])

  const handleStop = () => {
    if (abortController) {
      abortController.abort()
      setAbortController(null)
    }
    setLoading(false)
    setIsStreaming(false)
    setStreamingContent('')
    setStreamingReasoning('')
  }

  if (!mounted) return null

  return (
    <div className="h-screen w-screen flex bg-[#F5F5F7] text-[#1D1D1F] font-sans overflow-hidden relative">
      <div className="noise-overlay" />
      <div className="absolute top-0 right-0 w-[40vw] h-[40vh] bg-white opacity-50 blur-[100px] pointer-events-none" />

      {/* Left nav */}
      <nav className="w-[80px] h-full py-10 border-r border-[#E8E8ED] bg-[#F5F5F7]/80 backdrop-blur-md z-10 overflow-y-auto scrollbar-hide flex-shrink-0">
        <div className="flex flex-col gap-8 w-full items-center min-h-max pb-10">
          <NavItem active={activeView === 'home'}     icon={<LayoutGrid size={22} />} onClick={() => handleSetActiveView('home')} />
          <NavItem active={activeView === 'profile'}  icon={<User size={22} />}       onClick={() => handleSetActiveView('profile')} />
          <NavItem active={activeView === 'skills'}   icon={<Wrench size={22} />}     onClick={() => handleSetActiveView('skills')} />
          <NavItem active={activeView === 'todos'}    icon={<Box size={22} />}         onClick={() => handleSetActiveView('todos')} />
          <NavItem active={activeView === 'notes'}    icon={<BookOpen size={22} />}   onClick={() => handleSetActiveView('notes')} />
          <NavItem active={activeView === 'sessions'} icon={<MessagesSquare size={22} />} onClick={() => handleSetActiveView('sessions')} />
          <NavItem active={activeView === 'gitea'}    icon={<GitBranch size={22} />}  onClick={() => handleSetActiveView('gitea')} />
          <NavItem active={activeView === 'pomodoro'} icon={<TimerReset size={22} />} onClick={() => handleSetActiveView('pomodoro')} />
          <NavItem active={activeView === 'cron'}     icon={<Clock size={22} />}      onClick={() => handleSetActiveView('cron')} />
          <NavItem active={activeView === 'settings'} icon={<Settings size={22} />}   onClick={() => handleSetActiveView('settings')} />
        </div>
      </nav>

      {/* Main content area */}
      <main className={`flex-1 min-w-0 h-full overflow-y-auto z-30 py-10 scrollbar-hide relative transition-[padding] duration-500 ease-out ${isChatOpen ? 'px-8 md:px-10 lg:px-12' : 'px-8 md:px-16 lg:px-24'}`}>
        {/* Toggle Chat Button (Float when closed) */}
        {!isChatOpen && (
          <button 
            onClick={() => setIsChatOpen(true)}
            className="fixed top-8 right-8 z-[100] w-12 h-12 rounded-full bg-white/90 backdrop-blur-md border border-black/5 flex items-center justify-center text-black shadow-[0_4px_24px_rgba(0,0,0,0.06)] hover:bg-white hover:scale-105 transition-all group"
            title="呼出 Stella"
          >
            <Sparkles size={20} className="group-hover:animate-pulse" />
          </button>
        )}

        <motion.div
          key={activeView}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.35, ease: [0.16, 1, 0.3, 1] }}
          className="mt-6"
        >
          {activeView === 'home'     && <HomePanel onOpenTodos={() => handleSetActiveView('todos')} isChatOpen={isChatOpen} onDataReady={(d) => handlePageData('home', d)} />}
          {activeView === 'profile'  && <ProfilePanel />}
          {activeView === 'todos'    && <TodosPanel onDataReady={(d) => handlePageData('todos', d)} />}
          {activeView === 'notes'    && <NotesPanel onDataReady={(d) => handlePageData('notes', d)} />}
          {activeView === 'sessions' && (
            <SessionsPanel
              currentSessionId={currentSessionId}
              onSelectSession={setCurrentSessionId}
            />
          )}
          {activeView === 'skills'   && <SkillsPanel />}
          {activeView === 'gitea'    && <GiteaPanel onDataReady={(d) => handlePageData('gitea', d)} />}
          {activeView === 'pomodoro' && <PomodoroPanel onDataReady={(d) => handlePageData('pomodoro', d)} />}
          {activeView === 'cron'     && <CronPanel />}
          {activeView === 'settings' && <SettingsPanel />}
        </motion.div>
      </main>

      {/* Right: persistent Stella chat panel */}
      <AnimatePresence>
        {isChatOpen && (
          <motion.aside
            initial={{ width: 0, opacity: 0 }}
            animate={{ width: 404, opacity: 1 }}
            exit={{ width: 0, opacity: 0 }}
            transition={{ type: 'spring', bounce: 0, duration: 0.4 }}
            className="py-6 flex-shrink-0 z-20 overflow-visible relative"
          >
            <div className="apple-glass w-[380px] h-full rounded-[2rem] flex flex-col overflow-hidden pointer-events-auto border border-black/5 bg-white/60 backdrop-blur-xl shadow-sm">
          {/* Header */}
          <div className="px-6 py-6 pb-4 border-b border-black/5">
            <div className="flex items-center gap-3 mb-2">
              <div className="w-8 h-8 rounded-full bg-black text-white flex items-center justify-center">
                <Sparkles size={14} />
              </div>
              <div className="flex flex-col flex-1 min-w-0">
                <span className="font-medium text-sm leading-none">Stella Assistant</span>
                <span className="text-[#86868B] text-[10px] uppercase font-bold tracking-wider mt-1">
                  {isStreaming ? 'TYPING...' : 'AVAILABLE'}
                </span>
              </div>
              <button
                onClick={createNewSession}
                className="w-8 h-8 rounded-full border border-[#E8E8ED] bg-white text-[#86868B] hover:text-black hover:border-black/20 transition-colors flex items-center justify-center shrink-0"
                title="新建会话"
              >
                <Plus size={14} />
              </button>
              <button
                onClick={() => setIsChatOpen(false)}
                className="w-8 h-8 rounded-full border border-[#E8E8ED] bg-[#F5F5F7] text-[#86868B] hover:text-black hover:border-black/20 transition-colors flex items-center justify-center shrink-0"
                title="收起边栏"
              >
                <PanelRightClose size={14} />
              </button>
            </div>
            {currentSessionId && (
              <div className="flex items-center gap-2 mt-3 pt-3 border-t border-black/5">
                <span className="text-xs text-[#86868B] truncate flex-1" title={currentSessionTitle}>
                  {currentSessionTitle}
                </span>
                {(currentSessionTitle.startsWith('New Chat') || currentSessionTitle.startsWith('Session')) && (
                  <span className="text-[9px] uppercase tracking-wider px-2 py-0.5 rounded-full bg-amber-50 text-amber-600 border border-amber-100 shrink-0">
                    待命名
                  </span>
                )}
              </div>
            )}
          </div>

          {/* Messages */}
          <div className="flex-1 p-6 overflow-y-auto flex flex-col gap-4">
            {messages.length === 0 && (
              <div className="text-center text-[#86868B] text-sm mt-8">
                {requiresNewSession
                  ? '已空闲 30 分钟，聊天页面已自动清空。继续输入会自动创建新会话。'
                  : '和 Stella 说话，直接管理你的任务'}
              </div>
            )}
            {messages.map(msg =>
              msg.role === 'user' ? <UserMessage key={msg.id} text={msg.content} />
                : msg.role === 'assistant' ? <AIResponse key={msg.id} text={msg.content} />
                : msg.role === 'reasoning' ? <ReasoningMessage key={msg.id} text={msg.content} />
                : msg.role === 'tool_call' ? <ToolCallMessage key={msg.id} text={msg.content} />
                : msg.role === 'tool_result' ? null
                : msg.role === 'meta_skill' ? <MetaMessage key={msg.id} text={msg.content} />
                : <MetaMessage key={msg.id} text={`${msg.role}: ${msg.content}`} />
            )}
            {streamingReasoning && <ReasoningMessage text={streamingReasoning} streaming />}
            {streamingContent && <AIResponse text={streamingContent} streaming />}
            {loading && !streamingContent && (
              <div className="flex gap-3">
                <div className="w-6 h-6 rounded-full bg-black flex-shrink-0 flex items-center justify-center text-white">
                  <Sparkles size={10} />
                </div>
                <div className="flex space-x-1 items-center">
                  <div className="w-2 h-2 bg-[#86868B] rounded-full animate-bounce" />
                  <div className="w-2 h-2 bg-[#86868B] rounded-full animate-bounce" style={{ animationDelay: '0.1s' }} />
                  <div className="w-2 h-2 bg-[#86868B] rounded-full animate-bounce" style={{ animationDelay: '0.2s' }} />
                </div>
              </div>
            )}
            <div ref={messagesEndRef} />
          </div>

          {/* Input */}
          <div className="p-4 pt-0">
            <div className="w-full bg-white border border-[#E8E8ED] rounded-full px-5 py-3 shadow-[0_2px_8px_rgba(0,0,0,0.02)] flex items-center gap-2">
              <textarea
                value={input}
                onChange={e => setInput(e.target.value)}
                onKeyDown={handleKeyDown}
                placeholder="Ask Stella..."
                disabled={loading}
                rows={1}
                className="w-full bg-transparent outline-none text-sm placeholder-[#86868B] resize-none overflow-hidden"
                style={{ minHeight: '20px', maxHeight: '120px' }}
                onInput={(e) => {
                  const target = e.target as HTMLTextAreaElement
                  target.style.height = 'auto'
                  target.style.height = `${Math.min(target.scrollHeight, 120)}px`
                }}
              />
              {(loading || isStreaming) ? (
                <button
                  onClick={handleStop}
                  className="w-8 h-8 rounded-full bg-red-500 text-white flex items-center justify-center hover:bg-red-600 transition-colors flex-shrink-0"
                  title="停止生成"
                >
                  <Square size={12} fill="currentColor" />
                </button>
              ) : (
                <button
                  onClick={handleSend}
                  disabled={!input.trim()}
                  className="w-8 h-8 rounded-full bg-black text-white flex items-center justify-center hover:scale-105 transition-transform flex-shrink-0 disabled:opacity-50 disabled:cursor-not-allowed"
                >
                  <Sparkles size={12} />
                </button>
              )}
            </div>
          </div>
        </div>
      </motion.aside>
        )}
      </AnimatePresence>
    </div>
  )
}
