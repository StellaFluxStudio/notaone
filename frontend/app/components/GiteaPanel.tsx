'use client'

import { useEffect, useState } from 'react'
import { motion } from 'framer-motion'
import { invoke } from '@tauri-apps/api/core'
import { GitBranch, GitCommit, Star, GitFork, AlertCircle, Activity, Calendar, TrendingUp, Code, Zap, RefreshCw } from 'lucide-react'
import { Config, GiteaStats, GiteaRepository, GiteaActivity, RepoStats } from '../types'

export function GiteaPanel({ onDataReady }: { onDataReady?: (data: unknown) => void }) {
  const [stats, setStats] = useState<GiteaStats | null>(null)
  const [loading, setLoading] = useState(true)
  const [refreshing, setRefreshing] = useState(false)
  const [error, setError] = useState<string | null>(null)
  const [provider, setProvider] = useState<'gitea' | 'github'>('gitea')

  useEffect(() => {
    loadGiteaStats()
  }, [])

  const loadGiteaStats = async (forceRefresh = false) => {
    if (forceRefresh) {
      setRefreshing(true)
    } else {
      setLoading(true)
    }
    setError(null)
    try {
      const config = await invoke<Config | null>('get_config')
      const currentProvider = (config?.code_host_provider as 'gitea' | 'github') || (config?.github_token ? 'github' : 'gitea')
      setProvider(currentProvider)
      const data = await invoke<GiteaStats>('get_gitea_stats', { forceRefresh })
      setStats(data)
      onDataReady?.({ provider: currentProvider, stats: data })
    } catch (err) {
      setError(String(err))
    } finally {
      setLoading(false)
      setRefreshing(false)
    }
  }

  const handleRefresh = () => {
    loadGiteaStats(true)
  }

  if (loading) {
    return (
      <div className="flex items-center justify-center h-96">
        <div className="text-[#86868B]">加载 Gitea 数据中...</div>
      </div>
    )
  }

  if (error) {
    return (
      <div className="max-w-5xl mx-auto">
        <div className="apple-card p-8">
          <div className="flex items-center gap-3 text-red-600">
            <AlertCircle size={24} />
            <div>
              <h3 className="font-medium">无法加载 {provider === 'github' ? 'GitHub' : 'Gitea'} 数据</h3>
              <p className="text-sm text-[#86868B] mt-1">{error}</p>
              <p className="text-sm text-[#86868B] mt-2">
                请在设置中配置 {provider === 'github' ? 'GitHub Token' : 'Gitea URL 和 Token'}
              </p>
            </div>
          </div>
        </div>
      </div>
    )
  }

  if (!stats) {
    return null
  }

  const formatDate = (dateStr: string) => {
    try {
      return new Date(dateStr).toLocaleDateString('zh-CN', {
        month: 'short',
        day: 'numeric',
        hour: '2-digit',
        minute: '2-digit',
      })
    } catch {
      return dateStr
    }
  }

  const getActivityIcon = (opType: string) => {
    switch (opType) {
      case 'commit_repo':
        return <GitCommit size={16} />
      case 'create_repo':
        return <GitBranch size={16} />
      case 'star_repo':
        return <Star size={16} />
      default:
        return <Activity size={16} />
    }
  }

  const getActivityText = (activity: GiteaActivity) => {
    switch (activity.op_type) {
      case 'commit_repo':
        return `提交到 ${activity.repo?.name || '仓库'}`
      case 'create_repo':
        return `创建了 ${activity.repo?.name || '仓库'}`
      case 'star_repo':
        return `收藏了 ${activity.repo?.name || '仓库'}`
      default:
        return activity.op_type
    }
  }

  return (
    <div className="max-w-6xl mx-auto space-y-8">
      <div className="flex items-center justify-between">
        <div>
          <h1 className="text-4xl font-serif font-medium mb-4">代码仓库</h1>
          <p className="text-[#86868B] mb-8">{provider === 'github' ? 'GitHub' : 'Gitea'} 贡献统计与仓库概览</p>
        </div>
        <button
          onClick={handleRefresh}
          disabled={refreshing}
          className="flex items-center gap-2 px-4 py-2 rounded-xl border border-[#E8E8ED] bg-white hover:bg-[#F5F5F7] disabled:bg-[#F9F9FB] disabled:cursor-not-allowed transition-all"
        >
          <RefreshCw size={16} className={refreshing ? 'animate-spin' : ''} />
          <span className="text-sm font-medium">{refreshing ? '刷新中...' : '刷新数据'}</span>
        </button>
      </div>

      {/* 统计卡片 */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-6">
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          className="apple-card p-6"
        >
          <div className="flex items-center gap-3 mb-2">
            <div className="w-10 h-10 rounded-full bg-purple-100 flex items-center justify-center">
              <GitBranch size={20} className="text-purple-600" />
            </div>
            <div>
              <div className="text-3xl font-semibold">{stats.total_repos}</div>
              <div className="text-sm text-[#86868B]">仓库总数</div>
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.1 }}
          className="apple-card p-6"
        >
          <div className="flex items-center gap-3 mb-2">
            <div className="w-10 h-10 rounded-full bg-green-100 flex items-center justify-center">
              <GitCommit size={20} className="text-green-600" />
            </div>
            <div>
              <div className="text-3xl font-semibold">{stats.total_commits_week}</div>
              <div className="text-sm text-[#86868B]">本周提交</div>
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.2 }}
          className="apple-card p-6"
        >
          <div className="flex items-center gap-3 mb-2">
            <div className="w-10 h-10 rounded-full bg-blue-100 flex items-center justify-center">
              <Code size={20} className="text-blue-600" />
            </div>
            <div>
              <div className="text-3xl font-semibold">
                {(stats.total_additions_week + stats.total_deletions_week).toLocaleString()}
              </div>
              <div className="text-sm text-[#86868B]">本周代码变更</div>
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.3 }}
          className="apple-card p-6"
        >
          <div className="flex items-center gap-3 mb-2">
            <div className="w-10 h-10 rounded-full bg-orange-100 flex items-center justify-center">
              <Activity size={20} className="text-orange-600" />
            </div>
            <div>
              <div className="text-3xl font-semibold">{stats.active_days_week}</div>
              <div className="text-sm text-[#86868B]">活跃天数</div>
            </div>
          </div>
        </motion.div>
      </div>

      {/* 效率指标 */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-6">
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.4 }}
          className="apple-card p-6"
        >
          <div className="flex items-center gap-3 mb-4">
            <div className="w-10 h-10 rounded-full bg-indigo-100 flex items-center justify-center">
              <TrendingUp size={20} className="text-indigo-600" />
            </div>
            <h3 className="font-medium">效率指标</h3>
          </div>
          <div className="space-y-3">
            <div className="flex justify-between items-center">
              <span className="text-sm text-[#86868B]">日均提交</span>
              <span className="font-semibold">{stats.commits_per_day.toFixed(1)} 次</span>
            </div>
            <div className="flex justify-between items-center">
              <span className="text-sm text-[#86868B]">单次提交代码量</span>
              <span className="font-semibold">{stats.lines_per_commit.toFixed(0)} 行</span>
            </div>
            <div className="flex justify-between items-center">
              <span className="text-sm text-[#86868B]">本周新增</span>
              <span className="font-semibold text-green-600">+{stats.total_additions_week.toLocaleString()}</span>
            </div>
            <div className="flex justify-between items-center">
              <span className="text-sm text-[#86868B]">本周删除</span>
              <span className="font-semibold text-red-600">-{stats.total_deletions_week.toLocaleString()}</span>
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ delay: 0.5 }}
          className="apple-card p-6"
        >
          <div className="flex items-center gap-3 mb-4">
            <div className="w-10 h-10 rounded-full bg-pink-100 flex items-center justify-center">
              <Zap size={20} className="text-pink-600" />
            </div>
            <h3 className="font-medium">本周活跃仓库</h3>
          </div>
          <div className="space-y-2">
            {stats.repo_stats.slice(0, 4).map((repo: RepoStats) => (
              <div key={repo.repo_full_name} className="flex justify-between items-center">
                <span className="text-sm text-[#86868B] truncate flex-1">{repo.repo_name}</span>
                <span className="font-semibold text-sm ml-2">{repo.commits_week} 次</span>
              </div>
            ))}
            {stats.repo_stats.length === 0 && (
              <div className="text-sm text-[#86868B]">本周暂无提交</div>
            )}
          </div>
        </motion.div>
      </div>

      {/* 仓库代码量统计 */}
      {stats.repo_stats.length > 0 && (
        <div className="apple-card p-8">
          <h2 className="text-xl font-medium mb-6 flex items-center gap-2">
            <Code size={20} />
            仓库代码量统计（本周）
          </h2>
          <div className="space-y-4">
            {stats.repo_stats.map((repo: RepoStats) => (
              <motion.div
                key={repo.repo_full_name}
                initial={{ opacity: 0, x: -20 }}
                animate={{ opacity: 1, x: 0 }}
                className="border border-[#E8E8ED] rounded-xl p-4"
              >
                <div className="flex items-start justify-between mb-3">
                  <div>
                    <h3 className="font-medium">{repo.repo_name}</h3>
                    <p className="text-xs text-[#86868B] mt-1">{repo.repo_full_name}</p>
                  </div>
                  <div className="text-right">
                    <div className="text-sm font-medium">{repo.commits_week} 次提交</div>
                    {repo.last_commit_date && (
                      <div className="text-xs text-[#86868B] mt-1">
                        {formatDate(repo.last_commit_date)}
                      </div>
                    )}
                  </div>
                </div>
                <div className="grid grid-cols-3 gap-4 text-sm">
                  <div>
                    <div className="text-[#86868B]">新增</div>
                    <div className="font-semibold text-green-600">+{repo.additions_week.toLocaleString()}</div>
                  </div>
                  <div>
                    <div className="text-[#86868B]">删除</div>
                    <div className="font-semibold text-red-600">-{repo.deletions_week.toLocaleString()}</div>
                  </div>
                  <div>
                    <div className="text-[#86868B]">总变更</div>
                    <div className="font-semibold">{repo.total_changes_week.toLocaleString()}</div>
                  </div>
                </div>
              </motion.div>
            ))}
          </div>
        </div>
      )}

      {/* 主要仓库 */}
      <div className="apple-card p-8">
        <h2 className="text-xl font-medium mb-6 flex items-center gap-2">
          <GitBranch size={20} />
          主要仓库
        </h2>
        <div className="space-y-4">
          {stats.top_repos.map((repo: GiteaRepository) => (
            <motion.div
              key={repo.id}
              initial={{ opacity: 0, x: -20 }}
              animate={{ opacity: 1, x: 0 }}
              className="border border-[#E8E8ED] rounded-xl p-4 hover:border-[#86868B] transition-colors"
            >
              <div className="flex items-start justify-between">
                <div className="flex-1">
                  <div className="flex items-center gap-2 mb-2">
                    <h3 className="font-medium">{repo.name}</h3>
                    {repo.private && (
                      <span className="text-xs px-2 py-0.5 bg-[#F5F5F7] text-[#86868B] rounded">
                        私有
                      </span>
                    )}
                    {repo.language && (
                      <span className="text-xs px-2 py-0.5 bg-purple-50 text-purple-600 rounded">
                        {repo.language}
                      </span>
                    )}
                  </div>
                  {repo.description && (
                    <p className="text-sm text-[#86868B] mb-3">{repo.description}</p>
                  )}
                  <div className="flex items-center gap-4 text-sm text-[#86868B]">
                    <span className="flex items-center gap-1">
                      <Star size={14} />
                      {repo.stars_count}
                    </span>
                    <span className="flex items-center gap-1">
                      <GitFork size={14} />
                      {repo.forks_count}
                    </span>
                    <span className="flex items-center gap-1">
                      <AlertCircle size={14} />
                      {repo.open_issues_count} issues
                    </span>
                    <span className="flex items-center gap-1">
                      <Calendar size={14} />
                      {formatDate(repo.updated_at)}
                    </span>
                  </div>
                </div>
              </div>
            </motion.div>
          ))}
        </div>
      </div>

      {/* 最近活动 */}
      <div className="apple-card p-8">
        <h2 className="text-xl font-medium mb-6 flex items-center gap-2">
          <Activity size={20} />
          最近活动
        </h2>
        <div className="space-y-3">
          {stats.recent_activities.slice(0, 10).map((activity: GiteaActivity) => (
            <motion.div
              key={activity.id}
              initial={{ opacity: 0, x: -20 }}
              animate={{ opacity: 1, x: 0 }}
              className="flex items-center gap-3 p-3 rounded-lg hover:bg-[#F5F5F7] transition-colors"
            >
              <div className="w-8 h-8 rounded-full bg-[#F5F5F7] flex items-center justify-center text-[#86868B]">
                {getActivityIcon(activity.op_type)}
              </div>
              <div className="flex-1">
                <div className="text-sm font-medium">{getActivityText(activity)}</div>
                <div className="text-xs text-[#86868B]">{formatDate(activity.created)}</div>
              </div>
            </motion.div>
          ))}
        </div>
      </div>

      {/* 贡献热力图 */}
      {stats.heatmap.length > 0 && (
        <div className="apple-card p-8">
          <h2 className="text-xl font-medium mb-6 flex items-center gap-2">
            <Calendar size={20} />
            贡献热力图
          </h2>
          <div className="text-sm text-[#86868B] mb-4">
            最近 {stats.heatmap.length} 个活跃时段
          </div>
          <div className="grid grid-cols-7 gap-2">
            {stats.heatmap.slice(-49).map((point, idx) => {
              const intensity = Math.min(point.contributions / 5, 1)
              const bgColor = intensity === 0 
                ? 'bg-[#F5F5F7]' 
                : `bg-green-${Math.ceil(intensity * 6)}00`
              return (
                <div
                  key={idx}
                  className={`h-8 rounded ${bgColor} flex items-center justify-center text-xs`}
                  title={`${point.contributions} 次贡献`}
                  style={{
                    backgroundColor: intensity === 0 
                      ? '#F5F5F7' 
                      : `rgba(34, 197, 94, ${0.2 + intensity * 0.8})`
                  }}
                >
                  {point.contributions > 0 && (
                    <span className="text-white font-medium">{point.contributions}</span>
                  )}
                </div>
              )
            })}
          </div>
        </div>
      )}
    </div>
  )
}
