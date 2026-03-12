import { useCallback, useEffect, useState } from 'react'
import { motion } from 'framer-motion'
import { CheckCircle2, Cpu, FolderOpen, Globe, Key } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { Config, WorkspaceConfig } from '../types'
import { SettingField } from './ui/SettingField'

export function SettingsPanel() {
  const [baseUrl, setBaseUrl] = useState('')
  const [model, setModel] = useState('')
  const [apiKey, setApiKey] = useState('')
  const [workspaceDir, setWorkspaceDir] = useState('')
  const [resolvedDataDir, setResolvedDataDir] = useState('')
  const [resolvedSkillsDir, setResolvedSkillsDir] = useState('')
  const [loading, setLoading] = useState(false)
  const [message, setMessage] = useState('')

  const loadConfig = useCallback(async () => {
    try {
      const [config, workspace] = await Promise.all([
        invoke<Config | null>('get_config'),
        invoke<WorkspaceConfig>('get_workspace_config'),
      ])
      if (config) {
        setBaseUrl(config.base_url)
        setModel(config.model)
        setApiKey(config.api_key)
      }
      setWorkspaceDir(workspace.workspace_dir || workspace.default_workspace_dir)
      setResolvedDataDir(workspace.data_dir)
      setResolvedSkillsDir(workspace.skills_dir)
    } catch (error) {
      setMessage(`加载失败: ${error}`)
    }
  }, [])

  useEffect(() => {
    loadConfig()
  }, [loadConfig])

  const handleSave = async () => {
    if (!workspaceDir || !baseUrl || !model || !apiKey) {
      setMessage('请填写所有字段')
      return
    }
    setLoading(true)
    setMessage('')
    try {
      await invoke('set_workspace_directory', { workspaceDir })
      await invoke('save_config', { baseUrl, model, apiKey })
      const workspace = await invoke<WorkspaceConfig>('get_workspace_config')
      setResolvedDataDir(workspace.data_dir)
      setResolvedSkillsDir(workspace.skills_dir)
      setMessage('保存成功！')
    } catch (error) {
      setMessage(`保存失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="max-w-3xl mx-auto">
      <h1 className="text-4xl font-serif font-medium mb-4">设置</h1>
      <p className="text-[#86868B] mb-8">配置 AI 接口、凭证与工作目录</p>

      <div className="apple-card p-8 space-y-6">
        <SettingField
          icon={<FolderOpen size={18} />}
          label="工作目录"
          value={workspaceDir}
          onChange={setWorkspaceDir}
          placeholder="/Users/you/Projects/YourWorkspace"
        />
        <div className="rounded-xl border border-[#E8E8ED] bg-[#F9F9FB] px-4 py-3 text-xs text-[#86868B] space-y-1">
          <p>数据目录: {resolvedDataDir || '保存后生成'}</p>
          <p>Skills 目录: {resolvedSkillsDir || '保存后生成'}</p>
        </div>

        <SettingField icon={<Globe size={18} />} label="Base URL" value={baseUrl} onChange={setBaseUrl} placeholder="https://api.siliconflow.cn/v1" />
        <SettingField icon={<Cpu size={18} />} label="Model" value={model} onChange={setModel} placeholder="Qwen/Qwen3-8B" />
        <SettingField icon={<Key size={18} />} label="API Key" value={apiKey} onChange={setApiKey} placeholder="sk-..." type="password" />

        {message && (
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            className={`flex items-center gap-2 p-4 rounded-xl ${
              message.includes('成功') ? 'bg-black text-white' : 'bg-red-50 text-red-800 border border-red-200'
            }`}
          >
            {message.includes('成功') && <CheckCircle2 size={16} />}
            <span className="text-sm font-medium">{message}</span>
          </motion.div>
        )}

        <button
          onClick={handleSave}
          disabled={loading}
          className="w-full bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
        >
          {loading ? '保存中...' : '保存配置'}
        </button>
      </div>
    </div>
  )
}
