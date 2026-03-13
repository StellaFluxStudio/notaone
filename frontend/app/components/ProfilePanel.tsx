import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { User, Bot, RefreshCw } from 'lucide-react'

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
      
      setMeContent(meData.content || '# 我是 Stella\n\n暂无自我认知信息。\n\n你可以通过对话告诉我应该如何定位自己。')
      setMeExists(meData.exists)
      
      setMasterContent(masterData.content || '# 关于主人\n\n暂无主人信息。\n\n我会在对话中逐渐了解你。')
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
    <div className="max-w-6xl mx-auto pb-20">
      <div className="mb-10 flex items-center justify-between">
        <div>
          <h1 className="text-4xl font-serif font-medium mb-3 tracking-tight">个性化认知</h1>
          <p className="text-[#86868B] text-sm">Stella 对自己和你的认知，通过对话动态更新</p>
        </div>
        <button
          onClick={loadProfiles}
          disabled={loading}
          className="flex items-center gap-2 px-4 py-2 rounded-xl bg-white border border-[#E8E8ED] text-[#86868B] hover:text-black hover:border-black transition-colors disabled:opacity-50"
        >
          <RefreshCw size={16} className={loading ? 'animate-spin' : ''} />
          <span className="text-sm font-medium">刷新</span>
        </button>
      </div>

      <div className="grid grid-cols-1 lg:grid-cols-2 gap-6">
        {/* me.md - AI 的自我认知 */}
        <div className="apple-card p-8 flex flex-col">
          <div className="flex items-center gap-3 mb-6">
            <div className="w-12 h-12 rounded-full bg-gradient-to-br from-purple-500 to-pink-500 flex items-center justify-center text-white shadow-lg">
              <Bot size={24} />
            </div>
            <div>
              <h2 className="text-xl font-medium">我的自我认知</h2>
              <p className="text-xs text-[#86868B]">me.md {!meExists && '(未创建)'}</p>
            </div>
          </div>
          
          <div className="flex-1 bg-[#F9F9FB] rounded-xl p-6 border border-[#E8E8ED] overflow-y-auto max-h-[600px]">
            {loading ? (
              <div className="flex items-center justify-center h-32 text-[#86868B]">
                <RefreshCw size={20} className="animate-spin mr-2" />
                加载中...
              </div>
            ) : (
              <div className="prose prose-sm max-w-none">
                <pre className="whitespace-pre-wrap font-sans text-sm text-[#1D1D1F] leading-relaxed">
                  {meContent}
                </pre>
              </div>
            )}
          </div>
          
          <div className="mt-4 text-xs text-[#86868B] bg-blue-50 border border-blue-100 rounded-lg p-3">
            <strong className="text-blue-700">提示：</strong> 你可以在对话中告诉 Stella 她应该如何定位自己，她会自动更新这个文件。
          </div>
        </div>

        {/* master.md - AI 对主人的认知 */}
        <div className="apple-card p-8 flex flex-col">
          <div className="flex items-center gap-3 mb-6">
            <div className="w-12 h-12 rounded-full bg-gradient-to-br from-blue-500 to-cyan-500 flex items-center justify-center text-white shadow-lg">
              <User size={24} />
            </div>
            <div>
              <h2 className="text-xl font-medium">对你的认知</h2>
              <p className="text-xs text-[#86868B]">master.md {!masterExists && '(未创建)'}</p>
            </div>
          </div>
          
          <div className="flex-1 bg-[#F9F9FB] rounded-xl p-6 border border-[#E8E8ED] overflow-y-auto max-h-[600px]">
            {loading ? (
              <div className="flex items-center justify-center h-32 text-[#86868B]">
                <RefreshCw size={20} className="animate-spin mr-2" />
                加载中...
              </div>
            ) : (
              <div className="prose prose-sm max-w-none">
                <pre className="whitespace-pre-wrap font-sans text-sm text-[#1D1D1F] leading-relaxed">
                  {masterContent}
                </pre>
              </div>
            )}
          </div>
          
          <div className="mt-4 text-xs text-[#86868B] bg-green-50 border border-green-100 rounded-lg p-3">
            <strong className="text-green-700">提示：</strong> Stella 会在对话中学习你的偏好、目标和习惯，并自动记录到这个文件。
          </div>
        </div>
      </div>

      {/* 使用说明 */}
      <div className="mt-8 apple-card p-8 bg-gradient-to-br from-[#F5F5F7] to-white">
        <h3 className="text-lg font-medium mb-4">如何使用个性化系统</h3>
        <div className="grid grid-cols-1 md:grid-cols-2 gap-6 text-sm text-[#86868B]">
          <div>
            <h4 className="font-medium text-black mb-2">更新 Stella 的自我认知</h4>
            <ul className="space-y-1 list-disc list-inside">
              <li>告诉她应该如何表现</li>
              <li>纠正她的行为或风格</li>
              <li>给她新的角色定位</li>
            </ul>
          </div>
          <div>
            <h4 className="font-medium text-black mb-2">让 Stella 了解你</h4>
            <ul className="space-y-1 list-disc list-inside">
              <li>分享你的偏好和习惯</li>
              <li>告诉她你的长期目标</li>
              <li>表达你喜欢的沟通方式</li>
            </ul>
          </div>
        </div>
        <div className="mt-4 pt-4 border-t border-[#E8E8ED]">
          <p className="text-xs text-[#86868B]">
            <strong>示例：</strong> "我不喜欢太啰嗦的回复，简洁一点就好" → Stella 会记录到 master.md
          </p>
        </div>
      </div>
    </div>
  )
}
