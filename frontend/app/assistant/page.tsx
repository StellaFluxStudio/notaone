'use client'

import { useEffect, useRef, useState } from 'react'
import { v4 as uuidv4 } from 'uuid'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { Sparkles, ArrowUp, Plus, PanelRight, Square, Search, MessageSquare } from 'lucide-react'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import rehypeRaw from 'rehype-raw'
import { Session, Message, ModelConfig, NoteSearchResult } from '../types'

type Mode = 'chat' | 'search'

function AssistantToolCallMessage({ text }: { text: string }) {
  const toolName = text.match(/Tool call:\s*([^\n]+)/)?.[1] ?? text

  return (
    <div className="max-w-[90%] border border-white/10 bg-white/[0.06] rounded-[18px] px-4 py-3">
      <div className="text-[10px] uppercase tracking-wider text-[#86868B] mb-1">Tool Call</div>
      <div className="text-[12px] leading-relaxed text-[#F5F5F7] font-mono">{toolName}</div>
    </div>
  )
}

function AssistantMetaMessage({ text }: { text: string }) {
  return (
    <div className="max-w-[90%] text-[11px] text-[#A1A1A6] border border-white/10 bg-white/[0.04] rounded-[16px] px-3 py-2">
      {text}
    </div>
  )
}

export default function AssistantWindow() {
  const INACTIVITY_MS = 30 * 60 * 1000
  const [messages, setMessages] = useState<Message[]>([])
  const [inputText, setInputText] = useState('')
  const [isStreaming, setIsStreaming] = useState(false)
  const [streamingContent, setStreamingContent] = useState('')
  const [streamingReasoning, setStreamingReasoning] = useState('')
  const [activeSession, setActiveSession] = useState<Session | null>(null)
  const [modelLabel, setModelLabel] = useState('System')
  const [mode, setMode] = useState<Mode>('chat')
  const [searchResults, setSearchResults] = useState<NoteSearchResult[]>([])
  const [isSearching, setIsSearching] = useState(false)
  const [requiresNewSession, setRequiresNewSession] = useState(false)
  const messagesEndRef = useRef<HTMLDivElement>(null)
  const inputRef = useRef<HTMLTextAreaElement>(null)
  const activeSessionIdRef = useRef<string | null>(null)
  const inactivityTimerRef = useRef<number | null>(null)

  const resetInactivityTimer = () => {
    if (inactivityTimerRef.current) {
      window.clearTimeout(inactivityTimerRef.current)
    }
    inactivityTimerRef.current = window.setTimeout(() => {
      setMessages([])
      setStreamingContent('')
      setStreamingReasoning('')
      setIsStreaming(false)
      setRequiresNewSession(true)
    }, INACTIVITY_MS)
  }
  // Sync activeSession.id to ref
  useEffect(() => {
    activeSessionIdRef.current = activeSession?.id || null
  }, [activeSession?.id])

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }, [messages, streamingContent, streamingReasoning])

  // Initial load
  useEffect(() => {
    resetInactivityTimer()
    invoke<Session[]>('list_assistant_sessions').then(sessions => {
      if (sessions && sessions.length > 0) {
        setActiveSession(sessions[0])
      }
    }).catch(console.error)
  }, [])

  useEffect(() => {
    fetchActiveModel()
    
    if (activeSession?.id) {
      fetchMessages(activeSession.id)
      setRequiresNewSession(false)
      resetInactivityTimer()
    } else {
      setMessages([])
    }
  }, [activeSession?.id])

  // Register event listeners only once
  useEffect(() => {
    let unlistenFocus: null | (() => void) = null
    let unlistenToken: null | (() => void) = null
    let unlistenReasoningToken: null | (() => void) = null
    let unlistenMessageAdded: null | (() => void) = null

    listen('assistant-focus-input', () => {
      setTimeout(() => {
        inputRef.current?.focus()
      }, 50)
    }).then(fn => {
      unlistenFocus = fn
    })

    listen<{content: string; session_id: string}>('stream-chunk', (event) => {
      if (activeSessionIdRef.current === event.payload.session_id) {
        setStreamingContent(event.payload.content)
        resetInactivityTimer()
      }
    }).then(fn => {
      unlistenToken = fn
    })

    listen<{content: string; session_id: string}>('stream-reasoning', (event) => {
      if (activeSessionIdRef.current === event.payload.session_id) {
        setStreamingReasoning(event.payload.content)
        resetInactivityTimer()
      }
    }).then(fn => {
      unlistenReasoningToken = fn
    })

    listen<{session_id: string}>('message-added', (event) => {
      if (activeSessionIdRef.current === event.payload.session_id) {
        fetchMessages(event.payload.session_id)
        resetInactivityTimer()
      }
    }).then(fn => {
      unlistenMessageAdded = fn
    })

    return () => {
      if (unlistenFocus) unlistenFocus()
      if (unlistenToken) unlistenToken()
      if (unlistenReasoningToken) unlistenReasoningToken()
      if (unlistenMessageAdded) unlistenMessageAdded()
      if (inactivityTimerRef.current) window.clearTimeout(inactivityTimerRef.current)
    }
  }, [])

  const fetchMessages = async (sessionId: string) => {
    try {
      const msgs: Message[] = await invoke('get_messages', { sessionId })
      setMessages(msgs)
    } catch (e) {
      console.error('Failed to fetch messages', e)
    }
  }

  const fetchActiveModel = async () => {
    try {
      const config: ModelConfig = await invoke('get_active_model_config')
      if (config) {
        setModelLabel(config.model || 'System')
      }
    } catch (e) {
      console.error('Failed to get active model config', e)
    }
  }

  const performSearch = async (query: string) => {
    if (!query.trim()) {
      setSearchResults([])
      return
    }

    setIsSearching(true)
    try {
      const results: NoteSearchResult[] = await invoke('search_notes', { query, limit: 10 })
      setSearchResults(results)
    } catch (e) {
      console.error('Search failed:', e)
      setSearchResults([])
    } finally {
      setIsSearching(false)
    }
  }

  const toggleMode = () => {
    const newMode = mode === 'chat' ? 'search' : 'chat'
    setMode(newMode)
    if (newMode === 'search') {
      setSearchResults([])
      setInputText('')
    }
  }

  // 实时搜索（debounce）
  useEffect(() => {
    if (mode !== 'search' || !inputText.trim()) {
      setSearchResults([])
      return
    }

    const timer = setTimeout(() => {
      performSearch(inputText)
    }, 300)

    return () => clearTimeout(timer)
  }, [inputText, mode])

  const handleSend = async () => {
    if (!inputText.trim() || isStreaming) return

    resetInactivityTimer()

    let targetSessionId = activeSession?.id
    if (!targetSessionId || requiresNewSession) {
      try {
        const session: Session = await invoke('create_assistant_session', { 
          title: `Assistant ${new Date().toLocaleString('zh-CN')}` 
        })
        targetSessionId = session.id
        setActiveSession(session)
        setRequiresNewSession(false)
      } catch (e) {
        console.error('Failed to create session:', e)
        return
      }
    }

    const newMessage: Message = {
      id: uuidv4(),
      session_id: targetSessionId,
      role: 'user',
      content: inputText.trim(),
      created_at: new Date().toISOString()
    }

    setMessages(prev => [...prev, newMessage])
    setInputText('')
    setIsStreaming(true)
    setStreamingContent('')
    setStreamingReasoning('')

    try {
      await invoke('send_message', { sessionId: targetSessionId, content: newMessage.content })
    } catch (error) {
      console.error('Failed to send message:', error)
    } finally {
      await fetchMessages(targetSessionId)
      setIsStreaming(false)
      setStreamingContent('')
      setStreamingReasoning('')
      resetInactivityTimer()
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    const nativeEvent = e.nativeEvent as KeyboardEvent & { isComposing?: boolean; keyCode?: number }
    if (nativeEvent.isComposing || nativeEvent.keyCode === 229) {
      return
    }

    // Tab 键切换模式
    if (e.key === 'Tab') {
      e.preventDefault()
      toggleMode()
      return
    }
    
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      resetInactivityTimer()
      if (mode === 'chat') {
        handleSend()
      }
      // 在搜索模式下，回车不做任何事（实时搜索已经在 useEffect 中处理）
    }
  }

  const handleHeaderMouseDown = async (e: React.MouseEvent<HTMLElement>) => {
    if (e.button !== 0) return

    const target = e.target as HTMLElement
    if (target.closest('button, textarea, input, select, a, [role="button"]')) {
      return
    }

    try {
      await getCurrentWindow().startDragging()
    } catch (err) {
      console.error('Failed to drag assistant window:', err)
    }
  }

  return (
    <div 
      className="flex flex-col h-screen w-full bg-black/60 overflow-hidden text-[#F5F5F7] font-sans antialiased selection:bg-white/30 rounded-[32px] border border-white/10 shadow-[0_0_0_1px_rgba(255,255,255,0.05)]"
    >
      {/* Header */}
      <header 
        data-tauri-drag-region
        className="h-16 px-6 flex items-center justify-between z-20 flex-shrink-0 relative group select-none cursor-grab active:cursor-grabbing"
        onMouseDown={handleHeaderMouseDown}
      >
        <div 
          data-tauri-drag-region
          className="absolute inset-0 bg-gradient-to-b from-black/40 via-black/10 to-transparent rounded-t-[32px]"
          onMouseDown={handleHeaderMouseDown}
        />
        
        <div className="flex items-center gap-2 z-10 mt-2 relative">
          {mode === 'chat' && (
            <button 
              className="w-8 h-8 flex justify-center items-center rounded-full text-[#86868B] hover:text-white hover:bg-white/10 transition-colors duration-200"
              onClick={() => {
                setMessages([])
                setActiveSession(null)
                setStreamingContent('')
                setStreamingReasoning('')
                setIsStreaming(false)
              }}
            >
              <Plus size={16} />
            </button>
          )}
        </div>
        <div className="flex items-center gap-3 z-10 mt-2 relative">
          <button
            onClick={toggleMode}
            className={`flex items-center gap-2 px-3.5 py-1.5 rounded-full text-[11px] font-medium tracking-wider uppercase transition-all duration-200 ${
              mode === 'search' 
                ? 'bg-white/20 text-white' 
                : 'bg-white/5 text-[#86868B] hover:bg-white/10 hover:text-white'
            }`}
            title="按 Tab 切换模式"
          >
            {mode === 'chat' ? <MessageSquare size={12} /> : <Search size={12} />}
            {mode === 'chat' ? 'Chat' : 'Search'}
          </button>
          {mode === 'chat' && (
            <span className="text-[11px] font-medium tracking-wider uppercase text-[#86868B] bg-white/5 px-3.5 py-1.5 rounded-full pointer-events-none">
              {modelLabel || 'System'}
            </span>
          )}
        </div>
      </header>

      {/* Content Area */}
      <div className="flex-1 overflow-y-auto px-6 py-2 space-y-7 scroll-smooth relative z-10">
        {mode === 'chat' ? (
          <>
            {messages.length === 0 && (
              <div className="text-center text-[#86868B] text-sm mt-16">
                {requiresNewSession
                  ? '已空闲 30 分钟，聊天页面已自动清空。继续输入会自动创建新会话。'
                  : '和 Stella 说话，直接管理你的任务'}
              </div>
            )}
            {messages.map((msg, i) => (
          <div key={msg.id || i} className="flex flex-col gap-2">
            {msg.role === 'user' ? (
              <div className="self-end max-w-full bg-[#3A3A3C] rounded-[20px] rounded-tr-[6px] px-5 py-3.5 text-[14.5px] leading-[1.6] text-[#F5F5F7]">
                {msg.content}
              </div>
            ) : msg.role === 'assistant' ? (
              <div className="flex flex-col gap-3 w-full">
                {msg.reasoning_content && (
                  <div className="bg-white/[0.04] rounded-[20px] p-5">
                    <div className="text-[11px] font-medium uppercase tracking-widest text-[#86868B] mb-3 flex items-center gap-2">
                      <Sparkles size={12} className="opacity-50" />
                      Reasoning
                    </div>
                    <div className="text-[13.5px] leading-relaxed text-[#A1A1A6] whitespace-pre-wrap">{msg.reasoning_content}</div>
                  </div>
                )}
                <div className="text-[14.5px] leading-[1.65] text-[#F5F5F7] min-w-0 pt-1.5 flex-1">
                  <div className="prose prose-sm prose-invert max-w-none prose-p:mb-4 last:prose-p:mb-0 prose-headings:my-3 prose-ul:my-2 prose-ol:my-2 prose-pre:bg-[#1C1C1E] prose-pre:border-none prose-code:text-[#E5E5EA]">
                    <ReactMarkdown remarkPlugins={[remarkGfm]}>{msg.content}</ReactMarkdown>
                  </div>
                </div>
              </div>
            ) : msg.role === 'reasoning' ? (
              <div className="bg-white/[0.04] rounded-[20px] p-5 w-full">
                <div className="text-[11px] font-medium uppercase tracking-widest text-[#86868B] mb-2 flex items-center gap-2">
                  <Sparkles size={12} className="opacity-50" />
                  Reasoning
                </div>
                <div className="text-[13.5px] leading-relaxed text-[#A1A1A6] whitespace-pre-wrap">{msg.content}</div>
              </div>
            ) : msg.role === 'tool_call' ? (
              <AssistantToolCallMessage text={msg.content} />
            ) : msg.role === 'tool_result' ? null
              : msg.role === 'meta_skill' ? (
                <AssistantMetaMessage text={msg.content} />
              ) : (
                <AssistantMetaMessage text={`${msg.role}: ${msg.content}`} />
              )}
          </div>
        ))}

        {/* Streaming States */}
        {isStreaming && !streamingContent && !streamingReasoning && (
          <div className="flex gap-4 items-center mt-2">
            <div className="w-8 h-8 rounded-full bg-white/10 flex-shrink-0 flex items-center justify-center text-white">
              <Sparkles size={14} />
            </div>
            <div className="flex space-x-1.5 items-center">
              <div className="w-1.5 h-1.5 bg-[#86868B] rounded-full animate-bounce" />
              <div className="w-1.5 h-1.5 bg-[#86868B] rounded-full animate-bounce" style={{ animationDelay: '0.1s' }} />
              <div className="w-1.5 h-1.5 bg-[#86868B] rounded-full animate-bounce" style={{ animationDelay: '0.2s' }} />
            </div>
          </div>
        )}
        
        {streamingReasoning && (
          <div className="bg-white/[0.04] rounded-[20px] p-5 w-full">
            <div className="text-[11px] font-medium uppercase tracking-widest text-[#86868B] mb-3 flex items-center gap-2">
              <Sparkles size={12} className="opacity-50" />
              Reasoning
            </div>
            <div className="text-[13.5px] leading-relaxed text-[#A1A1A6] whitespace-pre-wrap">
              {streamingReasoning}
              <span className="inline-block w-1.5 h-3.5 bg-[#86868B] ml-1.5 -mb-0.5 animate-pulse" />
            </div>
          </div>
        )}
        
        {streamingContent && (
          <div className="text-[14.5px] leading-[1.65] text-[#F5F5F7] min-w-0 pt-1.5 flex-1 w-full">
            <div className="prose prose-sm prose-invert max-w-none prose-p:mb-4 last:prose-p:mb-0 prose-headings:my-3 prose-ul:my-2 prose-ol:my-2 prose-pre:bg-[#1C1C1E] prose-pre:border-none prose-code:text-[#E5E5EA]">
              <ReactMarkdown remarkPlugins={[remarkGfm]}>{streamingContent}</ReactMarkdown>
              <span className="inline-block w-1.5 h-3.5 bg-white ml-1.5 -mb-0.5 animate-pulse" />
            </div>
          </div>
        )}
          </>
        ) : (
          /* Search Results */
          <div className="space-y-3">
            {isSearching && (
              <div className="flex items-center gap-2 text-[#86868B] text-sm">
                <div className="w-4 h-4 border-2 border-[#86868B]/30 border-t-[#86868B] rounded-full animate-spin" />
                搜索中...
              </div>
            )}
            
            {!isSearching && searchResults.length === 0 && inputText.trim() && (
              <div className="text-center py-12 text-[#86868B] text-sm">
                <Search size={32} className="mx-auto mb-3 opacity-30" />
                未找到匹配的笔记
              </div>
            )}

            {!inputText.trim() && (
              <div className="text-center py-12 text-[#86868B] text-sm">
                <Search size={32} className="mx-auto mb-3 opacity-30" />
                输入关键词搜索知识库
              </div>
            )}

            {searchResults.map((result) => (
              <div
                key={result.note.id}
                className="bg-white/[0.06] hover:bg-white/[0.1] rounded-[20px] p-4 cursor-pointer transition-colors"
              >
                <h3 className="text-[15px] font-medium text-white mb-2">{result.note.title}</h3>
                <div className="text-[13px] text-[#A1A1A6] leading-relaxed mb-3 prose prose-sm prose-invert max-w-none prose-p:mb-2 prose-headings:my-2 prose-ul:my-1 prose-ol:my-1 prose-pre:bg-[#1C1C1E] prose-pre:border-none prose-code:text-[#E5E5EA] [&_mark]:bg-yellow-200 [&_mark]:text-black [&_mark]:px-1 [&_mark]:rounded">
                  <ReactMarkdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeRaw]}>{result.snippet}</ReactMarkdown>
                </div>
                <div className="flex items-center gap-2 text-[11px] text-[#86868B]">
                  {result.note.tags && result.note.tags.map((tag, idx) => (
                    <span key={idx} className="px-2 py-0.5 bg-white/5 rounded">#{tag}</span>
                  ))}
                  <span className="ml-auto">权重: {result.weight.toFixed(2)}</span>
                </div>
              </div>
            ))}
          </div>
        )}
        
        <div ref={messagesEndRef} className="h-6" />
      </div>

      {/* Input Area */}
      <div 
        className="p-6 pt-0 pb-6 flex-shrink-0 drag-region bg-transparent rounded-b-[32px] relative z-20"
      >
        <div 
          className="w-full bg-white/[0.06] backdrop-blur-3xl rounded-[28px] px-4 py-2 flex items-end gap-3 focus-within:bg-white/[0.1] transition-colors duration-300 relative cursor-default"
        >
          <textarea
            ref={inputRef}
            value={inputText}
            onChange={(e) => setInputText(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder={mode === 'chat' ? 'Ask Stella...' : '搜索知识库...'}
            rows={1}
            style={{ minHeight: '26px', maxHeight: '140px' }}
            className="w-full bg-transparent resize-none outline-none py-1.5 text-[14.5px] leading-[1.6] text-white placeholder-[#86868B] font-normal overflow-hidden"
            onInput={(e) => {
              const target = e.target as HTMLTextAreaElement
              target.style.height = 'auto'
              target.style.height = `${Math.min(target.scrollHeight, 140)}px`
            }}
          />
          {mode === 'chat' && (
            isStreaming ? (
              <button
                onClick={() => { /* stub stop */ }}
                className="w-8 h-8 rounded-full bg-white/10 text-[#FF453A] flex items-center justify-center hover:bg-[#FF453A] hover:text-white transition-colors flex-shrink-0 mb-0.5"
              >
                <Square size={12} fill="currentColor" />
              </button>
            ) : (
              <button
                onClick={handleSend}
                disabled={!inputText.trim()}
                className="w-8 h-8 rounded-full bg-white text-black flex items-center justify-center hover:scale-105 transition-transform flex-shrink-0 disabled:opacity-20 disabled:scale-100 disabled:cursor-not-allowed mb-0.5"
              >
                <ArrowUp size={16} strokeWidth={2.5} />
              </button>
            )
          )}
        </div>
      </div>
    </div>
  )
}
