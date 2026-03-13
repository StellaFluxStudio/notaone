import { motion } from 'framer-motion'
import { Activity, ArrowRight, Clock3, FolderKanban, Sparkles, TrendingUp, Code, Zap, GitCommit } from 'lucide-react'
import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { TodoItem, WakapiAllTime, WakapiStats, GiteaStats } from '../types'

export function HomePanel({ onOpenTodos, isChatOpen }: { onOpenTodos: () => void, isChatOpen?: boolean }) {
  const [longTermTasks, setLongTermTasks] = useState<TodoItem[]>([])
  const [wakapiStats, setWakapiStats] = useState<WakapiStats | null>(null)
  const [wakapiAllTime, setWakapiAllTime] = useState<WakapiAllTime | null>(null)
  const [giteaStats, setGiteaStats] = useState<GiteaStats | null>(null)
  const [wakapiError, setWakapiError] = useState<string>('')

  useEffect(() => {
    const loadData = async () => {
      try {
        const [items, stats, allTime, gitea] = await Promise.all([
          invoke<TodoItem[]>('list_todos', { status: null, scope: 'long_term' }),
          invoke<WakapiStats>('get_wakapi_stats', { range: 'last_7_days' }).catch(() => null),
          invoke<WakapiAllTime>('get_wakapi_all_time').catch(() => null),
          invoke<GiteaStats>('get_gitea_stats').catch(() => null),
        ])

        setLongTermTasks(items.filter(t => !t.parent_id))
        setWakapiStats(stats)
        setWakapiAllTime(allTime)
        setGiteaStats(gitea)
        setWakapiError(stats ? '' : '未连接 Wakapi')
      } catch (error) {
        console.error('Failed to load dashboard data:', error)
        setWakapiError('数据暂不可用')
      }
    }
    loadData()
  }, [])

  const topLanguage = wakapiStats?.data.languages?.[0]
  const topProject = wakapiStats?.data.projects?.[0]
  const aiCategory = wakapiStats?.data.categories?.find(item => item.name.toLowerCase().includes('ai'))
  
  // Calculate combined metrics
  const codingHours = wakapiStats ? wakapiStats.data.total_seconds / 3600 : 0
  const totalAdditions = giteaStats?.total_additions_week || 0
  const totalDeletions = giteaStats?.total_deletions_week || 0
  const totalCodeLines = totalAdditions + totalDeletions
  const totalCommits = giteaStats?.total_commits_week || 0
  
  const linesPerHour = codingHours > 0 ? totalCodeLines / codingHours : 0
  const commitsPerHour = codingHours > 0 ? totalCommits / codingHours : 0
  const linesPerCommit = totalCommits > 0 ? totalCodeLines / totalCommits : 0
  const activeDaysMatch = giteaStats && wakapiStats ? 
    Math.min(giteaStats.active_days_week / 7, 1) : 0
  
  return (
    <div className={`w-full mx-auto flex flex-col gap-10 transition-all duration-500`}>
      <motion.header
        initial={{ opacity: 0, y: 15 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.8, ease: [0.16, 1, 0.3, 1] }}
        className="flex items-end justify-between"
      >
        <div>
          <p className="text-[#86868B] font-medium text-sm tracking-widest uppercase mb-2">
            {new Date().toLocaleDateString('en-US', { month: 'long', day: 'numeric', year: 'numeric' })}
          </p>
          <h1 className="text-5xl md:text-6xl font-serif font-medium tracking-tight text-[#1D1D1F]">Good morning.</h1>
        </div>
        <div className="hidden md:flex items-center gap-3 bg-white/50 backdrop-blur-md px-6 py-3 rounded-full border border-black/5 shadow-[0_2px_12px_rgba(0,0,0,0.03)] transition-colors">
          <Activity size={18} />
          <span className="text-sm font-medium">{wakapiStats ? 'Wakapi Connected' : 'Wakapi Optional'}</span>
        </div>
      </motion.header>

      <div className={`grid gap-6 w-full ${isChatOpen ? 'grid-cols-1' : 'grid-cols-1 md:grid-cols-12'}`}>
        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.1, ease: [0.16, 1, 0.3, 1] }}
          className={`${isChatOpen ? 'col-span-1' : 'col-span-1 md:col-span-8'} apple-card p-8 lg:p-10 relative overflow-hidden flex flex-col justify-between`}
        >
          <div className="absolute right-[-10%] top-[-20%] w-[60%] h-[150%] bg-gradient-to-bl from-purple-100 via-transparent to-transparent transform rotate-12 blur-3xl opacity-60 z-0 pointer-events-none" />
          
          <div className="relative z-10 w-full mb-8">
            <div className="flex flex-col md:flex-row justify-between items-start md:items-center gap-8">
              <div>
                <div className="flex items-center gap-2 text-[#86868B] mb-2 font-medium">
                  <Sparkles size={16} />
                  <span>Weekly Coding Time</span>
                </div>
                <div className="flex items-baseline gap-2">
                  <h2 className="text-6xl lg:text-7xl font-light font-serif tracking-tighter">
                    {wakapiStats ? wakapiStats.data.human_readable_total.replace(' hrs', 'h').replace(' mins', 'm') : '--'}
                  </h2>
                </div>
                <p className="mt-3 text-sm text-[#86868B] font-medium">
                  {wakapiStats ? `Daily average ${wakapiStats.data.human_readable_daily_average}` : wakapiError || '在设置中连接 Wakapi 后显示'}
                </p>
              </div>

              {wakapiStats && giteaStats && (
                <div className="flex gap-10 md:pr-4">
                  <div>
                    <div className="flex items-center gap-1.5 text-[#86868B] mb-1">
                      <TrendingUp size={14} className="text-purple-500" />
                      <span className="text-[10px] uppercase font-bold tracking-wider">Lines/h</span>
                    </div>
                    <div className="text-4xl font-serif tracking-tight text-[#1D1D1F]">
                      {linesPerHour > 0 ? linesPerHour.toFixed(0) : '--'}
                    </div>
                    <div className="text-[11px] text-[#86868B] font-medium mt-1">时均代码产出</div>
                  </div>
                  <div>
                    <div className="flex items-center gap-1.5 text-[#86868B] mb-1">
                      <GitCommit size={14} className="text-emerald-500" />
                      <span className="text-[10px] uppercase font-bold tracking-wider">Comm/h</span>
                    </div>
                    <div className="text-4xl font-serif tracking-tight text-[#1D1D1F]">
                      {commitsPerHour > 0 ? commitsPerHour.toFixed(2) : '--'}
                    </div>
                    <div className="text-[11px] text-[#86868B] font-medium mt-1">时均提交频次</div>
                  </div>
                </div>
              )}
            </div>
          </div>

          <div className="flex gap-8 lg:gap-12 mt-auto relative z-10 border-t border-[#E8E8ED]/60 pt-6 flex-wrap">
            <div>
              <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">Top Language</div>
              <div className="text-2xl font-medium tracking-tight">{topLanguage ? topLanguage.name : '--'}</div>
            </div>
            <div>
              <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">Top Project</div>
              <div className="text-2xl font-medium tracking-tight">{topProject ? topProject.name : '--'}</div>
            </div>
            <div className="hidden sm:block">
              <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">AI Coding</div>
              <div className="text-2xl font-medium tracking-tight">{aiCategory ? `${aiCategory.percent.toFixed(0)}%` : '--'}</div>
            </div>
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.2, ease: [0.16, 1, 0.3, 1] }}
          className={`${isChatOpen ? 'col-span-1' : 'col-span-1 md:col-span-4'} apple-card p-8 flex flex-col justify-between`}
        >
          <div className="flex flex-col xl:flex-row justify-between xl:items-start gap-6">
            <div>
              <div className="flex justify-between items-start mb-6">
                <div className="text-[#86868B] font-medium">Coding Snapshot</div>
              </div>
              <div className="flex flex-col gap-1">
                <h3 className="text-5xl font-light font-serif tracking-tighter">{wakapiAllTime?.data.text ?? '--'}</h3>
                <p className="text-sm text-[#86868B] font-medium">All-time tracked coding time</p>
              </div>
            </div>

            {wakapiStats && giteaStats && (
              <div className="flex gap-8 xl:flex-col xl:gap-6 pt-2 xl:pt-14">
                <div>
                  <div className="flex items-center gap-1.5 text-[#86868B] mb-1">
                    <Activity size={14} className="text-orange-500" />
                    <span className="text-[10px] uppercase font-bold tracking-wider">Active</span>
                  </div>
                  <div className="text-3xl font-serif tracking-tight text-[#1D1D1F]">
                    {giteaStats.active_days_week}<span className="text-lg text-[#86868B] ml-0.5">d</span>
                  </div>
                  <div className="text-[11px] text-[#86868B] font-medium mt-1">本周活跃天数</div>
                </div>
                <div>
                  <div className="flex items-center gap-1.5 text-[#86868B] mb-1">
                    <Code size={14} className="text-blue-500" />
                    <span className="text-[10px] uppercase font-bold tracking-wider">Total</span>
                  </div>
                  <div className="text-3xl font-serif tracking-tight text-[#1D1D1F]">
                    {totalCommits}
                  </div>
                  <div className="text-[11px] text-[#86868B] font-medium mt-1">本周总提交数</div>
                </div>
              </div>
            )}
          </div>
          
          {wakapiStats && giteaStats && (
            <div className="mt-8 pt-6 border-t border-[#E8E8ED]/60 flex items-center justify-between">
              <div>
                <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">Patch Size</div>
                <div className="flex items-baseline gap-1">
                  <span className="text-2xl font-medium tracking-tight text-[#1D1D1F]">{linesPerCommit > 0 ? linesPerCommit.toFixed(0) : '--'}</span>
                  <span className="text-[10px] text-[#86868B]">Lines/Commit</span>
                </div>
              </div>
              <div className="w-10 h-10 rounded-full bg-blue-50 flex items-center justify-center">
                <Code size={18} className="text-blue-500" />
              </div>
            </div>
          )}

          <div className="flex gap-2 flex-wrap mt-6">
            {(wakapiStats?.data.languages?.slice(0, 5).map(item => item.name) ?? ['Wakapi', 'Python', 'Rust']).map((tag, idx) => (
              <span key={idx} className="text-[11px] px-3 py-1 bg-[#F5F5F7] text-[#1D1D1F] rounded-full font-medium tracking-wide">
                {tag}
              </span>
            ))}
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.3, ease: [0.16, 1, 0.3, 1] }}
          className={`${isChatOpen ? 'col-span-1' : 'col-span-1 lg:col-span-7'} apple-card p-10`}
        >
          <div className="flex justify-between items-center mb-8">
            <h3 className="text-xl font-medium text-[#1D1D1F]">长期任务进度</h3>
            <button
              onClick={onOpenTodos}
              className="text-[#86868B] hover:text-black transition-colors font-medium text-sm flex items-center gap-1"
            >
              查看全部 <ArrowRight size={14} />
            </button>
          </div>
          
          {longTermTasks.length === 0 ? (
            <div className="text-center text-[#86868B] py-8">
              暂无长期任务
            </div>
          ) : (
            <div className="space-y-6">
              {longTermTasks.slice(0, 3).map(task => (
                <div key={task.id} className="space-y-2">
                  <div className="flex items-center justify-between">
                    <h4 className="font-medium text-[#1D1D1F]">{task.title}</h4>
                    <span className="text-sm font-medium text-[#86868B]">
                      {task.progress?.toFixed(0) ?? 0}%
                    </span>
                  </div>
                  <div className="w-full bg-[#F5F5F7] rounded-full h-2">
                    <div 
                      className="bg-black h-2 rounded-full transition-all duration-500"
                      style={{ width: `${task.progress ?? 0}%` }}
                    />
                  </div>
                  {task.description && (
                    <p className="text-xs text-[#86868B]">{task.description}</p>
                  )}
                </div>
              ))}
            </div>
          )}
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.4, ease: [0.16, 1, 0.3, 1] }}
          className={`${isChatOpen ? 'col-span-1 hidden sm:flex' : 'col-span-1 lg:col-span-5 hidden lg:flex'} apple-card p-10 flex-col justify-center bg-black text-white relative`}
        >
          <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(255,255,255,0.1)_0%,transparent_70%)] pointer-events-none" />
          
          <div className="flex flex-col md:flex-row w-full h-full gap-8 z-10 items-center justify-between">
            {/* Left side: Focus Project */}
            <div className="flex flex-col justify-center flex-1 w-full text-left">
              <div className="flex items-center gap-2 mb-4 text-[#86868B] uppercase tracking-wider text-xs font-bold">
                <Clock3 size={14} /> Recent Focus
              </div>
              <h3 className="font-serif text-3xl font-light mb-3 text-white">
                {topProject ? topProject.text : 'Connect Wakapi'}
              </h3>
              <p className="text-[#86868B] text-sm font-medium line-clamp-2">
                {topProject ? topProject.name : 'No project data'}
              </p>
            </div>

            {/* Right side: Codebase Operations (+/- Ratio) */}
            {wakapiStats && giteaStats && (
              <div className="flex flex-col justify-center w-full md:w-auto md:min-w-[180px] shrink-0 border-t md:border-t-0 md:border-l border-white/10 pt-6 md:pt-0 md:pl-8">
                <div className="flex items-center gap-2 text-[#86868B] uppercase tracking-wider text-[10px] font-bold mb-3">
                  <Activity size={12} className="text-orange-400" /> +/- Ratio
                </div>
                <div className="flex flex-col gap-2">
                  <div className="text-2xl font-mono tracking-tight font-medium flex items-center">
                    <span className="text-emerald-400">+{totalAdditions > 999 ? (totalAdditions/1000).toFixed(1)+'k' : totalAdditions}</span>
                    <span className="text-[#86868B] mx-2">/</span>
                    <span className="text-rose-400">-{totalDeletions > 999 ? (totalDeletions/1000).toFixed(1)+'k' : totalDeletions}</span>
                  </div>
                  <div className="flex gap-1 h-1.5 rounded-full overflow-hidden w-full bg-white/10 mt-1">
                    <div className="bg-emerald-500 h-full transition-all duration-1000" style={{ width: `${Math.max((totalAdditions / (totalCodeLines || 1)) * 100, 2)}%` }}></div>
                    <div className="bg-rose-500 h-full transition-all duration-1000" style={{ width: `${Math.max((totalDeletions / (totalCodeLines || 1)) * 100, 2)}%` }}></div>
                  </div>
                  <div className="text-[10px] text-[#86868B] mt-1">
                    {totalAdditions >= totalDeletions * 1.5 ? '主要新增与扩展' : totalDeletions >= totalAdditions * 1.5 ? '主要删除与重构' : '增删趋于平衡'}
                  </div>
                </div>
              </div>
            )}
          </div>
        </motion.div>

      </div>
    </div>
  )
}
