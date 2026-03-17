'use client'

import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { listen } from '@tauri-apps/api/event'
import { motion } from 'framer-motion'
import { BellRing, Flame, Pause, Play, RotateCcw, TimerReset, Palette, AlarmClock, X } from 'lucide-react'
import { isPermissionGranted, requestPermission, sendNotification } from '@tauri-apps/plugin-notification'

import { AlarmItem, FocusSession, FocusStats } from '../types'

type TimerMode = 'focus' | 'short_break' | 'long_break' | 'custom'

const TIMER_PRESETS: Record<TimerMode, { label: string; minutes: number; accent: string; description: string }> = {
  focus: { label: '专注', minutes: 25, accent: 'from-[#111827] via-[#1f2937] to-[#374151]', description: '沉浸式工作回合' },
  short_break: { label: '短休息', minutes: 5, accent: 'from-[#0f766e] via-[#115e59] to-[#134e4a]', description: '短暂离屏，快速恢复' },
  long_break: { label: '长休息', minutes: 15, accent: 'from-[#9a3412] via-[#c2410c] to-[#ea580c]', description: '完成几轮后的深度放松' },
  custom: { label: '自定义', minutes: 45, accent: 'from-[#1d4ed8] via-[#1e40af] to-[#1e3a8a]', description: '由你定义的专注时长' },
}

function formatDuration(totalSeconds: number) {
  const hours = Math.floor(totalSeconds / 3600)
  const minutes = Math.floor((totalSeconds % 3600) / 60)
  if (hours > 0) return `${hours}h ${minutes}m`
  return `${minutes}m`
}

function formatClock(totalSeconds: number) {
  const minutes = Math.floor(totalSeconds / 60)
  const seconds = totalSeconds % 60
  return `${String(minutes).padStart(2, '0')}:${String(seconds).padStart(2, '0')}`
}

function SpeedometerView({ progress, remainingSeconds, description }: { progress: number, remainingSeconds: number, description: string }) {
  const ticks = 48;
  const cx = 350;
  const cy = 260; // Moved center up slightly
  const rInner = 240; // Restored larger radius
  return (
    <div className="relative flex justify-center items-center w-full">
      <svg viewBox="0 20 700 440" className="w-full max-w-[560px] md:max-w-[640px] overflow-visible text-[#D2D2D7]">
        {Array.from({ length: ticks }).map((_, i) => {
          const t = i / (ticks - 1);
          const angleDeg = 150 + t * 240;
          const angleRad = (angleDeg * Math.PI) / 180;
          // Length fades in and out towards the edges, but much shorter overall
          const length = 10 + 20 * Math.sin(Math.PI * t);
          const rOuter = rInner + length;
          
          const x1 = cx + rInner * Math.cos(angleRad);
          const y1 = cy + rInner * Math.sin(angleRad);
          const x2 = cx + rOuter * Math.cos(angleRad);
          const y2 = cy + rOuter * Math.sin(angleRad);

          const isActive = t <= progress;

          return (
            <line
              key={i}
              x1={x1}
              y1={y1}
              x2={x2}
              y2={y2}
              stroke={isActive ? '#1D1D1F' : 'currentColor'}
              strokeWidth="6"
              strokeLinecap="round"
              className="transition-all duration-500 ease-out"
              style={{
                strokeOpacity: isActive ? 1 : 0.4,
                transformOrigin: `${x1}px ${y1}px`,
                transform: isActive ? 'scale(1.02)' : 'scale(1)'
              }}
            />
          );
        })}
      </svg>
      <div className="absolute inset-0 flex flex-col items-center justify-center pt-8">
        <div className="text-xs uppercase tracking-[0.3em] text-[#86868B] mb-4">{description}</div>
        <div className="text-[88px] md:text-[112px] font-serif tracking-[-0.04em] text-[#1D1D1F] leading-none">{formatClock(remainingSeconds)}</div>
        <div className="text-xs font-medium tracking-widest text-[#86868B] mt-5">{Math.round(progress * 100)}%</div>
      </div>
    </div>
  );
}

export function PomodoroPanel({ onDataReady }: { onDataReady?: (data: unknown) => void }) {
  const [theme, setTheme] = useState<'default' | 'speedometer' | 'minimal'>('default')
  const [mode, setMode] = useState<TimerMode>('focus')
  const [customMinutes, setCustomMinutes] = useState(45)
  const [remainingSeconds, setRemainingSeconds] = useState(TIMER_PRESETS.focus.minutes * 60)
  const [isRunning, setIsRunning] = useState(false)
  const [completedToday, setCompletedToday] = useState(0)
  const [history, setHistory] = useState<FocusSession[]>([])
  const [stats, setStats] = useState<FocusStats | null>(null)
  const [activeAlarm, setActiveAlarm] = useState<AlarmItem | null>(null)
  const [alarmRemainingSeconds, setAlarmRemainingSeconds] = useState(0)
  const [cancellingAlarm, setCancellingAlarm] = useState(false)
  const [error, setError] = useState('')
  const startedAtRef = useRef<string | null>(null)
  const notifiedCompletionRef = useRef(false)

  const plannedMinutes = mode === 'custom' ? customMinutes : TIMER_PRESETS[mode].minutes
  const totalSeconds = plannedMinutes * 60
  const progress = 1 - remainingSeconds / totalSeconds

  const loadFocusData = useCallback(async () => {
    try {
      const [sessions, stats, alarms] = await Promise.all([
        invoke<FocusSession[]>('list_focus_sessions', { limit: 12 }),
        invoke<FocusStats>('get_focus_stats'),
        invoke<AlarmItem[]>('list_alarms', { status: 'pending' }),
      ])
      setHistory(sessions)
      setStats(stats)
      setCompletedToday(stats.today_sessions)
      setActiveAlarm(alarms[0] ?? null)
      setError('')
      onDataReady?.({ history: sessions, stats, activeAlarm: alarms[0] ?? null })
    } catch (error) {
      console.error('Failed to load focus data:', error)
      setError(String(error))
    }
  }, [onDataReady])

  useEffect(() => {
    loadFocusData()
  }, [loadFocusData])

  useEffect(() => {
    let unlistenAlarmChanged: null | (() => void) = null
    let unlistenAlarmTriggered: null | (() => void) = null

    listen('alarm-changed', () => {
      loadFocusData()
    }).then(fn => {
      unlistenAlarmChanged = fn
    })

    listen('alarm-triggered', () => {
      loadFocusData()
    }).then(fn => {
      unlistenAlarmTriggered = fn
    })

    return () => {
      if (unlistenAlarmChanged) unlistenAlarmChanged()
      if (unlistenAlarmTriggered) unlistenAlarmTriggered()
    }
  }, [loadFocusData])

  useEffect(() => {
    if (!activeAlarm) {
      setAlarmRemainingSeconds(0)
      return
    }

    const updateRemaining = () => {
      const target = new Date(activeAlarm.trigger_at).getTime()
      const remaining = Math.max(0, Math.round((target - Date.now()) / 1000))
      setAlarmRemainingSeconds(remaining)
    }

    updateRemaining()
    const timer = window.setInterval(updateRemaining, 1000)
    return () => window.clearInterval(timer)
  }, [activeAlarm])

  useEffect(() => {
    if (!isRunning) return

    const timer = window.setInterval(() => {
      setRemainingSeconds(current => {
        if (current <= 1) {
          window.clearInterval(timer)
          return 0
        }
        return current - 1
      })
    }, 1000)

    return () => window.clearInterval(timer)
  }, [isRunning])

  const notifyCompletion = useCallback(async () => {
    try {
      let permissionGranted = await isPermissionGranted()
      if (!permissionGranted) {
        const permission = await requestPermission()
        permissionGranted = permission === 'granted'
      }
      if (permissionGranted) {
        await sendNotification({
          title: mode === 'short_break' || mode === 'long_break' ? '休息结束' : '番茄钟完成',
          body: mode === 'short_break' || mode === 'long_break' ? '休息时间结束，可以回到工作流了。' : '这一轮专注已完成，记得喝口水。',
        })
      }
    } catch (error) {
      console.error('Notification failed:', error)
    }
  }, [mode])

  const recordFocusSession = useCallback(async () => {
    if ((mode === 'short_break' || mode === 'long_break') || !startedAtRef.current) return
    try {
      await invoke('record_focus_session', {
        plannedMinutes,
        durationSeconds: totalSeconds,
        startedAt: startedAtRef.current,
        completedAt: new Date().toISOString(),
      })
      await loadFocusData()
    } catch (error) {
      console.error('Failed to record focus session:', error)
      setError(String(error))
    }
  }, [loadFocusData, mode, plannedMinutes, totalSeconds])

  useEffect(() => {
    if (remainingSeconds !== 0 || notifiedCompletionRef.current) return

    notifiedCompletionRef.current = true
    setIsRunning(false)
    notifyCompletion()
    if (mode === 'focus' || mode === 'custom') {
      recordFocusSession()
    }
  }, [mode, notifyCompletion, recordFocusSession, remainingSeconds])

  const switchMode = (nextMode: TimerMode) => {
    setMode(nextMode)
    setIsRunning(false)
    setRemainingSeconds((nextMode === 'custom' ? customMinutes : TIMER_PRESETS[nextMode].minutes) * 60)
    startedAtRef.current = null
    notifiedCompletionRef.current = false
  }

  useEffect(() => {
    if (mode !== 'custom' || isRunning) return
    setRemainingSeconds(customMinutes * 60)
  }, [customMinutes, isRunning, mode])

  const handleStartPause = () => {
    if (!isRunning && !startedAtRef.current) {
      startedAtRef.current = new Date().toISOString()
    }
    setIsRunning(current => !current)
  }

  const handleReset = () => {
    setIsRunning(false)
    setRemainingSeconds(totalSeconds)
    startedAtRef.current = null
    notifiedCompletionRef.current = false
  }

  const completionRate = useMemo(() => {
    if (!history.length) return 0
    return Math.round((history.reduce((sum, item) => sum + item.duration_seconds, 0) / history.length) / 60)
  }, [history])

  const handleCancelAlarm = useCallback(async () => {
    if (!activeAlarm) return
    setCancellingAlarm(true)
    try {
      await invoke('cancel_alarm', { id: activeAlarm.id })
      setActiveAlarm(null)
    } catch (error) {
      setError(String(error))
    } finally {
      setCancellingAlarm(false)
    }
  }, [activeAlarm])

  return (
    <div className="flex flex-col gap-8">
      <motion.header
        initial={{ opacity: 0, y: 14 }}
        animate={{ opacity: 1, y: 0 }}
        transition={{ duration: 0.45 }}
        className="flex items-end justify-between gap-6"
      >
        <div>
          <p className="text-[#86868B] font-medium text-sm tracking-widest uppercase mb-2">Pomodoro</p>
          <h1 className="text-5xl md:text-6xl font-serif font-medium tracking-tight text-[#1D1D1F]">专注，留痕。</h1>
          <p className="mt-3 text-[#86868B] max-w-2xl">启动一轮番茄钟，完成后自动记录你的专注时长，累积成自己的深度工作档案。</p>
        </div>
        <button
          type="button"
          onClick={() => setTheme(t => t === 'default' ? 'speedometer' : t === 'speedometer' ? 'minimal' : 'default')}
          className="p-3 md:p-4 rounded-full border border-[#D2D2D7] hover:bg-black/5 text-[#86868B] transition-colors bg-white shadow-sm hover:shadow"
          title="切换主题样式"
        >
          <Palette size={22} className={theme !== 'default' ? 'text-[#1D1D1F]' : ''} />
        </button>
      </motion.header>

      <div className="grid grid-cols-1 xl:grid-cols-12 gap-6">
        <div className={
          theme === 'minimal' 
            ? 'xl:col-span-7 rounded-[32px] p-8 md:p-10 text-[#1D1D1F] border border-[#E8E8ED] bg-[#FCFCFD] relative overflow-hidden'
            : theme === 'speedometer'
            ? 'xl:col-span-7 rounded-[32px] p-8 md:p-10 text-[#1D1D1F] bg-[#FCFCFD] relative overflow-hidden'
            : `xl:col-span-7 rounded-[32px] p-8 md:p-10 text-white bg-gradient-to-br ${TIMER_PRESETS[mode].accent} shadow-[0_24px_80px_rgba(17,24,39,0.22)] relative overflow-hidden`
        }>
          {theme === 'default' && <div className="absolute inset-0 bg-[radial-gradient(circle_at_top_right,rgba(255,255,255,0.18),transparent_35%)] pointer-events-none" />}
          
          <div className="relative z-10 flex flex-col items-center justify-between gap-10 h-full w-full">
            <div className={`flex flex-col gap-6 items-center w-full z-20 relative`}>
              <div className="flex flex-col gap-4">
                <div className="flex flex-wrap items-center gap-3">
                  {(Object.keys(TIMER_PRESETS) as TimerMode[]).map(item => (
                    <button
                      key={item}
                      type="button"
                      onClick={() => switchMode(item)}
                      className={
                        theme === 'minimal' || theme === 'speedometer'
                          ? `px-4 py-2 rounded-full border text-sm transition-colors ${mode === item ? 'bg-[#1D1D1F] text-white border-[#1D1D1F]' : 'bg-transparent border-[#D2D2D7] text-[#86868B] hover:bg-black/5'}`
                          : `px-4 py-2 rounded-full border text-sm transition-colors ${mode === item ? 'bg-white text-black border-white' : 'bg-white/10 border-white/20 text-white hover:bg-white/15'}`
                      }
                    >
                      {TIMER_PRESETS[item].label}
                    </button>
                  ))}
                </div>

                {mode === 'custom' && (
                  <div className={`flex items-center justify-center gap-2 animate-in fade-in slide-in-from-top-4 ${theme === 'minimal' || theme === 'speedometer' ? 'text-[#86868B]' : 'text-white/70'}`}>
                    <input
                      type="number"
                      min={1}
                      max={180}
                      value={customMinutes}
                      onChange={e => setCustomMinutes(Math.min(180, Math.max(1, Number(e.target.value) || 1)))}
                      className={`w-20 text-center rounded-full border px-3 py-1.5 focus:outline-none focus:ring-2 ${
                        theme === 'minimal' || theme === 'speedometer'
                          ? 'border-[#D2D2D7] bg-white text-[#1D1D1F] focus:ring-black/10'
                          : 'border-white/20 bg-white/10 text-white focus:ring-white/30'
                      }`}
                    />
                    <span className="text-sm font-medium">分钟</span>
                  </div>
                )}
              </div>
            </div>

            {theme === 'speedometer' ? (
              <div className="flex-1 flex justify-center items-center w-full pt-16 pb-8 md:pt-20 md:pb-12 pointer-events-none">
                <SpeedometerView progress={progress} remainingSeconds={remainingSeconds} description={TIMER_PRESETS[mode].description} />
              </div>
            ) : (
              <div className="flex flex-col gap-8">
                <div>
                  <div className={`text-sm uppercase tracking-[0.3em] mb-2 ${theme === 'minimal' ? 'text-[#86868B]' : 'text-white/70'}`}>{TIMER_PRESETS[mode].description}</div>
                  <div className={`text-[88px] md:text-[120px] leading-none font-serif tracking-[-0.06em] ${theme === 'minimal' ? 'text-[#1D1D1F]' : 'text-white'}`}>{formatClock(remainingSeconds)}</div>
                </div>

                <div>
                  <div className={`h-3 rounded-full overflow-hidden ${theme === 'minimal' ? 'bg-black/5' : 'bg-white/15'}`}>
                    <div className={`h-full rounded-full transition-all duration-700 ${theme === 'minimal' ? 'bg-[#1D1D1F]' : 'bg-white'}`} style={{ width: `${Math.max(progress * 100, 0)}%` }} />
                  </div>
                  <div className={`mt-3 flex justify-between text-sm ${theme === 'minimal' ? 'text-[#86868B]' : 'text-white/70'}`}>
                    <span>本轮 {plannedMinutes} 分钟</span>
                    <span>{Math.round(progress * 100)}%</span>
                  </div>
                </div>
              </div>
            )}

            <div className={`flex flex-wrap justify-center gap-4 mt-auto relative z-20`}>
              <button
                type="button"
                onClick={handleStartPause}
                className={
                  theme === 'minimal' || theme === 'speedometer'
                    ? 'px-10 py-4 md:px-12 md:py-4 rounded-full bg-[#1D1D1F] text-white font-medium text-lg flex items-center gap-2 hover:scale-[1.03] transition-transform'
                    : 'px-10 py-4 md:px-12 md:py-4 rounded-full bg-white text-black font-medium text-lg flex items-center gap-2 hover:scale-[1.03] transition-transform'
                }
              >
                {isRunning ? <Pause size={20} /> : <Play size={20} />}
                {isRunning ? '暂停' : '开始'}
              </button>
              <button
                type="button"
                onClick={handleReset}
                className={
                  theme === 'minimal' || theme === 'speedometer'
                    ? 'px-8 py-4 rounded-full bg-white border border-[#D2D2D7] font-medium text-[#1D1D1F] flex items-center gap-2 hover:bg-black/5 transition-colors shadow-sm hover:shadow'
                    : 'px-8 py-4 rounded-full bg-white/10 border border-white/20 font-medium text-white flex items-center gap-2 hover:bg-white/15 transition-colors'
                }
              >
                <RotateCcw size={18} /> 重置
              </button>
            </div>
          </div>
        </div>

        <div className="xl:col-span-5 grid grid-cols-1 sm:grid-cols-2 xl:grid-cols-1 gap-6">
          <div className="apple-card p-7 sm:col-span-2 xl:col-span-1">
            <div className="flex items-center justify-between mb-5 text-[#86868B]">
              <span className="text-sm font-medium">当前计时器</span>
              <AlarmClock size={18} />
            </div>
            {activeAlarm ? (
              <>
                <div className="text-4xl font-serif tracking-tight text-[#1D1D1F]">{formatClock(alarmRemainingSeconds)}</div>
                <div className="mt-3 text-sm text-[#86868B]">{activeAlarm.title} · {new Date(activeAlarm.trigger_at).toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })}</div>
                {activeAlarm.note && <div className="mt-1 text-sm text-[#86868B]">{activeAlarm.note}</div>}
                <button
                  type="button"
                  onClick={handleCancelAlarm}
                  disabled={cancellingAlarm}
                  className="mt-5 inline-flex items-center gap-2 rounded-full border border-[#E8E8ED] px-4 py-2 text-sm font-medium text-[#1D1D1F] hover:bg-black/5 disabled:opacity-50"
                >
                  <X size={14} /> {cancellingAlarm ? '取消中...' : '取消计时器'}
                </button>
              </>
            ) : (
              <>
                <div className="text-4xl font-serif tracking-tight text-[#1D1D1F]">--:--</div>
                <div className="mt-3 text-sm text-[#86868B]">当前没有活动中的 AI 计时器</div>
              </>
            )}
          </div>

          <div className="apple-card p-7">
            <div className="flex items-center justify-between mb-5 text-[#86868B]">
              <span className="text-sm font-medium">今日专注</span>
              <Flame size={18} />
            </div>
            <div className="text-5xl font-serif tracking-tight text-[#1D1D1F]">{formatDuration(stats?.today_focus_seconds || 0)}</div>
            <div className="mt-3 text-sm text-[#86868B]">完成 {completedToday} 次专注回合</div>
          </div>

          <div className="apple-card p-7">
            <div className="flex items-center justify-between mb-5 text-[#86868B]">
              <span className="text-sm font-medium">近 7 天</span>
              <TimerReset size={18} />
            </div>
            <div className="text-5xl font-serif tracking-tight text-[#1D1D1F]">{formatDuration(stats?.week_focus_seconds || 0)}</div>
            <div className="mt-3 text-sm text-[#86868B]">{stats?.week_sessions || 0} 次完成记录</div>
          </div>

          <div className="apple-card p-7 sm:col-span-2 xl:col-span-1">
            <div className="flex items-center justify-between mb-5 text-[#86868B]">
              <span className="text-sm font-medium">累计沉浸</span>
              <BellRing size={18} />
            </div>
            <div className="grid grid-cols-2 gap-5">
              <div>
                <div className="text-4xl font-serif tracking-tight text-[#1D1D1F]">{formatDuration(stats?.total_focus_seconds || 0)}</div>
                <div className="mt-2 text-sm text-[#86868B]">总专注时长</div>
              </div>
              <div>
                <div className="text-4xl font-serif tracking-tight text-[#1D1D1F]">{completionRate || 0}m</div>
                <div className="mt-2 text-sm text-[#86868B]">平均单次完成</div>
              </div>
            </div>
          </div>
        </div>
      </div>

      <div className="apple-card p-8">
        <div className="flex items-center justify-between gap-4 mb-6">
          <div>
            <h2 className="text-2xl font-medium tracking-tight">专注记录</h2>
            <p className="text-sm text-[#86868B] mt-1">每次完整的专注回合都会自动落库，方便你回看自己的节奏。</p>
          </div>
          {error && <div className="text-sm text-red-600">{error}</div>}
        </div>

        <div className="grid gap-3">
          {history.length === 0 && (
            <div className="rounded-2xl border border-dashed border-[#D2D2D7] px-5 py-8 text-center text-[#86868B]">
              还没有专注记录，先开始第一轮番茄钟吧。
            </div>
          )}

          {history.map(item => (
            <div key={item.id} className="rounded-2xl border border-[#E8E8ED] bg-[#FCFCFD] px-5 py-4 flex flex-col md:flex-row md:items-center md:justify-between gap-3">
              <div>
                <div className="text-lg font-medium text-[#1D1D1F]">{formatDuration(item.duration_seconds)}</div>
                <div className="text-sm text-[#86868B] mt-1">计划 {item.planned_minutes} 分钟 · 完成于 {new Date(item.completed_at).toLocaleString('zh-CN')}</div>
              </div>
              <div className="text-sm text-[#86868B]">开始时间 {new Date(item.started_at).toLocaleTimeString('zh-CN', { hour: '2-digit', minute: '2-digit' })}</div>
            </div>
          ))}
        </div>
      </div>
    </div>
  )
}
