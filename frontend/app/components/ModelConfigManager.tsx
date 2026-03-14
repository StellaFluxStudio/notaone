import { useCallback, useEffect, useState } from 'react'
import { motion, AnimatePresence } from 'framer-motion'
import { CheckCircle2, Cpu, Globe, Key, Plus, Trash2, Edit2, Check } from 'lucide-react'
import { invoke } from '@tauri-apps/api/core'
import { ModelConfig } from '../types'
import { SettingField } from './ui/SettingField'

export function ModelConfigManager() {
  const [configs, setConfigs] = useState<ModelConfig[]>([])
  const [activeConfigId, setActiveConfigId] = useState<number | null>(null)
  const [isAdding, setIsAdding] = useState(false)
  const [editingId, setEditingId] = useState<number | null>(null)
  const [message, setMessage] = useState('')
  
  // Form state
  const [formName, setFormName] = useState('')
  const [formApiType, setFormApiType] = useState('openai')
  const [formBaseUrl, setFormBaseUrl] = useState('')
  const [formModel, setFormModel] = useState('')
  const [formApiKey, setFormApiKey] = useState('')

  const loadConfigs = useCallback(async () => {
    try {
      const [configsList, activeConfig] = await Promise.all([
        invoke<ModelConfig[]>('list_model_configs'),
        invoke<ModelConfig | null>('get_active_model_config'),
      ])
      setConfigs(configsList)
      setActiveConfigId(activeConfig?.id || null)
    } catch (error) {
      setMessage(`加载配置失败: ${error}`)
    }
  }, [])

  useEffect(() => {
    loadConfigs()
  }, [loadConfigs])

  const resetForm = () => {
    setFormName('')
    setFormApiType('openai')
    setFormBaseUrl('')
    setFormModel('')
    setFormApiKey('')
    setIsAdding(false)
    setEditingId(null)
  }

  const handleAdd = () => {
    setFormName('')
    setFormApiType('openai')
    setFormBaseUrl('')
    setFormModel('')
    setFormApiKey('')
    setEditingId(null)
    setIsAdding(true)
  }

  const handleEdit = (config: ModelConfig) => {
    setEditingId(config.id)
    setIsAdding(false)
    setFormName(config.name)
    setFormApiType(config.api_type)
    setFormBaseUrl(config.base_url)
    setFormModel(config.model)
    setFormApiKey(config.api_key)
  }

  const handleSave = async () => {
    if (!formName || !formApiType || !formBaseUrl || !formModel || !formApiKey) {
      setMessage('请填写所有字段')
      return
    }

    setMessage('')
    try {
      if (editingId !== null) {
        await invoke('update_model_config', {
          id: editingId,
          name: formName,
          apiType: formApiType,
          baseUrl: formBaseUrl,
          model: formModel,
          apiKey: formApiKey,
        })
        setMessage('配置更新成功！')
      } else {
        await invoke('create_model_config', {
          name: formName,
          apiType: formApiType,
          baseUrl: formBaseUrl,
          model: formModel,
          apiKey: formApiKey,
        })
        setMessage('配置创建成功！')
      }
      await loadConfigs()
      resetForm()
      setTimeout(() => setMessage(''), 3000)
    } catch (error) {
      setMessage(`保存失败: ${error}`)
    }
  }

  const handleDelete = async (id: number) => {
    if (!confirm('确定要删除这个配置吗？')) return
    
    setMessage('')
    try {
      await invoke('delete_model_config', { id })
      setMessage('配置删除成功！')
      await loadConfigs()
      setTimeout(() => setMessage(''), 3000)
    } catch (error) {
      setMessage(`删除失败: ${error}`)
    }
  }

  const handleSetActive = async (id: number) => {
    setMessage('')
    try {
      await invoke('set_active_model_config', { configId: id })
      setActiveConfigId(id)
      setMessage('已切换激活配置！')
      setTimeout(() => setMessage(''), 3000)
    } catch (error) {
      setMessage(`切换失败: ${error}`)
    }
  }

  return (
    <div className="apple-card p-8 space-y-6">
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-xl font-medium flex items-center gap-2">
            <Cpu size={20} /> 模型配置管理
          </h2>
          <p className="text-sm text-[#86868B] mt-1">
            保存多个模型配置，快速切换使用
          </p>
        </div>
        <button
          onClick={handleAdd}
          className="flex items-center gap-2 px-4 py-2 bg-black hover:bg-[#1D1D1F] text-white rounded-lg transition-all"
        >
          <Plus size={16} />
          添加配置
        </button>
      </div>

      {/* Message */}
      <AnimatePresence>
        {message && (
          <motion.div
            initial={{ opacity: 0, scale: 0.95 }}
            animate={{ opacity: 1, scale: 1 }}
            exit={{ opacity: 0, scale: 0.95 }}
            className={`flex items-center gap-2 p-4 rounded-xl ${
              message.includes('成功') || message.includes('已切换')
                ? 'bg-black text-white'
                : 'bg-red-50 text-red-800 border border-red-200'
            }`}
          >
            {(message.includes('成功') || message.includes('已切换')) && <CheckCircle2 size={16} />}
            <span className="text-sm font-medium">{message}</span>
          </motion.div>
        )}
      </AnimatePresence>

      {/* Config List */}
      <div className="space-y-3">
        {configs.map((config) => (
          <motion.div
            key={config.id}
            initial={{ opacity: 0, y: 10 }}
            animate={{ opacity: 1, y: 0 }}
            className={`p-4 rounded-xl border-2 transition-all ${
              activeConfigId === config.id
                ? 'border-black bg-[#F9F9FB]'
                : 'border-[#E8E8ED] bg-white hover:border-[#D1D1D6]'
            }`}
          >
            <div className="flex items-start justify-between">
              <div className="flex-1">
                <div className="flex items-center gap-2 mb-2">
                  <h3 className="font-medium">{config.name}</h3>
                  {activeConfigId === config.id && (
                    <span className="px-2 py-0.5 bg-black text-white text-xs rounded-full">
                      激活中
                    </span>
                  )}
                  <span className="px-2 py-0.5 bg-[#F5F5F7] text-[#86868B] text-xs rounded-full">
                    {config.api_type === 'openai' && 'OpenAI'}
                    {config.api_type === 'anthropic' && 'Claude'}
                    {config.api_type === 'google' && 'Gemini'}
                  </span>
                </div>
                <div className="text-sm text-[#86868B] space-y-1">
                  <p>模型: {config.model}</p>
                  <p>URL: {config.base_url}</p>
                </div>
              </div>
              <div className="flex items-center gap-2">
                {activeConfigId !== config.id && (
                  <button
                    onClick={() => handleSetActive(config.id)}
                    className="p-2 hover:bg-[#F5F5F7] rounded-lg transition-all"
                    title="设为激活"
                  >
                    <Check size={18} />
                  </button>
                )}
                <button
                  onClick={() => handleEdit(config)}
                  className="p-2 hover:bg-[#F5F5F7] rounded-lg transition-all"
                  title="编辑"
                >
                  <Edit2 size={18} />
                </button>
                <button
                  onClick={() => handleDelete(config.id)}
                  className="p-2 hover:bg-red-50 text-red-600 rounded-lg transition-all"
                  title="删除"
                >
                  <Trash2 size={18} />
                </button>
              </div>
            </div>
          </motion.div>
        ))}

        {configs.length === 0 && !isAdding && (
          <div className="text-center py-8 text-[#86868B]">
            <p>还没有保存的配置</p>
            <p className="text-sm mt-1">点击&ldquo;添加配置&rdquo;创建第一个</p>
          </div>
        )}
      </div>

      {/* Add/Edit Form */}
      <AnimatePresence>
        {(isAdding || editingId !== null) && (
          <motion.div
            initial={{ opacity: 0, height: 0 }}
            animate={{ opacity: 1, height: 'auto' }}
            exit={{ opacity: 0, height: 0 }}
            className="space-y-4 pt-4 border-t border-[#E8E8ED]"
          >
            <h3 className="font-medium">
              {editingId !== null ? '编辑配置' : '新建配置'}
            </h3>
            
            <SettingField
              icon={<Cpu size={18} />}
              label="配置名称"
              value={formName}
              onChange={setFormName}
              placeholder="例如: GPT-4, Claude, Qwen"
            />
            
            {/* API Type Selector */}
            <div className="space-y-2">
              <label className="flex items-center gap-2 text-sm font-medium text-[#1D1D1F]">
                <Cpu size={18} />
                API 类型
              </label>
              <select
                value={formApiType}
                onChange={(e) => setFormApiType(e.target.value)}
                className="w-full px-4 py-3 rounded-xl border border-[#E8E8ED] bg-white focus:outline-none focus:ring-2 focus:ring-black focus:border-transparent transition-all"
              >
                <option value="openai">OpenAI (兼容格式)</option>
                <option value="anthropic">Anthropic (Claude)</option>
                <option value="google">Google (Gemini)</option>
              </select>
              <p className="text-xs text-[#86868B] mt-1">
                {formApiType === 'openai' && '支持 OpenAI、DeepSeek、Qwen、OpenRouter 等'}
                {formApiType === 'anthropic' && '使用 Claude 原生 API 格式'}
                {formApiType === 'google' && '使用 Gemini 原生 API 格式'}
              </p>
            </div>
            
            <SettingField
              icon={<Globe size={18} />}
              label="Base URL"
              value={formBaseUrl}
              onChange={setFormBaseUrl}
              placeholder={
                formApiType === 'openai' ? 'https://api.openai.com/v1' :
                formApiType === 'anthropic' ? 'https://api.anthropic.com' :
                'https://generativelanguage.googleapis.com'
              }
            />
            <SettingField
              icon={<Cpu size={18} />}
              label="Model"
              value={formModel}
              onChange={setFormModel}
              placeholder={
                formApiType === 'openai' ? 'gpt-4' :
                formApiType === 'anthropic' ? 'claude-3-opus-20240229' :
                'gemini-pro'
              }
            />
            <SettingField
              icon={<Key size={18} />}
              label="API Key"
              value={formApiKey}
              onChange={setFormApiKey}
              placeholder="sk-..."
              type="password"
            />

            <div className="flex gap-3">
              <button
                onClick={resetForm}
                className="flex-1 border border-[#E8E8ED] bg-white hover:bg-[#F5F5F7] text-black font-medium py-3 rounded-xl transition-all"
              >
                取消
              </button>
              <button
                onClick={handleSave}
                className="flex-1 bg-black hover:bg-[#1D1D1F] text-white font-medium py-3 rounded-xl transition-all"
              >
                {editingId !== null ? '保存修改' : '创建配置'}
              </button>
            </div>
          </motion.div>
        )}
      </AnimatePresence>
    </div>
  )
}
