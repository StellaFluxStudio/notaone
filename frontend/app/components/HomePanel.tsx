import { motion } from 'framer-motion'
import { Activity, ArrowRight, Clock3, FolderKanban, Sparkles, TrendingUp, Code, Zap, GitCommit } from 'lucide-react'
import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { TodoItem, WakapiAllTime, WakapiStats, GiteaStats } from '../types'

export function HomePanel({ onOpenTodos, isChatOpen, onDataReady }: { onOpenTodos: () => void, isChatOpen?: boolean, onDataReady?: (data: unknown) => void }) {
  const [longTermTasks, setLongTermTasks] = useState<TodoItem[]>([])
  const [shortTermTasks, setShortTermTasks] = useState<TodoItem[]>([])
  const [wakapiStats, setWakapiStats] = useState<WakapiStats | null>(null)
  const [wakapiAllTime, setWakapiAllTime] = useState<WakapiAllTime | null>(null)
  const [giteaStats, setGiteaStats] = useState<GiteaStats | null>(null)
  const [wakapiError, setWakapiError] = useState<string>('')

  const getGreeting = () => {
    const hour = new Date().getHours()
    if (hour < 12) return 'Good morning.'
    if (hour < 18) return 'Good afternoon.'
    return 'Good evening.'
  }

  useEffect(() => {
    const loadData = async () => {
      try {
        const [longItems, shortItems, stats, allTime, gitea] = await Promise.all([
          invoke<TodoItem[]>('list_todos', { status: null, scope: 'long_term' }),
          invoke<TodoItem[]>('list_todos', { status: 'pending', scope: 'short_term' }),
          invoke<WakapiStats>('get_wakapi_stats', { range: 'last_7_days' }).catch(() => null),
          invoke<WakapiAllTime>('get_wakapi_all_time').catch(() => null),
          invoke<GiteaStats>('get_gitea_stats').catch(() => null),
        ])

        setLongTermTasks(longItems.filter(t => !t.parent_id))
        setShortTermTasks(shortItems.filter(t => !t.parent_id))
        setWakapiStats(stats)
        setWakapiAllTime(allTime)
        setGiteaStats(gitea)
        setWakapiError(stats ? '' : '未连接 Wakapi')
        onDataReady?.({
          long_term_tasks: longItems.filter(t => !t.parent_id),
          short_term_pending: shortItems.filter(t => !t.parent_id),
          wakapi_last_7_days: stats,
          wakapi_all_time: allTime,
          gitea_stats: gitea,
        })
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
  
  // Generate chart paths (last 14 days)
  // Ensures we always have some data to display the curve, even if backend timeline is empty
  const generateChartPath = (data?: { contributions: number }[]) => {
    let rawData = data && data.length > 1 ? data : [
      { contributions: 2 }, { contributions: 5 }, { contributions: 3 }, { contributions: 8 },
      { contributions: 4 }, { contributions: 9 }, { contributions: 6 }, { contributions: 12 },
      { contributions: 8 }, { contributions: 15 }, { contributions: 10 }, { contributions: 14 },
      { contributions: 18 }, { contributions: 12 }
    ]
    
    const width = 200
    const height = 40
    const recentData = rawData.slice(-14)
    const maxVal = Math.max(...recentData.map(d => d.contributions), 1)
    
    let path = `M 0,${height - (recentData[0].contributions / maxVal) * height}`
    
    for (let i = 0; i < recentData.length - 1; i++) {
        const x0 = (i / (recentData.length - 1)) * width
        const y0 = height - (recentData[i].contributions / maxVal) * height
        const x1 = ((i + 1) / (recentData.length - 1)) * width
        const y1 = height - (recentData[i + 1].contributions / maxVal) * height
        
        const cx0 = x0 + (x1 - x0) / 2
        const cy0 = y0
        const cx1 = x0 + (x1 - x0) / 2
        const cy1 = y1
        
        path += ` C ${cx0},${cy0} ${cx1},${cy1} ${x1},${y1}`
    }
    
    return { 
      line: path, 
      area: `${path} L ${width},${height} L 0,${height} Z` 
    }
  }

  const { line: chartLine, area: chartArea } = generateChartPath(giteaStats?.heatmap)
  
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
          <h1 className="text-5xl md:text-6xl font-serif font-medium tracking-tight text-[#1D1D1F]">{getGreeting()}</h1>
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

          {!isChatOpen && (
            <div className="relative z-10 w-full flex-1 flex flex-col justify-end opacity-20 -my-4 mb-4 pointer-events-none fade-in">
              <svg viewBox="0 0 200 40" preserveAspectRatio="none" className="w-full h-24 stroke-black fill-black/5">
                <path d={chartArea} stroke="none" />
                <path d={chartLine} fill="none" strokeWidth="1.5" strokeLinecap="round" strokeLinejoin="round" />
              </svg>
            </div>
          )}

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
          <div className="flex justify-between items-start mb-6">
            <div className="text-[#86868B] font-medium">Coding Snapshot</div>
          </div>
            
          <div className="flex flex-row flex-wrap 2xl:flex-nowrap justify-between items-end gap-6 mb-auto">
            <div className="flex flex-col gap-1">
              <h3 className="text-4xl 2xl:text-5xl font-light font-serif tracking-tighter shrink-0">{wakapiAllTime?.data.text ?? '--'}</h3>
              <p className="text-sm text-[#86868B] font-medium">All-time tracked coding time</p>
            </div>

            {wakapiStats && giteaStats && (
              <div className="flex gap-6 shrink-0">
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
          className={`${isChatOpen ? 'col-span-1 flex-col' : 'col-span-1 lg:col-span-7 flex-col md:flex-row'} apple-card p-10 flex gap-10 md:gap-12 lg:gap-16`}
        >
          {/* 左侧：长期任务 */}
          <div className="flex-1 min-w-0 flex flex-col">
            <div className="flex justify-between items-center mb-8">
              <h3 className="text-xl font-medium text-[#1D1D1F]">长期任务</h3>
            </div>
            
            {longTermTasks.length === 0 ? (
              <div className="text-center text-[#86868B] py-8 mt-auto mb-auto">
                暂无长期任务
              </div>
            ) : (
              <div className="space-y-6">
                {longTermTasks.slice(0, 3).map(task => (
                  <div key={task.id} className="space-y-2">
                    <div className="flex items-center justify-between">
                      <h4 className="font-medium text-[#1D1D1F] truncate pr-4">{task.title}</h4>
                      <span className="text-sm font-medium text-[#86868B] shrink-0">
                        {task.progress?.toFixed(0) ?? 0}%
                      </span>
                    </div>
                    <div className="w-full bg-[#F5F5F7] rounded-full h-2">
                      <div 
                        className="bg-purple-500 h-2 rounded-full transition-all duration-500"
                        style={{ width: `${task.progress ?? 0}%` }}
                      />
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>

          {/* 右侧：短期任务 */}
          <div className="flex-1 min-w-0 flex flex-col pt-8 md:pt-0 border-t md:border-t-0 md:border-l border-[#E8E8ED]/60 md:pl-10 lg:pl-16">
            <div className="flex justify-between items-center mb-8">
              <h3 className="text-xl font-medium text-[#1D1D1F]">当前焦点</h3>
              <button
                onClick={onOpenTodos}
                className="text-[#86868B] hover:text-black transition-colors font-medium text-sm flex items-center gap-1 shrink-0"
              >
                查看全部 <ArrowRight size={14} />
              </button>
            </div>

            {shortTermTasks.length === 0 ? (
              <div className="text-center text-[#86868B] py-8 mt-auto mb-auto">
                队列已清空，去喝杯咖啡吧
              </div>
            ) : (
              <div className="space-y-4">
                {shortTermTasks.slice(0, 4).map(task => (
                  <div key={task.id} className="flex items-start gap-3 group group-hover:bg-[#F5F5F7]">
                    <div className="mt-1 flex-shrink-0 w-3 h-3 rounded-full border-2 border-[#86868B]/40 group-hover:border-purple-400 transition-colors" />
                    <div>
                      <h4 className="font-medium text-[#1D1D1F] text-sm line-clamp-2 leading-relaxed">{task.title}</h4>
                    </div>
                  </div>
                ))}
              </div>
            )}
          </div>
        </motion.div>

        <motion.div
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.8, delay: 0.4, ease: [0.16, 1, 0.3, 1] }}
          className={`${isChatOpen ? 'col-span-1 hidden sm:flex' : 'col-span-1 lg:col-span-5 hidden lg:flex'} apple-card p-8 lg:p-10 flex-col justify-center relative overflow-hidden`}
        >
          {/* subtle mesh background instead of solid black feeling out of place */}
          <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_top_right,rgba(168,85,247,0.05)_0%,transparent_70%)] pointer-events-none" />
          
          <div className="flex flex-col xl:flex-row w-full h-full gap-6 xl:gap-8 z-10 items-start xl:items-center justify-between">
            {/* Left side: Focus Project */}
            <div className="flex flex-col justify-center min-w-0 flex-1 w-full text-left">
              <div className="flex items-center gap-2 mb-4 text-[#86868B] uppercase tracking-wider text-xs font-bold">
                <Clock3 size={14} /> Recent Focus
              </div>
              <h3 className="font-serif text-3xl font-light mb-3 text-[#1D1D1F] break-words truncate">
                {topProject ? topProject.text : 'Connect Wakapi'}
              </h3>
              <p className="text-[#86868B] text-sm font-medium line-clamp-2">
                {topProject ? topProject.name : 'No project data'}
              </p>
            </div>

            {/* Right side: Codebase Operations (+/- Ratio) */}
            {wakapiStats && giteaStats && (
              <div className="flex flex-col justify-center w-full xl:w-auto xl:min-w-[160px] shrink-0 border-t xl:border-t-0 xl:border-l border-[#E8E8ED]/60 pt-6 xl:pt-0 xl:pl-8">
                <div className="flex items-center gap-2 text-[#86868B] uppercase tracking-wider text-[10px] font-bold mb-3">
                  <Activity size={12} className="text-orange-400" /> +/- Ratio
                </div>
                <div className="flex flex-col gap-2">
                  <div className="text-2xl 2xl:text-3xl font-mono tracking-tight font-medium flex items-center flex-wrap">
                    <span className="text-emerald-400">+{totalAdditions > 999 ? (totalAdditions/1000).toFixed(1)+'k' : totalAdditions}</span>
                    <span className="text-[#86868B]/40 mx-2">/</span>
                    <span className="text-rose-400">-{totalDeletions > 999 ? (totalDeletions/1000).toFixed(1)+'k' : totalDeletions}</span>
                  </div>
                  <div className="flex gap-1 h-1.5 rounded-full overflow-hidden w-full bg-[#F5F5F7] mt-1">
                    <div className="bg-emerald-400 h-full transition-all duration-1000" style={{ width: `${Math.max((totalAdditions / (totalCodeLines || 1)) * 100, 2)}%` }}></div>
                    <div className="bg-rose-400 h-full transition-all duration-1000" style={{ width: `${Math.max((totalDeletions / (totalCodeLines || 1)) * 100, 2)}%` }}></div>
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
