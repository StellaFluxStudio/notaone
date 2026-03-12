'use client'

import React, { useCallback, useEffect, useRef, useState } from 'react'
import { motion } from 'framer-motion'
import { Box, Command, LayoutGrid, Settings, Sparkles, Wrench } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'

import { Message, Session, AppView } from './types'
import { NavItem } from './components/ui/NavItem'
import { AIResponse, UserMessage } from './components/ui/ChatBubbles'
import { HomePanel } from './components/HomePanel'
import { TodosPanel } from './components/TodosPanel'
import { SkillsPanel } from './components/SkillsPanel'
import { SettingsPanel } from './components/SettingsPanel'

export default function AppLayout() {
  const [activeView, setActiveView] = useState<AppView>('home')
  const [mounted, setMounted] = useState(false)
  const [currentSessionId, setCurrentSessionId] = useState<string | null>(null)
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [loading, setLoading] = useState(false)
  const [streamingContent, setStreamingContent] = useState('')
  const [isStreaming, setIsStreaming] = useState(false)
  const messagesEndRef = useRef<HTMLDivElement>(null)
  const streamListenerReadyRef = useRef(false)

  useEffect(() => {
    setMounted(true)
    initSession()

    if (streamListenerReadyRef.current) return
    streamListenerReadyRef.current = true

    listen<{ content: string }>('stream-chunk', event => {
      setStreamingContent(event.payload.content ?? '')
      setIsStreaming(true)
    })
  }, [])

  useEffect(() => {
    if (currentSessionId) loadMessages(currentSessionId)
  }, [currentSessionId])

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }, [messages, streamingContent])

  const initSession = async () => {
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
  }

  const loadMessages = async (sessionId: string) => {
    try {
      const msgs = await invoke<Message[]>('get_messages', { sessionId })
      setMessages(msgs)
    } catch (error) {
      console.error('Load messages failed:', error)
    }
  }

  const handleSend = async () => {
    if (!input.trim() || loading || !currentSessionId) return

    const userMessage = input
    setInput('')
    setLoading(true)
    setStreamingContent('')
    setIsStreaming(false)

    // Optimistic user bubble
    setMessages(prev => [...prev, {
      id: 'temp-' + Date.now(),
      session_id: currentSessionId,
      role: 'user',
      content: userMessage,
      created_at: new Date().toISOString(),
    }])

    try {
      await invoke<string>('send_message', { sessionId: currentSessionId, content: userMessage })
    } catch (error) {
      // Show error inline in the chat
      setMessages(prev => [...prev, {
        id: 'err-' + Date.now(),
        session_id: currentSessionId,
        role: 'assistant',
        content: `**错误**: ${error}`,
        created_at: new Date().toISOString(),
      }])
    } finally {
      setStreamingContent('')
      setIsStreaming(false)
      setLoading(false)
      await loadMessages(currentSessionId)
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      handleSend()
    }
  }

  if (!mounted) return null

  return (
    <div className="h-screen w-screen flex bg-[#F5F5F7] text-[#1D1D1F] font-sans overflow-hidden relative">
      <div className="noise-overlay" />
      <div className="absolute top-0 right-0 w-[40vw] h-[40vh] bg-white opacity-50 blur-[100px] pointer-events-none" />

      {/* Left nav */}
      <nav className="w-[80px] h-full flex flex-col items-center py-10 border-r border-[#E8E8ED] bg-[#F5F5F7]/80 backdrop-blur-md z-10">
        <div className="w-12 h-12 rounded-2xl bg-black flex items-center justify-center text-white mb-12 shadow-lg">
          <Command size={22} className="stroke-2" />
        </div>
        <div className="flex flex-col gap-8 w-full items-center flex-1">
          <NavItem active={activeView === 'home'}     icon={<LayoutGrid size={22} />} onClick={() => setActiveView('home')} />
          <NavItem active={activeView === 'skills'}   icon={<Wrench size={22} />}     onClick={() => setActiveView('skills')} />
          <NavItem active={activeView === 'todos'}    icon={<Box size={22} />}         onClick={() => setActiveView('todos')} />
          <NavItem active={activeView === 'settings'} icon={<Settings size={22} />}   onClick={() => setActiveView('settings')} />
        </div>
      </nav>

      {/* Main content area */}
      <main className="flex-1 h-full overflow-y-auto z-10 px-8 py-10 md:px-16 scrollbar-hide relative">
        <motion.div
          key={activeView}
          initial={{ opacity: 0, y: 10 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.35, ease: [0.16, 1, 0.3, 1] }}
        >
          {activeView === 'home'     && <HomePanel onOpenTodos={() => setActiveView('todos')} />}
          {activeView === 'todos'    && <TodosPanel />}
          {activeView === 'skills'   && <SkillsPanel />}
          {activeView === 'settings' && <SettingsPanel />}
        </motion.div>
      </main>

      {/* Right: persistent Stella chat panel */}
      <motion.aside
        initial={{ x: 100, opacity: 0 }}
        animate={{ x: 0, opacity: 1 }}
        transition={{ duration: 1, delay: 0.2, ease: [0.16, 1, 0.3, 1] }}
        className="w-[380px] p-6 z-20"
      >
        <div className="apple-glass w-full h-full rounded-[2rem] flex flex-col overflow-hidden">
          {/* Header */}
          <div className="px-6 py-6 pb-4 border-b border-black/5 flex items-center gap-3">
            <div className="w-8 h-8 rounded-full bg-black text-white flex items-center justify-center">
              <Sparkles size={14} />
            </div>
            <div className="flex flex-col">
              <span className="font-medium text-sm leading-none">Stella Assistant</span>
              <span className="text-[#86868B] text-[10px] uppercase font-bold tracking-wider mt-1">
                {isStreaming ? 'TYPING...' : 'AVAILABLE'}
              </span>
            </div>
          </div>

          {/* Messages */}
          <div className="flex-1 p-6 overflow-y-auto flex flex-col gap-4">
            {messages.length === 0 && (
              <div className="text-center text-[#86868B] text-sm mt-8">
                和 Stella 说话，直接管理你的任务
              </div>
            )}
            {messages.map(msg =>
              msg.role === 'user'
                ? <UserMessage key={msg.id} text={msg.content} />
                : <AIResponse key={msg.id} text={msg.content} />
            )}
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
              <input
                type="text"
                value={input}
                onChange={e => setInput(e.target.value)}
                onKeyDown={handleKeyDown}
                placeholder="Ask Stella..."
                disabled={loading}
                className="w-full bg-transparent outline-none text-sm placeholder-[#86868B]"
              />
              <button
                onClick={handleSend}
                disabled={loading || !input.trim()}
                className="w-8 h-8 rounded-full bg-black text-white flex items-center justify-center hover:scale-105 transition-transform flex-shrink-0 disabled:opacity-50 disabled:cursor-not-allowed"
              >
                <Sparkles size={12} />
              </button>
            </div>
          </div>
        </div>
      </motion.aside>
    </div>
  )
}
