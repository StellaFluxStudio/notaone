'use client'

import { useEffect, useRef, useState } from 'react'
import { v4 as uuidv4 } from 'uuid'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { Sparkles, ArrowUp, Plus, PanelRight, Square } from 'lucide-react'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import { Session, Message, ModelConfig } from '../types'

export default function AssistantWindow() {
  const [messages, setMessages] = useState<Message[]>([])
  const [inputText, setInputText] = useState('')
  const [isStreaming, setIsStreaming] = useState(false)
  const [streamingContent, setStreamingContent] = useState('')
  const [streamingReasoning, setStreamingReasoning] = useState('')
  const [activeSession, setActiveSession] = useState<Session | null>(null)
  const [modelLabel, setModelLabel] = useState('System')
  const messagesEndRef = useRef<HTMLDivElement>(null)
  const inputRef = useRef<HTMLTextAreaElement>(null)

  useEffect(() => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }, [messages, streamingContent, streamingReasoning])

  useEffect(() => {
    fetchActiveModel()
    
    const unlistenFocus = listen('assistant-focus-input', () => {
      setTimeout(() => {
        inputRef.current?.focus()
      }, 50)
    })

    const unlistenToken = listen<string>('chat-stream-token', (event) => {
      setStreamingContent((prev) => prev + event.payload)
    })

    const unlistenReasoningToken = listen<string>('chat-stream-reasoning-token', (event) => {
      setStreamingReasoning((prev) => prev + event.payload)
    })

    const unlistenError = listen<string>('chat-stream-error', (event) => {
      setIsStreaming(false)
      setStreamingContent('')
      setStreamingReasoning('')
      console.error('Chat stream error:', event.payload)
    })

    const unlistenDone = listen('chat-stream-done', () => {
      setIsStreaming(false)
      setMessages((prev) => {
        let content = ''
        let reasoning = ''
        setStreamingContent((c) => { content = c; return c })
        setStreamingReasoning((r) => { reasoning = r; return r })
        
        if (!content && !reasoning) return prev

        const newMessage: Message = {
          id: uuidv4(),
          session_id: activeSession?.id || '',
          role: 'assistant',
          content,
          reasoning_content: reasoning ? reasoning : undefined,
          created_at: new Date().toISOString()
        }
        
        setStreamingContent('')
        setStreamingReasoning('')
        return [...prev, newMessage]
      })
    })

    return () => {
      unlistenFocus.then(f => f())
      unlistenToken.then(f => f())
      unlistenReasoningToken.then(f => f())
      unlistenError.then(f => f())
      unlistenDone.then(f => f())
    }
  }, [activeSession])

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

  const handleSend = async () => {
    if (!inputText.trim() || isStreaming) return

    let targetSessionId = activeSession?.id
    if (!targetSessionId) {
      try {
        const id: string = await invoke('create_chat_session', { title: 'Assistant Chat' })
        targetSessionId = id
        setActiveSession({ id, title: 'Assistant Chat', created_at: new Date().toISOString(), updated_at: new Date().toISOString() })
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
      await invoke('send_chat_message', { sessionId: targetSessionId, content: newMessage.content })
    } catch (error) {
      console.error('Failed to send message:', error)
      setIsStreaming(false)
    }
  }

  const handleKeyDown = (e: React.KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      handleSend()
    }
  }

  return (
    <div className="flex flex-col h-screen w-full bg-black/60 overflow-hidden text-[#F5F5F7] font-sans antialiased selection:bg-white/30 rounded-[32px] border border-white/10 shadow-[0_0_0_1px_rgba(255,255,255,0.05)]" style={{ WebkitAppRegion: 'drag' } as any}>
      {/* Header */}
      <header className="h-14 px-5 flex justify-between items-center z-20 flex-shrink-0 bg-black/20 backdrop-blur-xl border-b border-white/10 shadow-[0_1px_2px_rgba(0,0,0,0.2)] rounded-t-[32px]">
        <div className="flex items-center gap-2">
          <button 
            className="w-7 h-7 flex justify-center items-center rounded-full bg-white/10 text-[#A1A1A6] hover:text-white hover:bg-white/20 border border-white/5 shadow-sm transition-all duration-200 no-drag"
            style={{ WebkitAppRegion: 'no-drag' } as any}
            onClick={() => setMessages([])}
          >
            <Plus size={15} />
          </button>
        </div>
        <div className="flex items-center gap-2">
          <span className="text-[10px] font-semibold tracking-widest uppercase text-[#A1A1A6] bg-black/40 px-3 py-1.5 rounded-full border border-white/10 shadow-sm">
            {modelLabel || 'System'}
          </span>
          <button 
            className="w-7 h-7 flex justify-center items-center rounded-full bg-white/10 text-[#A1A1A6] hover:text-white hover:bg-white/20 border border-white/5 shadow-sm transition-all duration-200 no-drag"
            style={{ WebkitAppRegion: 'no-drag' } as any}
          >
            <PanelRight size={15} />
          </button>
        </div>
      </header>

      {/* Chat Area */}
      <div className="flex-1 overflow-y-auto px-4 py-4 space-y-6 scroll-smooth no-drag" style={{ WebkitAppRegion: 'no-drag' } as any}>
        {messages.map((msg, i) => (
          <div key={msg.id || i} className="flex flex-col gap-2">
            {msg.role === 'user' ? (
              <div className="self-end max-w-[85%] bg-[#2C2C2E] border border-white/10 rounded-2xl rounded-tr-sm px-4 py-3 text-[14px] leading-relaxed text-white font-medium shadow-sm">
                {msg.content}
              </div>
            ) : msg.role === 'assistant' ? (
              <div className="flex flex-col gap-2 max-w-[95%]">
                {msg.reasoning_content && (
                  <div className="border border-dashed border-white/20 bg-white/5 rounded-2xl p-3">
                    <div className="text-[10px] uppercase tracking-wider text-[#A1A1A6] mb-1">Reasoning</div>
                    <div className="text-[12px] leading-relaxed text-[#86868B] whitespace-pre-wrap">{msg.reasoning_content}</div>
                  </div>
                )}
                <div className="flex gap-3">
                  <div className="w-6 h-6 rounded-full bg-white flex-shrink-0 flex items-center justify-center text-black mt-1 shadow-md">
                    <Sparkles size={10} />
                  </div>
                  <div className="text-[14px] leading-relaxed text-[#F5F5F7] min-w-0">
                    <div className="prose prose-sm prose-invert max-w-none prose-p:my-1 prose-headings:my-2 prose-ul:my-1 prose-ol:my-1 prose-pre:bg-black/50 prose-pre:border prose-pre:border-white/10 prose-code:text-white/90">
                      <ReactMarkdown remarkPlugins={[remarkGfm]}>{msg.content}</ReactMarkdown>
                    </div>
                  </div>
                </div>
              </div>
            ) : msg.role === 'reasoning' ? (
              <div className="max-w-[90%] border border-dashed border-white/20 bg-white/5 rounded-2xl p-3">
                <div className="text-[10px] uppercase tracking-wider text-[#A1A1A6] mb-1">Reasoning</div>
                <div className="text-[12px] leading-relaxed text-[#86868B] whitespace-pre-wrap">{msg.content}</div>
              </div>
            ) : msg.role === 'tool_call' || msg.role === 'meta_skill' ? (
              <div className="max-w-[90%] text-[11px] text-[#A1A1A6] bg-white/5 rounded-xl px-3 py-2 border border-white/10 font-mono">
                {msg.content}
              </div>
            ) : null}
          </div>
        ))}

        {/* Streaming States */}
        {isStreaming && !streamingContent && !streamingReasoning && (
          <div className="flex gap-3 max-w-[90%]">
            <div className="w-6 h-6 rounded-full bg-white flex-shrink-0 flex items-center justify-center text-black mt-1 shadow-md">
              <Sparkles size={10} />
            </div>
            <div className="flex space-x-1 items-center h-6">
              <div className="w-1.5 h-1.5 bg-[#A1A1A6] rounded-full animate-bounce" />
              <div className="w-1.5 h-1.5 bg-[#A1A1A6] rounded-full animate-bounce" style={{ animationDelay: '0.1s' }} />
              <div className="w-1.5 h-1.5 bg-[#A1A1A6] rounded-full animate-bounce" style={{ animationDelay: '0.2s' }} />
            </div>
          </div>
        )}
        
        {streamingReasoning && (
          <div className="max-w-[90%] border border-dashed border-white/20 bg-white/5 rounded-2xl p-3">
            <div className="text-[10px] uppercase tracking-wider text-[#A1A1A6] mb-1">Reasoning</div>
            <div className="text-[12px] leading-relaxed text-[#86868B] whitespace-pre-wrap">
              {streamingReasoning}
              <span className="inline-block w-1 h-3 bg-[#A1A1A6] ml-1 animate-pulse" />
            </div>
          </div>
        )}
        
        {streamingContent && (
          <div className="flex gap-3 max-w-[95%]">
            <div className="w-6 h-6 rounded-full bg-white flex-shrink-0 flex items-center justify-center text-black mt-1 shadow-md">
              <Sparkles size={10} />
            </div>
            <div className="text-[14px] leading-relaxed text-[#F5F5F7] min-w-0">
              <div className="prose prose-sm prose-invert max-w-none prose-p:my-1 prose-headings:my-2 prose-ul:my-1 prose-ol:my-1 prose-pre:bg-black/50 prose-pre:border prose-pre:border-white/10 prose-code:text-white/90">
                <ReactMarkdown remarkPlugins={[remarkGfm]}>{streamingContent}</ReactMarkdown>
                <span className="inline-block w-1 h-3 bg-white ml-1 animate-pulse" />
              </div>
            </div>
          </div>
        )}
        
        <div ref={messagesEndRef} className="h-2" />
      </div>

      {/* Input Area */}
      <div className="p-5 pt-2 pb-6 flex-shrink-0 drag-region bg-transparent rounded-b-[32px]">
        <div 
          className="w-full bg-[#1C1C1E]/70 backdrop-blur-3xl border border-white/10 rounded-[28px] px-4 py-2.5 shadow-[0_8px_32px_rgba(0,0,0,0.5)] flex items-end gap-2 focus-within:bg-[#2C2C2E]/90 focus-within:border-white/20 focus-within:shadow-[0_12px_48px_rgba(0,0,0,0.7)] transition-all duration-300 no-drag"
          style={{ WebkitAppRegion: 'no-drag' } as any}
        >
          <textarea
            ref={inputRef}
            value={inputText}
            onChange={(e) => setInputText(e.target.value)}
            onKeyDown={handleKeyDown}
            placeholder="Ask Stella..."
            rows={1}
            style={{ minHeight: '24px', maxHeight: '120px' }}
            className="w-full bg-transparent resize-none outline-none py-1 text-[13px] leading-relaxed text-white placeholder-[#A1A1A6] font-medium"
          />
          {isStreaming ? (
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
              className="w-8 h-8 rounded-full bg-white text-black flex items-center justify-center hover:scale-105 transition-transform flex-shrink-0 disabled:opacity-30 disabled:cursor-not-allowed mb-0.5"
            >
              <ArrowUp size={16} strokeWidth={2.5} />
            </button>
          )}
        </div>
      </div>
    </div>
  )
}
