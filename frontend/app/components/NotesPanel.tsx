import { useCallback, useEffect, useState } from 'react'
import { createPortal } from 'react-dom'
import { FolderOpen, FileText, Tag, Clock, TrendingUp, ChevronRight, ChevronDown, X, Search, Trash2, RefreshCw } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { ask } from '@tauri-apps/plugin-dialog'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'
import rehypeRaw from 'rehype-raw'
import { Note, Folder, NoteSearchResult } from '../types'

type NoteDetail = {
  note: Note
  content: string
}

export function NotesPanel({ onDataReady }: { onDataReady?: (data: unknown) => void }) {
  const [folders, setFolders] = useState<Folder[]>([])
  const [notes, setNotes] = useState<Note[]>([])
  const [selectedFolder, setSelectedFolder] = useState<string | null>(null)
  const [expandedFolders, setExpandedFolders] = useState<Set<string>>(new Set())
  const [selectedNoteId, setSelectedNoteId] = useState<string | null>(null)
  const [selectedNote, setSelectedNote] = useState<NoteDetail | null>(null)
  const [detailLoading, setDetailLoading] = useState(false)
  const [searchQuery, setSearchQuery] = useState('')
  const [searchResults, setSearchResults] = useState<NoteSearchResult[]>([])
  const [isSearching, setIsSearching] = useState(false)

  const loadFolders = useCallback(async () => {
    try {
      const data = await invoke<Folder[]>('list_folders')
      setFolders(data)
    } catch (error) {
      console.error('加载文件夹失败:', error)
    }
  }, [])

  const loadNotes = useCallback(async (folderId: string | null) => {
    try {
      const data = await invoke<Note[]>('list_notes', { folderId })
      setNotes(data)
    } catch (error) {
      console.error('加载笔记失败:', error)
    }
  }, [])

  useEffect(() => {
    loadFolders()
    loadNotes(null)
  }, [loadFolders, loadNotes])

  useEffect(() => {
    let unlisten: null | (() => void) = null

    listen('note-changed', async () => {
      await Promise.all([loadFolders(), loadNotes(selectedFolder)])
      if (selectedNoteId) {
        try {
          const data = await invoke<[Note, string] | null>('get_note', { id: selectedNoteId })
          if (data) {
            setSelectedNote({ note: data[0], content: data[1] })
          } else {
            setSelectedNote(null)
            setSelectedNoteId(null)
          }
        } catch (error) {
          console.error('刷新笔记详情失败:', error)
        }
      }
    }).then(fn => {
      unlisten = fn
    })

    return () => {
      if (unlisten) unlisten()
    }
  }, [loadFolders, loadNotes, selectedFolder, selectedNoteId])

  const toggleFolder = (folderId: string) => {
    setExpandedFolders(prev => {
      const next = new Set(prev)
      if (next.has(folderId)) next.delete(folderId)
      else next.add(folderId)
      return next
    })
  }

  const selectFolder = (folderId: string | null) => {
    setSelectedFolder(folderId)
    setSelectedNoteId(null)
    setSelectedNote(null)
    loadNotes(folderId)
  }

  const openNote = async (noteId: string) => {
    setSelectedNoteId(noteId)
    setDetailLoading(true)
    try {
      const data = await invoke<[Note, string] | null>('get_note', { id: noteId })
      if (data) {
        setSelectedNote({ note: data[0], content: data[1] })
        // Push current note content to backend so AI can read it
        onDataReady?.({
          current_note: {
            id: data[0].id,
            title: data[0].title,
            tags: data[0].tags,
            updated_at: data[0].updated_at,
            content: data[1],
          }
        })
      } else {
        setSelectedNote(null)
        setSelectedNoteId(null)
      }
    } catch (error) {
      console.error('加载笔记详情失败:', error)
      setSelectedNote(null)
    } finally {
      setDetailLoading(false)
    }
  }

  const handleSearch = async (query: string) => {
    setSearchQuery(query)
    if (!query.trim()) {
      setSearchResults([])
      setIsSearching(false)
      return
    }

    setIsSearching(true)
    try {
      const results = await invoke<NoteSearchResult[]>('search_notes', { query, limit: 20 })
      setSearchResults(results)
    } catch (error) {
      console.error('搜索失败:', error)
      setSearchResults([])
    }
  }

  const clearSearch = () => {
    setSearchQuery('')
    setSearchResults([])
    setIsSearching(false)
  }

  const deleteNote = async (noteId: string) => {
    console.log('删除笔记:', noteId)
    
    try {
      const confirmed = await ask('确定要删除这条笔记吗？此操作无法撤销。', {
        title: '确认删除',
        kind: 'warning',
      })
      
      console.log('用户选择:', confirmed)
      
      if (!confirmed) {
        console.log('用户取消删除')
        return
      }

      console.log('调用 delete_note 命令')
      await invoke('delete_note', { id: noteId })
      console.log('删除成功')
      setSelectedNoteId(null)
      setSelectedNote(null)
      // note-changed event will trigger reload
    } catch (error) {
      console.error('删除笔记失败:', error)
      alert('删除笔记失败: ' + error)
    }
  }

  const calculateWeight = (note: Note): number => {
    if (!note.last_accessed_at) return 0.3
    const lastAccess = new Date(note.last_accessed_at).getTime()
    const now = Date.now()
    const days = (now - lastAccess) / (1000 * 60 * 60 * 24)
    const timeDecay = 1 / (1 + days / 30)
    const accessFreq = Math.log(1 + note.access_count)
    return timeDecay * accessFreq
  }

  const rootFolders = folders.filter(f => !f.parent_id)
  const getSubfolders = (parentId: string) => folders.filter(f => f.parent_id === parentId)

  const FolderItem = ({ folder, level = 0 }: { folder: Folder; level?: number }) => {
    const subfolders = getSubfolders(folder.id)
    const hasChildren = subfolders.length > 0
    const isExpanded = expandedFolders.has(folder.id)
    const isSelected = selectedFolder === folder.id

    return (
      <div className="mb-0.5">
        <div
          onClick={() => selectFolder(folder.id)}
          className={`flex items-center gap-2 px-3 py-2.5 rounded-xl cursor-pointer transition-all ${
            isSelected ? 'bg-black text-white shadow-md' : 'text-[#86868B] hover:bg-black/5 hover:text-[#1D1D1F]'
          }`}
          style={{ paddingLeft: `${level * 12 + 12}px` }}
        >
          {hasChildren && (
            <button onClick={(e) => { e.stopPropagation(); toggleFolder(folder.id) }} className={`p-0.5 rounded-md transition-colors ${isSelected ? 'hover:bg-white/20' : 'hover:bg-black/10'}`}>
              {isExpanded ? <ChevronDown size={14} /> : <ChevronRight size={14} />}
            </button>
          )}
          {!hasChildren && <span className="w-4" />}
          <FolderOpen size={16} className={isSelected ? 'opacity-100' : 'opacity-70'} />
          <span className="text-sm font-medium flex-1 truncate">{folder.name}</span>
        </div>
        {hasChildren && isExpanded && (
          <div className="mt-0.5">
            {subfolders.map(sub => (
              <FolderItem key={sub.id} folder={sub} level={level + 1} />
            ))}
          </div>
        )}
      </div>
    )
  }

  if (selectedNoteId) {
    return (
      <div className="max-w-5xl mx-auto h-full flex flex-col bg-white border border-[#E8E8ED]/80 rounded-3xl shadow-sm overflow-hidden mb-8">
        <div className="px-8 py-6 border-b border-[#E8E8ED]/80 flex items-start justify-between gap-6 bg-[#F5F5F7]/30">
          <div className="min-w-0 flex-1">
            <div className="flex items-center gap-3 mb-3">
              <button
                type="button"
                onClick={() => {
                  setSelectedNoteId(null)
                  setSelectedNote(null)
                }}
                className="w-8 h-8 rounded-full bg-black/5 hover:bg-black/10 flex items-center justify-center transition-colors text-black"
                title="返回列表"
              >
                <ChevronRight size={16} className="rotate-180" />
              </button>
              <p className="text-[11px] uppercase tracking-[0.2em] text-[#86868B] font-bold">笔记详情</p>
            </div>
            <h2 className="text-3xl font-serif font-medium break-words text-[#1D1D1F]">
              {selectedNote?.note.title ?? '加载中...'}
            </h2>
            {selectedNote && (
              <p className="text-[13px] text-[#86868B] mt-3 flex items-center gap-2">
                <Clock size={12} />
                更新于 {new Date(selectedNote.note.updated_at).toLocaleString('zh-CN')}
              </p>
            )}
          </div>
          <div className="flex items-center gap-2 mt-2">
            <button
              type="button"
              onClick={() => deleteNote(selectedNoteId)}
              className="w-10 h-10 rounded-xl border border-red-200 bg-white flex shrink-0 items-center justify-center hover:border-red-400 hover:bg-red-50 transition-colors text-red-600 shadow-sm"
              title="删除笔记"
            >
              <Trash2 size={16} />
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto px-8 py-10 md:px-12 bg-white scrollbar-hide">
          {detailLoading && !selectedNote ? (
            <div className="flex flex-col items-center justify-center h-full text-[#86868B]">
              <div className="w-6 h-6 border-2 border-black/20 border-t-black rounded-full animate-spin mb-4" />
              <p className="text-sm">正在加载笔记内容...</p>
            </div>
          ) : selectedNote ? (
            <div className="space-y-8 max-w-3xl mx-auto">
              {selectedNote.note.tags && selectedNote.note.tags.length > 0 && (
                <div className="flex flex-wrap gap-2 mb-8">
                  {selectedNote.note.tags.map(tag => (
                    <span key={tag} className="px-3 py-1 text-[11px] uppercase tracking-wider font-medium rounded-lg bg-[#F5F5F7] text-[#86868B] border border-[#E8E8ED]">
                      # {tag}
                    </span>
                  ))}
                </div>
              )}

              <article className="prose prose-sm md:prose-base lg:prose-lg max-w-none prose-headings:font-serif prose-headings:font-medium prose-a:text-blue-600 prose-img:rounded-xl">
                <ReactMarkdown remarkPlugins={[remarkGfm]}>
                  {selectedNote.content}
                </ReactMarkdown>
              </article>
            </div>
          ) : (
            <div className="flex flex-col items-center justify-center h-full text-[#86868B]">
              <FileText size={48} className="opacity-20 mb-4" />
              <p className="text-sm">这条笔记不存在或加载失败。</p>
            </div>
          )}
        </div>
      </div>
    )
  }

  return (
    <div className="max-w-7xl mx-auto h-full flex gap-6 lg:gap-8">
      {/* 左侧：文件夹树 */}
      <div className="w-52 lg:w-60 flex-shrink-0 flex flex-col h-full pt-2">
        <div className="px-2 mb-6">
          <h2 className="text-[11px] font-bold tracking-[0.2em] text-[#86868B] uppercase mb-4">Categories</h2>
          <div
            onClick={() => selectFolder(null)}
            className={`flex items-center gap-3 px-3 py-2.5 rounded-xl cursor-pointer transition-all ${
              selectedFolder === null ? 'bg-black text-white shadow-md' : 'text-[#1D1D1F] hover:bg-black/5'
            }`}
          >
            <FileText size={16} />
            <span className="text-sm font-medium">All Notes</span>
          </div>
        </div>
        <div className="flex-1 overflow-y-auto px-2 space-y-0.5 pb-20 scrollbar-hide">
          {rootFolders.map(folder => (
            <FolderItem key={folder.id} folder={folder} />
          ))}
        </div>
      </div>

      {/* 右侧：笔记列表 */}
      <div className="flex-1 overflow-y-auto min-w-0 pr-4 pb-20 pt-2">
        <div className="mb-8 pl-1 flex items-center justify-between">
          <div>
            <h1 className="text-4xl font-serif font-medium tracking-tight mb-3">知识库</h1>
            <p className="text-[13px] text-[#86868B] font-medium">
              {isSearching ? `找到 ${searchResults.length} 条结果` : `共 ${notes.length} 条笔记`}
            </p>
          </div>
          <button
            onClick={() => {
              loadFolders()
              loadNotes(selectedFolder)
            }}
            className="w-10 h-10 rounded-xl border border-[#E8E8ED]/80 bg-white flex items-center justify-center hover:border-black/20 hover:bg-[#F5F5F7] transition-colors text-[#86868B] hover:text-black shadow-sm"
            title="刷新"
          >
            <RefreshCw size={16} />
          </button>
        </div>

        {/* 搜索框 */}
        <div className="mb-6">
          <div className="relative">
            <Search size={18} className="absolute left-4 top-1/2 -translate-y-1/2 text-[#86868B]" />
            <input
              type="text"
              value={searchQuery}
              onChange={(e) => handleSearch(e.target.value)}
              placeholder="搜索笔记内容..."
              className="w-full pl-12 pr-12 py-3 rounded-xl border border-[#E8E8ED]/80 bg-white text-[#1D1D1F] placeholder:text-[#86868B] focus:outline-none focus:border-black/20 focus:shadow-sm transition-all"
            />
            {searchQuery && (
              <button
                onClick={clearSearch}
                className="absolute right-4 top-1/2 -translate-y-1/2 text-[#86868B] hover:text-black transition-colors"
              >
                <X size={18} />
              </button>
            )}
          </div>
        </div>

        {/* 搜索结果 */}
        {isSearching && searchResults.length > 0 && (
          <div className="flex flex-col gap-3">
            {searchResults.map(result => {
              const isActive = selectedNoteId === result.note.id
              return (
                <div
                  key={result.note.id}
                  onClick={() => openNote(result.note.id)}
                  className={`group flex items-start p-4 rounded-[1rem] cursor-pointer transition-all duration-200 border ${
                    isActive 
                      ? 'bg-black text-white border-black shadow-md' 
                      : 'bg-white border-[#E8E8ED]/80 hover:border-black/20 hover:shadow-sm text-[#1D1D1F]'
                  }`}
                >
                  <div className={`w-10 h-10 rounded-lg flex items-center justify-center shrink-0 mr-4 transition-colors ${
                    isActive ? 'bg-white/20 text-white' : 'bg-[#F5F5F7] text-[#86868B] group-hover:text-black group-hover:bg-[#E8E8ED]/50'
                  }`}>
                    <FileText size={18} />
                  </div>
                  
                  <div className="flex flex-col min-w-0 flex-1">
                    <h3 className={`font-medium text-[15px] truncate mb-2 ${isActive ? 'text-white' : 'text-[#1D1D1F]'}`}>
                      {result.note.title}
                    </h3>
                    
                    {/* 搜索片段 */}
                    <div className={`text-[13px] mb-3 leading-relaxed prose prose-sm max-w-none ${
                      isActive 
                        ? 'prose-invert prose-p:text-white/80 prose-headings:text-white prose-strong:text-white prose-code:text-white/90' 
                        : 'prose-p:text-[#86868B] prose-headings:text-[#1D1D1F] prose-strong:text-[#1D1D1F] prose-code:text-[#1D1D1F]'
                    } prose-p:mb-1 prose-headings:my-1 prose-ul:my-1 prose-ol:my-1 prose-pre:bg-[#F5F5F7] prose-pre:border-none [&_mark]:bg-yellow-200 [&_mark]:text-black [&_mark]:px-1 [&_mark]:rounded`}>
                      <ReactMarkdown remarkPlugins={[remarkGfm]} rehypePlugins={[rehypeRaw]}>{result.snippet}</ReactMarkdown>
                    </div>
                    
                    <div className="flex items-center flex-wrap gap-2.5">
                      {result.note.tags && result.note.tags.length > 0 && (
                        <div className="flex items-center gap-1.5 shrink-0 mr-1">
                          {result.note.tags.map((tag, idx) => (
                            <span key={idx} className={`text-[10px] uppercase font-medium px-2 py-0.5 rounded transition-colors ${
                              isActive ? 'bg-white/10 text-white/80' : 'bg-[#E8E8ED]/70 text-[#86868B] group-hover:bg-[#E8E8ED]'
                            }`}>
                              {tag}
                            </span>
                          ))}
                        </div>
                      )}
                      
                      <div className={`flex items-center gap-1 text-[11px] ${isActive ? 'text-white/60' : 'text-[#86868B]'}`}>
                        <TrendingUp size={12} />
                        <span>权重: {result.weight.toFixed(2)}</span>
                      </div>
                    </div>
                  </div>
                </div>
              )
            })}
          </div>
        )}

        {/* 普通笔记列表 */}
        {!isSearching && (
          <div className="flex flex-col gap-3">
            {notes.map(note => {
            const weight = calculateWeight(note)
            const isActive = selectedNoteId === note.id
            return (
              <div
                key={note.id}
                onClick={() => openNote(note.id)}
                className={`group flex items-start sm:items-center p-4 rounded-[1rem] cursor-pointer transition-all duration-200 border ${
                  isActive 
                    ? 'bg-black text-white border-black shadow-md' 
                    : 'bg-white border-[#E8E8ED]/80 hover:border-black/20 hover:shadow-sm text-[#1D1D1F]'
                }`}
              >
                {/* Left Icon */}
                <div className={`w-10 h-10 rounded-lg flex items-center justify-center shrink-0 mr-4 mt-0.5 sm:mt-0 transition-colors ${
                  isActive ? 'bg-white/20 text-white' : 'bg-[#F5F5F7] text-[#86868B] group-hover:text-black group-hover:bg-[#E8E8ED]/50'
                }`}>
                  <FileText size={18} />
                </div>
                
                {/* Middle Content */}
                <div className="flex flex-col min-w-0 shrink justify-center py-1 flex-1 pr-2">
                  <h3 className={`font-medium text-[15px] mb-2 leading-snug break-words ${isActive ? 'text-white' : 'text-[#1D1D1F]'}`}>
                    {note.title}
                  </h3>
                  
                  <div className="flex flex-wrap items-center gap-y-2 gap-x-3 mt-1 min-w-0">
                    {/* Tags */}
                    {note.tags && note.tags.length > 0 && (
                      <div className="flex flex-wrap items-center gap-1.5 min-w-0 pr-2">
                        {note.tags.map((tag, idx) => (
                          <span key={idx} className={`text-[10px] uppercase font-medium px-2 py-0.5 rounded transition-colors ${
                            isActive ? 'bg-white/10 text-white/80' : 'bg-[#E8E8ED]/70 text-[#86868B] group-hover:bg-[#E8E8ED]'
                          }`}>
                            {tag}
                          </span>
                        ))}
                      </div>
                    )}
                    
                    {/* Meta details */}
                    <div className={`flex items-center gap-1 text-[11px] font-medium tracking-wide ${isActive ? 'text-white/60' : 'text-[#86868B]/80'}`}>
                      <Clock size={11} strokeWidth={2.5} />
                      <span className="mt-[1px]">{new Date(note.updated_at).toLocaleDateString('zh-CN')}</span>
                    </div>
                    {note.access_count > 0 && (
                      <span className={`text-[11px] font-medium tracking-wide ${isActive ? 'text-white/60' : 'text-[#86868B]/80'}`}>
                        · {note.access_count} 次阅读
                      </span>
                    )}
                  </div>
                </div>

                {/* Right Value */}
                <div className="ml-auto pl-4 border-l border-black/5 shrink-0 hidden sm:flex flex-col items-end min-w-[60px]">
                  <span className={`text-[10px] uppercase tracking-wider mb-0.5 ${isActive ? 'text-white/50' : 'text-[#86868B]'}`}>热度</span>
                  <div className={`flex items-center gap-1 text-[14px] font-semibold ${isActive ? 'text-white' : 'text-[#1D1D1F]'}`}>
                    <TrendingUp size={14} />
                    <span>{(weight * 100).toFixed(0)}</span>
                  </div>
                </div>
              </div>
            )
          })}
        </div>
        )}

        {!isSearching && notes.length === 0 && (
          <div className="w-full flex flex-col h-[400px] items-center justify-center border-2 border-dashed border-[#E8E8ED] rounded-[2rem] text-[#86868B] mt-4">
            <div className="w-16 h-16 bg-white rounded-2xl flex items-center justify-center shadow-sm mb-4 border border-[#E8E8ED]">
              <FileText size={24} className="text-[#86868B]" />
            </div>
            <p className="font-medium text-[15px] text-[#1D1D1F]">暂无笔记</p>
            <p className="text-[13px] mt-1">对 Stella 说 &ldquo;帮我记录笔记&rdquo; 开始使用</p>
          </div>
        )}
      </div>
    </div>
  )
}
