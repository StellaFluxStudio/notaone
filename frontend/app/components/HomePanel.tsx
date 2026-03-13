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
  const totalCodeLines = giteaStats ? giteaStats.total_additions_week + giteaStats.total_deletions_week : 0
  const totalCommits = giteaStats?.total_commits_week || 0
  
  const linesPerHour = codingHours > 0 ? totalCodeLines / codingHours : 0
  const commitsPerHour = codingHours > 0 ? totalCommits / codingHours : 0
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
          className={`${isChatOpen ? 'col-span-1' : 'col-span-1 md:col-span-8'} apple-card p-10 relative overflow-hidden flex flex-col justify-between`}
        >
          <div className="absolute right-[-10%] bottom-[-10%] w-[50%] h-[150%] bg-gradient-to-tr from-[#E8E8ED] to-white transform -rotate-12 blur-3xl opacity-50 z-0 pointer-events-none" />
          <div className="relative z-10">
            <div className="flex items-center gap-2 text-[#86868B] mb-2 font-medium">
              <Sparkles size={16} />
              <span>Weekly Coding Time</span>
            </div>
            <div className="flex items-baseline gap-2">
              <h2 className="text-7xl font-light font-serif tracking-tighter">
                {wakapiStats ? wakapiStats.data.human_readable_total.replace(' hrs', 'h').replace(' mins', 'm') : '--'}
              </h2>
            </div>
            <p className="mt-3 text-sm text-[#86868B] font-medium">
              {wakapiStats ? `Daily average ${wakapiStats.data.human_readable_daily_average}` : wakapiError || '在设置中连接 Wakapi 后显示'}
            </p>
          </div>
          <div className="flex gap-12 mt-12 relative z-10 border-t border-[#E8E8ED]/60 pt-6">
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
          <div>
            <div className="text-[#86868B] font-medium mb-6">Coding Snapshot</div>
            <h3 className="text-5xl font-light font-serif tracking-tighter">{wakapiAllTime?.data.text ?? '--'}</h3>
            <p className="text-sm text-[#86868B] mt-2 font-medium">All-time tracked coding time</p>
          </div>
          <div className="flex gap-2 flex-wrap mt-8">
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
          className={`${isChatOpen ? 'col-span-1 hidden sm:flex' : 'col-span-1 lg:col-span-5 hidden lg:flex'} apple-card p-10 flex-col items-center justify-center bg-black text-white relative`}
        >
          <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(255,255,255,0.1)_0%,transparent_70%)] pointer-events-none" />
          <div className="z-10 flex items-center gap-2 mb-4 text-[#86868B] uppercase tracking-wider text-xs font-bold">
            <Clock3 size={14} /> Recent Focus
          </div>
          <h3 className="font-serif text-3xl font-light mb-4 text-center z-10">
            {topProject ? topProject.text : 'Connect Wakapi'}
          </h3>
          <p className="text-[#86868B] text-center text-sm font-medium z-10 max-w-xs">
            {topProject
              ? `${topProject.name} is your primary project in the last 7 days.`
              : 'Add your Wakapi URL and API key in Settings to show real coding metrics here.'}
          </p>
        </motion.div>

        {/* Combined Metrics: Wakapi + Gitea */}
        {wakapiStats && giteaStats && (
          <>
            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.8, delay: 0.5, ease: [0.16, 1, 0.3, 1] }}
              className={`${isChatOpen ? 'col-span-1' : 'col-span-1 md:col-span-6'} apple-card p-8`}
            >
              <div className="flex items-center gap-3 mb-6">
                <div className="w-10 h-10 rounded-full bg-gradient-to-br from-purple-500 to-pink-500 flex items-center justify-center">
                  <TrendingUp size={20} className="text-white" />
                </div>
                <h3 className="text-xl font-medium">代码产出效率</h3>
              </div>
              <div className="space-y-4">
                <div>
                  <div className="text-5xl font-light font-serif mb-2">
                    {linesPerHour > 0 ? linesPerHour.toFixed(0) : '--'}
                  </div>
                  <div className="text-sm text-[#86868B]">行代码 / 小时</div>
                </div>
                <div className="pt-4 border-t border-[#E8E8ED]">
                  <div className="flex justify-between items-center mb-2">
                    <span className="text-sm text-[#86868B]">本周编码</span>
                    <span className="font-medium">{codingHours.toFixed(1)}h</span>
                  </div>
                  <div className="flex justify-between items-center">
                    <span className="text-sm text-[#86868B]">代码变更</span>
                    <span className="font-medium">{totalCodeLines.toLocaleString()} 行</span>
                  </div>
                </div>
              </div>
            </motion.div>

            <motion.div
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.8, delay: 0.6, ease: [0.16, 1, 0.3, 1] }}
              className={`${isChatOpen ? 'col-span-1' : 'col-span-1 md:col-span-6'} apple-card p-8`}
            >
              <div className="flex items-center gap-3 mb-6">
                <div className="w-10 h-10 rounded-full bg-gradient-to-br from-green-500 to-emerald-500 flex items-center justify-center">
                  <GitCommit size={20} className="text-white" />
                </div>
                <h3 className="text-xl font-medium">提交效率</h3>
              </div>
              <div className="space-y-4">
                <div>
                  <div className="text-5xl font-light font-serif mb-2">
                    {commitsPerHour > 0 ? commitsPerHour.toFixed(2) : '--'}
                  </div>
                  <div className="text-sm text-[#86868B]">提交 / 小时</div>
                </div>
                <div className="pt-4 border-t border-[#E8E8ED]">
                  <div className="flex justify-between items-center mb-2">
                    <span className="text-sm text-[#86868B]">本周提交</span>
                    <span className="font-medium">{totalCommits} 次</span>
                  </div>
                  <div className="flex justify-between items-center">
                    <span className="text-sm text-[#86868B]">活跃天数</span>
                    <span className="font-medium">{giteaStats.active_days_week} 天</span>
                  </div>
                </div>
              </div>
            </motion.div>
          </>
        )}
      </div>
    </div>
  )
}
