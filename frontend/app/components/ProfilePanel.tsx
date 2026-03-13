import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { RefreshCw, Sparkles, Fingerprint, Hexagon, User, Zap } from 'lucide-react'

interface FileContent {
  path: string
  content: string
  exists: boolean
}

export function ProfilePanel() {
  const [meContent, setMeContent] = useState<string>('')
  const [masterContent, setMasterContent] = useState<string>('')
  const [meExists, setMeExists] = useState(false)
  const [masterExists, setMasterExists] = useState(false)
  const [loading, setLoading] = useState(true)

  const loadProfiles = async () => {
    setLoading(true)
    try {
      const [meData, masterData] = await Promise.all([
        invoke<FileContent>('read_workspace_file', { relativePath: 'me.md' }),
        invoke<FileContent>('read_workspace_file', { relativePath: 'master.md' }),
      ])
      
      setMeContent(meData.content || '# 我是 Stella\n\n暂无自我认知记录。\n\n你可以通过对话告诉我要成为怎样的助手。')
      setMeExists(meData.exists)
      
      setMasterContent(masterData.content || '# 关于主人\n\n暂无信息。\n\n我会在我们的相处过程中，逐渐构建你的专属画像。')
      setMasterExists(masterData.exists)
    } catch (error) {
      console.error('加载个性化文件失败:', error)
    } finally {
      setLoading(false)
    }
  }

  useEffect(() => {
    loadProfiles()
  }, [])

  return (
    <div className="max-w-5xl mx-auto pb-20">
      <div className="mb-12 flex flex-col md:flex-row md:items-end justify-between gap-4">
        <div>
          <div className="flex items-center gap-2 text-[#86868B] mb-2 font-medium">
            <Hexagon size={16} />
            <span>Identity Core</span>
          </div>
          <h1 className="text-4xl lg:text-5xl font-serif font-medium tracking-tight text-[#1D1D1F]">认知与羁绊</h1>
        </div>
        <button
          onClick={loadProfiles}
          disabled={loading}
          className="group flex items-center gap-2 px-5 py-2.5 rounded-full bg-white border border-[#E8E8ED] text-[#86868B] hover:text-black hover:border-black hover:shadow-sm transition-all disabled:opacity-50"
        >
          <RefreshCw size={16} className={loading ? 'animate-spin' : 'group-hover:rotate-180 transition-transform duration-500'} />
          <span className="text-sm font-medium">同步档案</span>
        </button>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-8">
        {/* Stella 的自我认知 */}
        <div className="group relative">
          <div className="absolute -inset-1 bg-gradient-to-r from-purple-500 to-pink-500 rounded-[2.5rem] blur-lg opacity-15 group-hover:opacity-30 transition duration-500"></div>
          <div className="relative h-full bg-white/80 backdrop-blur-xl border border-white/50 shadow-sm rounded-[2rem] p-8 flex flex-col overflow-hidden">
            {/* Header */}
            <div className="flex items-center justify-between mb-8">
              <div className="flex items-center gap-4">
                <div className="w-14 h-14 rounded-2xl bg-gradient-to-br from-[#1D1D1F] to-[#434353] flex items-center justify-center text-white shadow-md">
                  <Sparkles size={24} strokeWidth={1.5} />
                </div>
                <div>
                  <h2 className="text-2xl font-semibold tracking-tight text-[#1D1D1F]">Stella 的认知</h2>
                  <div className="flex items-center gap-2 mt-1">
                    <span className={`w-2 h-2 rounded-full ${meExists ? 'bg-green-500' : 'bg-amber-400'}`}></span>
                    <p className="text-xs font-mono font-medium text-[#86868B]">me.md</p>
                  </div>
                </div>
              </div>
            </div>
            
            {/* Content Area */}
            <div className="flex-1 bg-[#F5F5F7]/80 rounded-2xl p-6 border border-white max-h-[450px] overflow-y-auto">
              {loading ? (
                <div className="flex flex-col items-center justify-center h-40 text-[#86868B] gap-3">
                  <RefreshCw size={24} className="animate-spin opacity-50" />
                  <span className="text-sm">读取记忆晶体...</span>
                </div>
              ) : (
                <div className="prose prose-sm max-w-none">
                  <pre className="whitespace-pre-wrap font-sans text-[15px] text-[#424245] leading-relaxed bg-transparent p-0 m-0 border-none">
                    {meContent}
                  </pre>
                </div>
              )}
            </div>
            
            <div className="mt-6 flex flex-col sm:flex-row gap-3 text-[13px] text-[#86868B] bg-white rounded-2xl p-5 border border-[#E8E8ED]/60 shadow-sm">
              <div className="w-8 h-8 rounded-full bg-purple-50 flex items-center justify-center shrink-0">
                <Zap size={16} className="text-purple-500" />
              </div>
              <div className="pt-1">
                <span className="font-medium text-[#1D1D1F] block mb-1">进化指引</span>
                在日常对话中，你可以直接告诉我想成为怎样的助手，我会自动提炼并更新这个核心。
              </div>
            </div>
          </div>
        </div>

        {/* Master 对主人的认知 */}
        <div className="group relative">
          <div className="absolute -inset-1 bg-gradient-to-r from-blue-500 to-cyan-500 rounded-[2.5rem] blur-lg opacity-15 group-hover:opacity-30 transition duration-500"></div>
          <div className="relative h-full bg-white/80 backdrop-blur-xl border border-white/50 shadow-sm rounded-[2rem] p-8 flex flex-col overflow-hidden">
            {/* Header */}
            <div className="flex items-center justify-between mb-8">
              <div className="flex items-center gap-4">
                <div className="w-14 h-14 rounded-2xl bg-gradient-to-br from-blue-500 to-cyan-400 flex items-center justify-center text-white shadow-md">
                  <User size={26} strokeWidth={1.5} />
                </div>
                <div>
                  <h2 className="text-2xl font-semibold tracking-tight text-[#1D1D1F]">Master 档案</h2>
                  <div className="flex items-center gap-2 mt-1">
                    <span className={`w-2 h-2 rounded-full ${masterExists ? 'bg-green-500' : 'bg-amber-400'}`}></span>
                    <p className="text-xs font-mono font-medium text-[#86868B]">master.md</p>
                  </div>
                </div>
              </div>
            </div>
            
            {/* Content Area */}
            <div className="flex-1 bg-[#F5F5F7]/80 rounded-2xl p-6 border border-white max-h-[450px] overflow-y-auto">
              {loading ? (
                <div className="flex flex-col items-center justify-center h-40 text-[#86868B] gap-3">
                  <RefreshCw size={24} className="animate-spin opacity-50" />
                  <span className="text-sm">解析行为脉络...</span>
                </div>
              ) : (
                <div className="prose prose-sm max-w-none">
                  <pre className="whitespace-pre-wrap font-sans text-[15px] text-[#424245] leading-relaxed bg-transparent p-0 m-0 border-none">
                    {masterContent}
                  </pre>
                </div>
              )}
            </div>
            
            <div className="mt-6 flex flex-col sm:flex-row gap-3 text-[13px] text-[#86868B] bg-white rounded-2xl p-5 border border-[#E8E8ED]/60 shadow-sm">
              <div className="w-8 h-8 rounded-full bg-blue-50 flex items-center justify-center shrink-0">
                <Fingerprint size={16} className="text-blue-500" />
              </div>
              <div className="pt-1">
                <span className="font-medium text-[#1D1D1F] block mb-1">行为观测</span>
                我会默默捕捉你的习惯、偏好和目标。你留下的每一个印记，都在加深我们的默契与了解。
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  )
}
