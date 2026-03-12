import { useCallback, useEffect, useState } from 'react'
import { Plus, Trash2, Wrench } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { SkillItem, WorkspaceConfig } from '../types'

const TOOL_OPTIONS = [
  'todo_create',
  'todo_list',
  'todo_update_status',
  'todo_update',
  'todo_delete',
]

export function SkillsPanel() {
  const [skillsDir, setSkillsDir] = useState('')
  const [skills, setSkills] = useState<SkillItem[]>([])
  const [name, setName] = useState('')
  const [description, setDescription] = useState('')
  const [content, setContent] = useState('')
  const [disableModelInvocation, setDisableModelInvocation] = useState(false)
  const [tools, setTools] = useState<string[]>(['todo_list'])
  const [message, setMessage] = useState('')
  const [loading, setLoading] = useState(false)

  const loadData = useCallback(async () => {
    try {
      const [workspace, skillsData] = await Promise.all([
        invoke<WorkspaceConfig>('get_workspace_config'),
        invoke<SkillItem[]>('list_skills'),
      ])
      setSkillsDir(workspace.skills_dir)
      setSkills(skillsData)
    } catch (error) {
      setMessage(`加载失败: ${error}`)
    }
  }, [])

  useEffect(() => {
    loadData()
  }, [loadData])

  const handleSave = async () => {
    if (!name.trim() || !description.trim() || !content.trim()) {
      setMessage('请填写 Skill 名称、描述和内容')
      return
    }
    setLoading(true)
      setMessage('')
    try {
      await invoke('save_skill', { name, description, content, disableModelInvocation, tools })
      setName('')
      setDescription('')
      setContent('')
      setDisableModelInvocation(false)
      setTools(['todo_list'])
      setMessage('保存成功')
      await loadData()
    } catch (error) {
      setMessage(`保存失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  const handleDelete = async (skillName: string) => {
    setLoading(true)
    setMessage('')
    try {
      await invoke('delete_skill', { name: skillName })
      setMessage('删除成功')
      await loadData()
    } catch (error) {
      setMessage(`删除失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="max-w-5xl mx-auto space-y-6">
      <div>
        <h1 className="text-5xl font-serif font-medium tracking-tight">Skills 管理</h1>
        <p className="text-sm text-[#86868B] mt-2">Skills 会自动注入 Stella 的系统提示，引导 AI 按固定流程工作</p>
        <p className="text-xs text-[#86868B] mt-1">Skills 目录: {skillsDir || '未设置工作目录'}</p>
      </div>

      <div className="apple-card p-8 space-y-4">
        <h2 className="text-lg font-medium flex items-center gap-2">
          <Wrench size={16} /> 新建 Skill
        </h2>
        <input
          value={name}
          onChange={e => setName(e.target.value)}
          placeholder="skill 名称（例如 todo-manager）"
          className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
        />
        <input
          value={description}
          onChange={e => setDescription(e.target.value)}
          placeholder="skill 描述"
          className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10"
        />
        <textarea
          value={content}
          onChange={e => setContent(e.target.value)}
          rows={8}
          placeholder="Skill 的指令正文（会作为 system prompt 注入 AI）"
          className="w-full px-4 py-3 bg-[#F9F9FB] border border-[#E8E8ED] rounded-xl focus:outline-none focus:ring-2 focus:ring-black/10 resize-none font-mono text-sm"
        />
        <div>
          <p className="text-xs font-medium uppercase tracking-wider text-[#86868B] mb-2">可调用工具</p>
          <div className="flex flex-wrap gap-2">
            {TOOL_OPTIONS.map(tool => {
              const active = tools.includes(tool)
              return (
                <button
                  key={tool}
                  type="button"
                  onClick={() => {
                    setTools(prev =>
                      prev.includes(tool)
                        ? prev.filter(t => t !== tool)
                        : [...prev, tool]
                    )
                  }}
                  className={`px-3 py-1.5 rounded-lg text-xs border transition-colors ${
                    active
                      ? 'bg-black text-white border-black'
                      : 'bg-white text-[#86868B] border-[#E8E8ED] hover:text-black'
                  }`}
                >
                  {tool}
                </button>
              )
            })}
          </div>
        </div>
        <label className="flex items-center gap-2 text-sm text-[#86868B]">
          <input
            type="checkbox"
            checked={disableModelInvocation}
            onChange={e => setDisableModelInvocation(e.target.checked)}
          />
          disable-model-invocation（纯指令，不参与 AI 对话）
        </label>

        {message && (
          <div
            className={`p-3 rounded-xl text-sm ${
              message.includes('失败')
                ? 'bg-red-50 text-red-700 border border-red-200'
                : 'bg-black text-white'
            }`}
          >
            {message}
          </div>
        )}

        <button
          onClick={handleSave}
          disabled={loading}
          className="inline-flex items-center gap-2 px-5 py-3 rounded-xl bg-black text-white hover:bg-[#1D1D1F] disabled:bg-[#86868B] transition-colors"
        >
          <Plus size={16} /> 保存 Skill
        </button>
      </div>

      <div className="space-y-3">
        {skills.map(skill => (
          <div key={skill.name} className="apple-card p-5 flex items-start justify-between gap-4">
            <div>
              <h3 className="text-base font-medium">{skill.name}</h3>
              <p className="text-sm text-[#86868B] mt-1">{skill.description || '无描述'}</p>
              {skill.tools && skill.tools.length > 0 && (
                <p className="text-xs text-[#86868B] mt-1">tools: {skill.tools.join(', ')}</p>
              )}
              <p className="text-xs text-[#86868B] mt-2 font-mono">{skill.file_path}</p>
            </div>
            <button
              onClick={() => handleDelete(skill.name)}
              disabled={loading}
              className="p-2 rounded-lg text-[#86868B] hover:text-red-600 hover:bg-red-50 transition-colors"
            >
              <Trash2 size={16} />
            </button>
          </div>
        ))}
        {skills.length === 0 && (
          <div className="apple-card p-10 text-center text-[#86868B] text-sm">
            当前没有 Skill。创建一个来引导 Stella 的行为。
          </div>
        )}
      </div>
    </div>
  )
}
