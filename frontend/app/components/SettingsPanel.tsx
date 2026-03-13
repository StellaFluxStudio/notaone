import { useCallback, useEffect, useState } from 'react'
import { motion } from 'framer-motion'
import { CheckCircle2, Cpu, FolderOpen, Globe, Key, Activity, GitBranch } from 'lucide-react'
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
  const [wakapiUrl, setWakapiUrl] = useState('')
  const [wakapiApiKey, setWakapiApiKey] = useState('')
  const [giteaUrl, setGiteaUrl] = useState('')
  const [giteaToken, setGiteaToken] = useState('')
  const [loading, setLoading] = useState(false)
  const [testingWakapi, setTestingWakapi] = useState(false)
  const [testingGitea, setTestingGitea] = useState(false)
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
        setWakapiUrl(config.wakapi_url || '')
        setWakapiApiKey(config.wakapi_api_key || '')
        setGiteaUrl(config.gitea_url || '')
        setGiteaToken(config.gitea_token || '')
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

  const handleSaveWakapi = async () => {
    setLoading(true)
    setMessage('')
    try {
      await invoke('update_wakapi_config', {
        wakapiUrl: wakapiUrl || null,
        wakapiApiKey: wakapiApiKey || null,
      })
      setMessage('Wakapi 配置保存成功！')
    } catch (error) {
      setMessage(`Wakapi 配置保存失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  const handleTestWakapi = async () => {
    if (!wakapiUrl || !wakapiApiKey) {
      setMessage('请先填写 Wakapi URL 和 API Key')
      return
    }
    setTestingWakapi(true)
    setMessage('')
    try {
      const result = await invoke<string>('test_wakapi_connection', {
        wakapiUrl,
        wakapiApiKey,
      })
      setMessage(`✓ Wakapi ${result}`)
    } catch (error) {
      setMessage(`✗ Wakapi 连接失败: ${error}`)
    } finally {
      setTestingWakapi(false)
    }
  }

  const handleSaveGitea = async () => {
    setLoading(true)
    setMessage('')
    try {
      await invoke('update_gitea_config', {
        giteaUrl: giteaUrl || null,
        giteaToken: giteaToken || null,
      })
      setMessage('Gitea 配置保存成功！')
    } catch (error) {
      setMessage(`Gitea 配置保存失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  const handleTestGitea = async () => {
    if (!giteaUrl || !giteaToken) {
      setMessage('请先填写 Gitea URL 和 Token')
      return
    }
    setTestingGitea(true)
    setMessage('')
    try {
      const result = await invoke<{ login: string }>('test_gitea_connection', {
        giteaUrl,
        giteaToken,
      })
      setMessage(`✓ Gitea 连接成功，用户: ${result.login}`)
    } catch (error) {
      setMessage(`✗ Gitea 连接失败: ${error}`)
    } finally {
      setTestingGitea(false)
    }
  }

  return (
    <div className="max-w-3xl mx-auto space-y-8">
      <div>
        <h1 className="text-4xl font-serif font-medium mb-4">设置</h1>
        <p className="text-[#86868B] mb-8">配置 AI 接口、凭证与工作目录</p>
      </div>

      {/* AI 配置 */}
      <div className="apple-card p-8 space-y-6">
        <h2 className="text-xl font-medium flex items-center gap-2">
          <Cpu size={20} /> AI 配置
        </h2>
        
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

        {message && !message.includes('Wakapi') && !message.includes('Gitea') && (
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            className={`flex items-center gap-2 p-4 rounded-xl ${
              message.includes('成功') || message.includes('✓') ? 'bg-black text-white' : 'bg-red-50 text-red-800 border border-red-200'
            }`}
          >
            {(message.includes('成功') || message.includes('✓')) && <CheckCircle2 size={16} />}
            <span className="text-sm font-medium">{message}</span>
          </motion.div>
        )}

        <button
          onClick={handleSave}
          disabled={loading}
          className="w-full bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
        >
          {loading ? '保存中...' : '保存 AI 配置'}
        </button>
      </div>

      {/* Wakapi 集成 */}
      <div className="apple-card p-8 space-y-6">
        <div>
          <h2 className="text-xl font-medium flex items-center gap-2 mb-2">
            <Activity size={20} /> Wakapi 集成
          </h2>
          <p className="text-sm text-[#86868B]">
            连接 Wakapi 以在主页显示编码统计（可选）
          </p>
        </div>

        <SettingField
          icon={<Globe size={18} />}
          label="Wakapi URL"
          value={wakapiUrl}
          onChange={setWakapiUrl}
          placeholder="https://wakapi.dev"
        />
        <SettingField
          icon={<Key size={18} />}
          label="Wakapi API Key"
          value={wakapiApiKey}
          onChange={setWakapiApiKey}
          placeholder="32d71971-91b9-4857-967b-2c578ff3f3cc"
          type="password"
        />

        {message && message.includes('Wakapi') && (
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            className={`flex items-center gap-2 p-4 rounded-xl ${
              message.includes('成功') || message.includes('✓') ? 'bg-black text-white' : 'bg-red-50 text-red-800 border border-red-200'
            }`}
          >
            {(message.includes('成功') || message.includes('✓')) && <CheckCircle2 size={16} />}
            <span className="text-sm font-medium">{message}</span>
          </motion.div>
        )}

        <div className="flex gap-3">
          <button
            onClick={handleTestWakapi}
            disabled={testingWakapi || !wakapiUrl || !wakapiApiKey}
            className="flex-1 border border-[#E8E8ED] bg-white hover:bg-[#F5F5F7] disabled:bg-[#F9F9FB] text-black font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {testingWakapi ? '测试中...' : '测试连接'}
          </button>
          <button
            onClick={handleSaveWakapi}
            disabled={loading}
            className="flex-1 bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {loading ? '保存中...' : '保存 Wakapi'}
          </button>
        </div>
      </div>

      {/* Gitea 集成 */}
      <div className="apple-card p-8 space-y-6">
        <div>
          <h2 className="text-xl font-medium flex items-center gap-2 mb-2">
            <GitBranch size={20} /> Gitea 集成
          </h2>
          <p className="text-sm text-[#86868B]">
            连接 Gitea 以在主页显示代码仓库统计（可选）
          </p>
        </div>

        <SettingField
          icon={<Globe size={18} />}
          label="Gitea URL"
          value={giteaUrl}
          onChange={setGiteaUrl}
          placeholder="https://gitea.stellaflux.cn"
        />
        <SettingField
          icon={<Key size={18} />}
          label="Gitea Token"
          value={giteaToken}
          onChange={setGiteaToken}
          placeholder="7857602b4c194508b65baa5072dbe2932f6d409a"
          type="password"
        />

        {message && message.includes('Gitea') && (
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            className={`flex items-center gap-2 p-4 rounded-xl ${
              message.includes('成功') || message.includes('✓') ? 'bg-black text-white' : 'bg-red-50 text-red-800 border border-red-200'
            }`}
          >
            {(message.includes('成功') || message.includes('✓')) && <CheckCircle2 size={16} />}
            <span className="text-sm font-medium">{message}</span>
          </motion.div>
        )}

        <div className="flex gap-3">
          <button
            onClick={handleTestGitea}
            disabled={testingGitea || !giteaUrl || !giteaToken}
            className="flex-1 border border-[#E8E8ED] bg-white hover:bg-[#F5F5F7] disabled:bg-[#F9F9FB] text-black font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {testingGitea ? '测试中...' : '测试连接'}
          </button>
          <button
            onClick={handleSaveGitea}
            disabled={loading}
            className="flex-1 bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {loading ? '保存中...' : '保存 Gitea'}
          </button>
        </div>
      </div>
    </div>
  )
}
