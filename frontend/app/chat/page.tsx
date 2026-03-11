'use client'

import { useState, useEffect, useRef } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { useRouter } from 'next/navigation'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'

interface Message {
  id: string
  session_id: string
  role: string
  content: string
  created_at: string
}

interface Session {
  id: string
  title: string
  created_at: string
  updated_at: string
}

function MarkdownMessage({ content }: { content: string }) {
  return (
    <div className="prose prose-invert max-w-none prose-p:my-2 prose-headings:my-3 prose-ul:my-2 prose-ol:my-2 prose-pre:my-2 prose-code:before:content-none prose-code:after:content-none">
      <ReactMarkdown remarkPlugins={[remarkGfm]}>{content}</ReactMarkdown>
    </div>
  )
}

export default function ChatPage() {
  const router = useRouter()
  const [sessions, setSessions] = useState<Session[]>([])
  const [currentSessionId, setCurrentSessionId] = useState<string | null>(null)
  const [messages, setMessages] = useState<Message[]>([])
  const [input, setInput] = useState('')
  const [loading, setLoading] = useState(false)
  const [streamingContent, setStreamingContent] = useState('')
  const [debugLog, setDebugLog] = useState<string[]>([])
  const [isStreaming, setIsStreaming] = useState(false)
  const messagesEndRef = useRef<HTMLDivElement>(null)
  const streamListenerReadyRef = useRef(false)
  const abortControllerRef = useRef<AbortController | null>(null)

  useEffect(() => {
    loadSessions()

    if (streamListenerReadyRef.current) {
      return
    }
    streamListenerReadyRef.current = true
    
    let unlistenFn: (() => void) | null = null
    
    const addLog = (msg: string) => {
      setDebugLog(prev => [...prev, `${new Date().toLocaleTimeString()}: ${msg}`])
    }

    addLog('开始设置流式事件监听...')
    
    listen<{ content: string }>('stream-chunk', (event) => {
      const snapshot = event.payload.content ?? ''
      console.log('收到流式内容，长度:', snapshot.length)
      setStreamingContent(snapshot)
      setIsStreaming(true)
    }).then((fn) => {
      unlistenFn = fn
      addLog('流式事件监听已设置成功')
    }).catch((err) => {
      addLog(`监听设置失败: ${err}`)
    })

    return () => {
      if (unlistenFn) {
        unlistenFn()
      }
      streamListenerReadyRef.current = false
    }
  }, [])

  useEffect(() => {
    if (currentSessionId) {
      loadMessages(currentSessionId)
    }
  }, [currentSessionId])

  useEffect(() => {
    scrollToBottom()
  }, [messages, streamingContent])

  const scrollToBottom = () => {
    messagesEndRef.current?.scrollIntoView({ behavior: 'smooth' })
  }

  const loadSessions = async () => {
    try {
      const sessionList = await invoke<Session[]>('list_sessions')
      setSessions(sessionList)
      if (sessionList.length > 0 && !currentSessionId) {
        setCurrentSessionId(sessionList[0].id)
      }
    } catch (error) {
      console.error('加载会话列表失败:', error)
    }
  }

  const loadMessages = async (sessionId: string) => {
    try {
      const msgs = await invoke<Message[]>('get_messages', { sessionId })
      setMessages(msgs)
    } catch (error) {
      console.error('加载消息失败:', error)
    }
  }

  const createNewSession = async () => {
    try {
      const session = await invoke<Session>('create_session', {
        title: '新对话',
      })
      setSessions([session, ...sessions])
      setCurrentSessionId(session.id)
      setMessages([])
    } catch (error) {
      console.error('创建会话失败:', error)
    }
  }

  const handleSend = async () => {
    if (!input.trim() || loading) return

    if (!currentSessionId) {
      await createNewSession()
      return
    }

    const userMessage = input
    setInput('')
    setLoading(true)
    setStreamingContent('')
    setIsStreaming(false)

    // 立即显示用户消息（乐观更新）
    const tempUserMsg: Message = {
      id: 'temp-' + Date.now(),
      session_id: currentSessionId,
      role: 'user',
      content: userMessage,
      created_at: new Date().toISOString(),
    }
    setMessages([...messages, tempUserMsg])

    try {
      const response = await invoke<string>('send_message', {
        sessionId: currentSessionId,
        content: userMessage,
      })

      setStreamingContent('')
      setIsStreaming(false)
      await loadMessages(currentSessionId)
    } catch (error) {
      console.error('发送消息失败:', error)
      alert(`发送失败: ${error}`)
      setMessages(messages)
      setStreamingContent('')
      setIsStreaming(false)
    } finally {
      setLoading(false)
    }
  }

  const handleStop = () => {
    setLoading(false)
    setIsStreaming(false)
    setStreamingContent('')
  }

  const handleKeyPress = (e: React.KeyboardEvent) => {
    if (e.key === 'Enter' && !e.shiftKey) {
      e.preventDefault()
      handleSend()
    }
  }

  return (
    <div className="flex h-screen bg-gray-50 dark:bg-gray-900">
      {/* Sidebar */}
      <div className="w-64 bg-white dark:bg-gray-800 border-r border-gray-200 dark:border-gray-700 flex flex-col">
        <div className="p-4 border-b border-gray-200 dark:border-gray-700">
          <button
            onClick={createNewSession}
            className="w-full bg-blue-600 hover:bg-blue-700 text-white font-medium py-2 px-4 rounded-lg transition-colors"
          >
            + 新对话
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-4 space-y-2">
          {sessions.map((session) => (
            <button
              key={session.id}
              onClick={() => setCurrentSessionId(session.id)}
              className={`w-full text-left p-3 rounded-lg transition-colors ${
                currentSessionId === session.id
                  ? 'bg-blue-100 dark:bg-blue-900 text-blue-900 dark:text-blue-100'
                  : 'hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-700 dark:text-gray-300'
              }`}
            >
              <div className="font-medium truncate">{session.title}</div>
              <div className="text-xs text-gray-500 dark:text-gray-400 mt-1">
                {new Date(session.updated_at).toLocaleDateString('zh-CN')}
              </div>
            </button>
          ))}
        </div>

        <div className="p-4 border-t border-gray-200 dark:border-gray-700">
          <button
            onClick={() => router.push('/todos')}
            className="w-full text-left p-3 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-700 dark:text-gray-300 transition-colors mb-2"
          >
            ✅ TODO 列表
          </button>
          <button
            onClick={() => router.push('/settings')}
            className="w-full text-left p-3 rounded-lg hover:bg-gray-100 dark:hover:bg-gray-700 text-gray-700 dark:text-gray-300 transition-colors"
          >
            ⚙️ 设置
          </button>
          
          {/* 调试日志 */}
          {debugLog.length > 0 && (
            <div className="mt-2 p-2 bg-gray-100 dark:bg-gray-700 rounded text-xs max-h-40 overflow-y-auto">
              <div className="font-bold mb-1">调试日志:</div>
              {debugLog.slice(-5).map((log, i) => (
                <div key={i} className="text-gray-600 dark:text-gray-400">{log}</div>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Main Chat Area */}
      <div className="flex-1 flex flex-col">
        {/* Messages */}
        <div className="flex-1 overflow-y-auto p-6 space-y-4">
          {messages.length === 0 && (
            <div className="text-center text-gray-500 dark:text-gray-400 mt-20">
              <p className="text-xl mb-2">👋 开始新对话</p>
              <p>在下方输入消息开始聊天</p>
            </div>
          )}

          {messages.map((message) => (
            <div
              key={message.id}
              className={`flex ${
                message.role === 'user' ? 'justify-end' : 'justify-start'
              }`}
            >
              <div
                className={`max-w-3xl rounded-lg p-4 ${
                  message.role === 'user'
                    ? 'bg-blue-600 text-white'
                    : 'bg-white dark:bg-gray-800 text-gray-900 dark:text-white border border-gray-200 dark:border-gray-700'
                }`}
              >
                {message.role === 'user' ? (
                  <div className="whitespace-pre-wrap">{message.content}</div>
                ) : (
                  <MarkdownMessage content={message.content} />
                )}
                <div
                  className={`text-xs mt-2 ${
                    message.role === 'user'
                      ? 'text-blue-100'
                      : 'text-gray-500 dark:text-gray-400'
                  }`}
                >
                  {new Date(message.created_at).toLocaleTimeString('zh-CN')}
                </div>
              </div>
            </div>
          ))}

          {/* 显示流式输出 */}
          {streamingContent && (
            <div className="flex justify-start">
              <div className="max-w-3xl bg-white dark:bg-gray-800 text-gray-900 dark:text-white border border-gray-200 dark:border-gray-700 rounded-lg p-4">
                <MarkdownMessage content={streamingContent} />
                <div className="text-xs mt-2 text-gray-500 dark:text-gray-400">
                  正在输入...
                </div>
              </div>
            </div>
          )}

          {loading && !streamingContent && (
            <div className="flex justify-start">
              <div className="bg-white dark:bg-gray-800 border border-gray-200 dark:border-gray-700 rounded-lg p-4">
                <div className="flex space-x-2">
                  <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce"></div>
                  <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.1s' }}></div>
                  <div className="w-2 h-2 bg-gray-400 rounded-full animate-bounce" style={{ animationDelay: '0.2s' }}></div>
                </div>
              </div>
            </div>
          )}

          <div ref={messagesEndRef} />
        </div>

        {/* Input Area */}
        <div className="border-t border-gray-200 dark:border-gray-700 p-4 bg-white dark:bg-gray-800">
          {/* 临时调试信息 */}
          <div className="max-w-4xl mx-auto mb-2 text-xs text-gray-500">
            调试: isStreaming={isStreaming.toString()}, loading={loading.toString()}, streamingContent长度={streamingContent.length}
          </div>
          <div className="max-w-4xl mx-auto flex gap-4">
            <textarea
              value={input}
              onChange={(e) => setInput(e.target.value)}
              onKeyPress={handleKeyPress}
              placeholder="输入消息... (Enter 发送, Shift+Enter 换行)"
              className="flex-1 px-4 py-3 border border-gray-300 dark:border-gray-600 rounded-lg focus:ring-2 focus:ring-blue-500 focus:border-transparent dark:bg-gray-700 dark:text-white resize-none"
              rows={3}
              disabled={loading}
            />
            {isStreaming ? (
              <button
                onClick={handleStop}
                className="px-8 bg-red-600 hover:bg-red-700 text-white font-medium rounded-lg transition-colors"
              >
                停止
              </button>
            ) : (
              <button
                onClick={handleSend}
                disabled={loading || !input.trim()}
                className="px-8 bg-blue-600 hover:bg-blue-700 disabled:bg-gray-400 text-white font-medium rounded-lg transition-colors"
              >
                发送
              </button>
            )}
          </div>
        </div>
      </div>
    </div>
  )
}
