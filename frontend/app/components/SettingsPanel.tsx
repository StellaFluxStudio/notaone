import { useCallback, useEffect, useState } from 'react'
import { motion } from 'framer-motion'
import { CheckCircle2, FolderOpen, Globe, Key, Activity, GitBranch, Keyboard, Sparkles, Search } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { AssistantSettings, Config, WorkspaceConfig } from '../types'
import { SettingField } from './ui/SettingField'
import { ModelConfigManager } from './ModelConfigManager'

export function SettingsPanel() {
  const [workspaceDir, setWorkspaceDir] = useState('')
  const [resolvedDataDir, setResolvedDataDir] = useState('')
  const [resolvedSkillsDir, setResolvedSkillsDir] = useState('')
  const [assistantShortcut, setAssistantShortcut] = useState('CommandOrControl+Shift+Space')
  const [wakapiUrl, setWakapiUrl] = useState('')
  const [wakapiApiKey, setWakapiApiKey] = useState('')
  const [giteaUrl, setGiteaUrl] = useState('')
  const [giteaToken, setGiteaToken] = useState('')
  const [githubToken, setGithubToken] = useState('')
  const [gitlabUrl, setGitlabUrl] = useState('')
  const [gitlabToken, setGitlabToken] = useState('')
  const [codeHostProvider, setCodeHostProvider] = useState<'gitea' | 'github' | 'gitlab'>('gitea')
  const [bochaApiKey, setBochaApiKey] = useState('')
  const [loading, setLoading] = useState(false)
  const [testingWakapi, setTestingWakapi] = useState(false)
  const [testingGitea, setTestingGitea] = useState(false)
  const [testingGithub, setTestingGithub] = useState(false)
  const [testingGitlab, setTestingGitlab] = useState(false)
  const [message, setMessage] = useState('')

  const loadConfig = useCallback(async () => {
    try {
      const [config, workspace, assistant] = await Promise.all([
        invoke<Config | null>('get_config'),
        invoke<WorkspaceConfig>('get_workspace_config'),
        invoke<AssistantSettings>('get_assistant_settings'),
      ])
      if (config) {
        setWakapiUrl(config.wakapi_url || '')
        setWakapiApiKey(config.wakapi_api_key || '')
        setGiteaUrl(config.gitea_url || '')
        setGiteaToken(config.gitea_token || '')
        setGithubToken(config.github_token || '')
        setGitlabUrl(config.gitlab_url || '')
        setGitlabToken(config.gitlab_token || '')
        setCodeHostProvider((config.code_host_provider as 'gitea' | 'github' | 'gitlab') || 'gitea')
        setBochaApiKey(config.bocha_api_key || '')
      }
      setAssistantShortcut(assistant.shortcut || 'CommandOrControl+Shift+Space')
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
    if (!workspaceDir) {
      setMessage('请填写工作目录')
      return
    }
    setLoading(true)
    setMessage('')
    try {
      await invoke('set_workspace_directory', { workspaceDir })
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

  const handleSaveAssistantShortcut = async () => {
    setLoading(true)
    setMessage('')
    try {
      const result = await invoke<AssistantSettings>('update_assistant_shortcut', {
        shortcut: assistantShortcut,
      })
      setAssistantShortcut(result.shortcut)
      setMessage('全局助手快捷键已更新！')
    } catch (error) {
      setMessage(`快捷键保存失败: ${error}`)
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
      await invoke('update_code_host_config', {
        provider: codeHostProvider,
        giteaUrl: giteaUrl || null,
        giteaToken: giteaToken || null,
        githubToken: githubToken || null,
        gitlabUrl: gitlabUrl || null,
        gitlabToken: gitlabToken || null,
      })
      setMessage('代码仓库配置保存成功！')
    } catch (error) {
      setMessage(`代码仓库配置保存失败: ${error}`)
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

  const handleTestGithub = async () => {
    if (!githubToken) {
      setMessage('请先填写 GitHub Token')
      return
    }
    setTestingGithub(true)
    setMessage('')
    try {
      const result = await invoke<{ login: string }>('test_github_connection', {
        githubToken,
      })
      setMessage(`✓ GitHub 连接成功，用户: ${result.login}`)
    } catch (error) {
      setMessage(`✗ GitHub 连接失败: ${error}`)
    } finally {
      setTestingGithub(false)
    }
  }

  const handleTestGitlab = async () => {
    if (!gitlabUrl || !gitlabToken) {
      setMessage('请先填写 GitLab URL 和 Token')
      return
    }
    setTestingGitlab(true)
    setMessage('')
    try {
      const result = await invoke<{ login: string }>('test_gitlab_connection', {
        gitlabUrl,
        gitlabToken,
      })
      setMessage(`✓ GitLab 连接成功，用户: ${result.login}`)
    } catch (error) {
      setMessage(`✗ GitLab 连接失败: ${error}`)
    } finally {
      setTestingGitlab(false)
    }
  }

  const handleSaveBocha = async () => {
    setLoading(true)
    setMessage('')
    try {
      await invoke('update_bocha_config', {
        bochaApiKey: bochaApiKey || null,
      })
      setMessage('Bocha 配置保存成功！')
    } catch (error) {
      setMessage(`Bocha 配置保存失败: ${error}`)
    } finally {
      setLoading(false)
    }
  }

  return (
    <div className="max-w-3xl mx-auto space-y-8">
      <div>
        <h1 className="text-4xl font-serif font-medium mb-4">设置</h1>
        <p className="text-[#86868B] mb-8">配置 AI 接口、凭证与工作目录</p>
      </div>

      {/* 模型配置管理 */}
      <ModelConfigManager />

      {/* 工作目录配置 */}
      <div className="apple-card p-8 space-y-6">
        <h2 className="text-xl font-medium flex items-center gap-2">
          <FolderOpen size={20} /> 工作目录配置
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
          {loading ? '保存中...' : '保存工作目录'}
        </button>
      </div>

      <div className="apple-card p-8 space-y-6">
        <div>
          <h2 className="text-xl font-medium flex items-center gap-2 mb-2">
            <Sparkles size={20} /> 全局助手
          </h2>
          <p className="text-sm text-[#86868B]">
            用全局快捷键呼出灰黑半透明助手弹窗，直接开始问答
          </p>
        </div>

        <SettingField
          icon={<Keyboard size={18} />}
          label="呼出快捷键"
          value={assistantShortcut}
          onChange={setAssistantShortcut}
          placeholder="CommandOrControl+Shift+Space"
        />

        <div className="rounded-xl border border-[#E8E8ED] bg-[#F9F9FB] px-4 py-3 text-xs text-[#86868B] space-y-1">
          <p>格式示例: `CommandOrControl+Shift+Space`、`Alt+Space`</p>
          <p>保存后立即生效，按下快捷键可显示或隐藏助手弹窗</p>
        </div>

        {message && (message.includes('快捷键') || message.includes('全局助手')) && (
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            className={`flex items-center gap-2 p-4 rounded-xl ${
              message.includes('已更新') || message.includes('成功') ? 'bg-black text-white' : 'bg-red-50 text-red-800 border border-red-200'
            }`}
          >
            {(message.includes('已更新') || message.includes('成功')) && <CheckCircle2 size={16} />}
            <span className="text-sm font-medium">{message}</span>
          </motion.div>
        )}

        <div className="flex gap-3">
          <button
            onClick={() => invoke('toggle_assistant_window')}
            className="flex-1 border border-[#E8E8ED] bg-white hover:bg-[#F5F5F7] text-black font-medium py-4 rounded-xl transition-all"
          >
            预览弹窗
          </button>
          <button
            onClick={handleSaveAssistantShortcut}
            disabled={loading}
            className="flex-1 bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {loading ? '保存中...' : '保存快捷键'}
          </button>
        </div>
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
          placeholder="输入你的 Wakapi API Key"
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

      {/* 代码仓库集成 */}
      <div className="apple-card p-8 space-y-6">
        <div>
          <h2 className="text-xl font-medium flex items-center gap-2 mb-2">
            <GitBranch size={20} /> 代码仓库集成
          </h2>
          <p className="text-sm text-[#86868B]">
            支持 Gitea、GitHub 与 GitLab，用于显示代码仓库统计（可选）
          </p>
        </div>

        <div className="grid grid-cols-3 gap-3 rounded-2xl bg-[#F9F9FB] p-2 border border-[#E8E8ED]">
          <button
            type="button"
            onClick={() => setCodeHostProvider('gitea')}
            className={`rounded-xl px-4 py-3 text-sm font-medium transition-colors ${codeHostProvider === 'gitea' ? 'bg-black text-white' : 'text-[#86868B] hover:text-black'}`}
          >
            Gitea
          </button>
          <button
            type="button"
            onClick={() => setCodeHostProvider('github')}
            className={`rounded-xl px-4 py-3 text-sm font-medium transition-colors ${codeHostProvider === 'github' ? 'bg-black text-white' : 'text-[#86868B] hover:text-black'}`}
          >
            GitHub
          </button>
          <button
            type="button"
            onClick={() => setCodeHostProvider('gitlab')}
            className={`rounded-xl px-4 py-3 text-sm font-medium transition-colors ${codeHostProvider === 'gitlab' ? 'bg-black text-white' : 'text-[#86868B] hover:text-black'}`}
          >
            GitLab
          </button>
        </div>

        {codeHostProvider === 'gitea' && (
          <>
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
              placeholder="输入你的 Gitea Token"
              type="password"
            />
          </>
        )}

        {codeHostProvider === 'github' && (
          <SettingField
            icon={<Key size={18} />}
            label="GitHub Token"
            value={githubToken}
            onChange={setGithubToken}
            placeholder="输入你的 GitHub Token"
            type="password"
          />
        )}

        {codeHostProvider === 'gitlab' && (
          <>
            <SettingField
              icon={<Globe size={18} />}
              label="GitLab URL"
              value={gitlabUrl}
              onChange={setGitlabUrl}
              placeholder="https://gitlab.com"
            />
            <SettingField
              icon={<Key size={18} />}
              label="GitLab Token"
              value={gitlabToken}
              onChange={setGitlabToken}
              placeholder="输入你的 GitLab Token"
              type="password"
            />
          </>
        )}

        {message && (message.includes('Gitea') || message.includes('GitHub') || message.includes('GitLab') || message.includes('代码仓库')) && (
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
            onClick={
              codeHostProvider === 'github' 
                ? handleTestGithub 
                : codeHostProvider === 'gitlab' 
                ? handleTestGitlab 
                : handleTestGitea
            }
            disabled={
              codeHostProvider === 'github' 
                ? (testingGithub || !githubToken) 
                : codeHostProvider === 'gitlab'
                ? (testingGitlab || !gitlabUrl || !gitlabToken)
                : (testingGitea || !giteaUrl || !giteaToken)
            }
            className="flex-1 border border-[#E8E8ED] bg-white hover:bg-[#F5F5F7] disabled:bg-[#F9F9FB] text-black font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {(testingGitea || testingGithub || testingGitlab) ? '测试中...' : '测试连接'}
          </button>
          <button
            onClick={handleSaveGitea}
            disabled={loading}
            className="flex-1 bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
          >
            {loading ? '保存中...' : '保存代码仓库配置'}
          </button>
        </div>
      </div>

      {/* Bocha 集成 */}
      <div className="apple-card p-8 space-y-6">
        <div>
          <h2 className="text-xl font-medium flex items-center gap-2 mb-2">
            <Search size={20} /> Bocha AI 搜索
          </h2>
          <p className="text-sm text-[#86868B]">
            配置博查 AI 搜索引擎 API Key，用于全网搜索功能（可选）
          </p>
        </div>

        <SettingField
          icon={<Key size={18} />}
          label="Bocha API Key"
          value={bochaApiKey}
          onChange={setBochaApiKey}
          placeholder="输入你的 Bocha API Key"
          type="password"
        />

        <div className="rounded-xl border border-[#E8E8ED] bg-[#F9F9FB] px-4 py-3 text-xs text-[#86868B] space-y-1">
          <p>前往 <a href="https://open.bocha.cn" target="_blank" rel="noopener noreferrer" className="text-blue-600 hover:underline">https://open.bocha.cn</a> 获取 API Key</p>
          <p>配置后可在对话中使用 bocha-search skill 进行全网搜索</p>
        </div>

        {message && message.includes('Bocha') && (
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
          onClick={handleSaveBocha}
          disabled={loading}
          className="w-full bg-black hover:bg-[#1D1D1F] disabled:bg-[#86868B] text-white font-medium py-4 rounded-xl transition-all disabled:cursor-not-allowed"
        >
          {loading ? '保存中...' : '保存 Bocha'}
        </button>
      </div>

      {/* Footer Branding */}
      <div className="flex items-center justify-center pt-16 pb-24 gap-4 opacity-30 hover:opacity-100 transition-opacity duration-500">
        <img 
          src="/assets/logo.png" 
          alt="Logo" 
          className="w-10 h-10 object-contain" 
        />
        <p className="text-[14px] font-medium tracking-widest text-black">
          MADE BY STELLAFLUX
        </p>
      </div>
    </div>
  )
}
