import { motion } from 'framer-motion'
import { ArrowRight, Plus, Sparkles } from 'lucide-react'
import { useEffect, useState } from 'react'
import { invoke } from '@tauri-apps/api/core'
import { TodoItem } from '../types'
import { TodoRow } from './ui/TodoRow'

export function HomePanel({ onOpenTodos, isChatOpen }: { onOpenTodos: () => void, isChatOpen?: boolean }) {
  const [longTermTasks, setLongTermTasks] = useState<TodoItem[]>([])

  useEffect(() => {
    const loadLongTermTasks = async () => {
      try {
        const items = await invoke<TodoItem[]>('list_todos', { status: null, scope: 'long_term' })
        // Only show parent tasks (tasks without parent_id)
        setLongTermTasks(items.filter(t => !t.parent_id))
      } catch (error) {
        console.error('Failed to load long-term tasks:', error)
      }
    }
    loadLongTermTasks()
  }, [])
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
        <div className="hidden md:flex items-center gap-3 bg-white/50 backdrop-blur-md px-6 py-3 rounded-full border border-black/5 shadow-[0_2px_12px_rgba(0,0,0,0.03)] cursor-pointer hover:bg-white transition-colors">
          <Plus size={18} />
          <span className="text-sm font-medium">New Project</span>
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
              <span>Efficiency Index</span>
            </div>
            <div className="flex items-baseline gap-2">
              <h2 className="text-7xl font-light font-serif tracking-tighter">
                98.4<span className="text-4xl text-[#86868B]">%</span>
              </h2>
            </div>
          </div>
          <div className="flex gap-12 mt-12 relative z-10 border-t border-[#E8E8ED]/60 pt-6">
            <div>
              <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">Deep Work</div>
              <div className="text-2xl font-medium tracking-tight">4h 12m</div>
            </div>
            <div>
              <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">Code Blocks</div>
              <div className="text-2xl font-medium tracking-tight">1,240</div>
            </div>
            <div className="hidden sm:block">
              <div className="text-xs text-[#86868B] font-medium uppercase tracking-wider mb-1">Trend</div>
              <div className="text-2xl font-medium tracking-tight">+14.2%</div>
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
            <div className="text-[#86868B] font-medium mb-6">Knowledge Base</div>
            <h3 className="text-5xl font-light font-serif tracking-tighter">12k</h3>
            <p className="text-sm text-[#86868B] mt-2 font-medium">Stored Entities</p>
          </div>
          <div className="flex gap-2 flex-wrap mt-8">
            {['Algorithms', 'Rust', 'Tauri', 'GSAP', 'Next.js'].map((tag, idx) => (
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
          <h3 className="font-serif text-3xl font-light mb-4 text-center z-10">Minimal. Powerful.</h3>
          <p className="text-[#86868B] text-center text-sm font-medium z-10 max-w-xs">
            Zero distractions. Everything seamlessly integrated for ultimate productivity.
          </p>
        </motion.div>
      </div>
    </div>
  )
}
