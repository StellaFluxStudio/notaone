'use client'

import React, { useState, useEffect } from 'react';
import { motion } from 'framer-motion';
import { 
  Plus, CheckCircle2, Clock, 
  ArrowRight, Sparkles, Box, LayoutGrid, Terminal, Command 
} from 'lucide-react';

export default function AppLayout() {
  const [mounted, setMounted] = useState(false);

  useEffect(() => setMounted(true), []);

  if (!mounted) return null;

  return (
    <div className="h-screen w-screen flex bg-[#F5F5F7] text-[#1D1D1F] font-sans overflow-hidden relative">
      
      {/* Absolute Film Grain / Noise for texture */}
      <div className="noise-overlay" />

      {/* Very faint background ambient silver glow - NO BLUE! purely monochrome */}
      <div className="absolute top-0 right-0 w-[40vw] h-[40vh] bg-white opacity-50 blur-[100px] pointer-events-none" />

      {/* --- LEFT NAVIGATION (ULTRA MINIMAL) --- */}
      <nav className="w-[80px] h-full flex flex-col items-center py-10 border-r border-[#E8E8ED] bg-[#F5F5F7]/80 backdrop-blur-md z-10">
        <div className="w-12 h-12 rounded-2xl bg-black flex items-center justify-center text-white mb-12 shadow-lg">
          <Command size={22} className="stroke-2" />
        </div>
        
        <div className="flex flex-col gap-8 w-full items-center flex-1">
          <NavItem active icon={<LayoutGrid size={22} />} />
          <NavItem icon={<Terminal size={22} />} />
          <NavItem icon={<Box size={22} />} />
        </div>
      </nav>

      {/* --- MAIN CONTENT (BENTO BOX LAYOUT) --- */}
      <main className="flex-1 h-full overflow-y-auto z-10 px-8 py-10 md:px-16 scrollbar-hide relative">
        <div className="max-w-5xl mx-auto flex flex-col gap-10">
          
          {/* Header */}
          <motion.header 
            initial={{ opacity: 0, y: 15 }} 
            animate={{ opacity: 1, y: 0 }} 
            transition={{ duration: 0.8, ease: [0.16, 1, 0.3, 1] }}
            className="flex items-end justify-between"
          >
            <div>
              <p className="text-[#86868B] font-medium text-sm tracking-widest uppercase mb-2">March 12, 2026</p>
              <h1 className="text-5xl md:text-6xl font-serif font-medium tracking-tight text-[#1D1D1F]">
                Good morning.
              </h1>
            </div>
            <div className="hidden md:flex items-center gap-3 bg-white/50 backdrop-blur-md px-6 py-3 rounded-full border border-black/5 shadow-[0_2px_12px_rgba(0,0,0,0.03)] cursor-pointer hover:bg-white transition-colors">
              <Plus size={18} />
              <span className="text-sm font-medium">New Project</span>
            </div>
          </motion.header>

          {/* Grid / Bento layout */}
          <div className="grid grid-cols-12 gap-6 w-full">

            {/* Hero Stat Box - Efficiency & Coding Time */}
            <motion.div 
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.8, delay: 0.1, ease: [0.16, 1, 0.3, 1] }}
              className="col-span-12 md:col-span-8 apple-card p-10 relative overflow-hidden flex flex-col justify-between"
            >
              {/* Very minimal subtle graphic replacing the flashy colors */}
              <div className="absolute right-[-10%] bottom-[-10%] w-[50%] h-[150%] bg-gradient-to-tr from-[#E8E8ED] to-white transform -rotate-12 blur-3xl opacity-50 z-0 pointer-events-none"></div>
              
              <div className="relative z-10">
                <div className="flex items-center gap-2 text-[#86868B] mb-2 font-medium">
                  <Sparkles size={16} />
                  <span>Efficiency Index</span>
                </div>
                <div className="flex items-baseline gap-2">
                  <h2 className="text-7xl font-light font-serif tracking-tighter loading-none">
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

            {/* Minimal Knowledge Base Box */}
            <motion.div 
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.8, delay: 0.2, ease: [0.16, 1, 0.3, 1] }}
              className="col-span-12 md:col-span-4 apple-card p-8 flex flex-col justify-between"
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

            {/* Todo Section */}
            <motion.div 
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.8, delay: 0.3, ease: [0.16, 1, 0.3, 1] }}
              className="col-span-12 lg:col-span-7 apple-card p-10"
            >
              <div className="flex justify-between items-center mb-8">
                <h3 className="text-xl font-medium text-[#1D1D1F]">Pending Tasks</h3>
                <button className="text-[#86868B] hover:text-black transition-colors font-medium text-sm flex items-center gap-1">
                  View List <ArrowRight size={14} />
                </button>
              </div>

              <div className="flex flex-col gap-0 border border-[#E8E8ED] bg-[#F9F9FB] rounded-2xl overflow-hidden">
                <TodoRow active={true} title="Refactor System Architecture" time="09:00 AM" />
                <div className="w-full h-[1px] bg-[#E8E8ED] ml-12"></div>
                <TodoRow active={false} title="Tauri Rust binding integration" time="02:00 PM" />
                <div className="w-full h-[1px] bg-[#E8E8ED] ml-12"></div>
                <TodoRow active={false} title="Code review for core pipeline" time="04:30 PM" />
              </div>
            </motion.div>

            {/* Quick Chart / Metric box */}
            <motion.div 
              initial={{ opacity: 0, y: 20 }}
              animate={{ opacity: 1, y: 0 }}
              transition={{ duration: 0.8, delay: 0.4, ease: [0.16, 1, 0.3, 1] }}
              className="col-span-12 lg:col-span-5 apple-card p-10 flex flex-col items-center justify-center bg-black text-white relative"
            >
              <div className="absolute inset-0 bg-[radial-gradient(ellipse_at_center,rgba(255,255,255,0.1)_0%,transparent_70%)] pointer-events-none"></div>
              <h3 className="font-serif text-3xl font-light mb-4 text-center z-10">Minimal. Powerful.</h3>
              <p className="text-[#86868B] text-center text-sm font-medium z-10 max-w-xs">
                Zero distractions. Everything seamlessly integrated for ultimate productivity.
              </p>
            </motion.div>

          </div>
        </div>
      </main>

      {/* --- RIGHT PANEL (FLOATING AI ASSISTANT) --- */}
      <motion.aside 
        initial={{ x: 100, opacity: 0 }}
        animate={{ x: 0, opacity: 1 }}
        transition={{ duration: 1, delay: 0.2, ease: [0.16, 1, 0.3, 1] }}
        className="w-[380px] p-6 z-20"
      >
        <div className="apple-glass w-full h-full rounded-[2rem] flex flex-col overflow-hidden">
          
          <div className="px-6 py-6 pb-4 border-b border-black/5 flex items-center justify-between">
            <div className="flex items-center gap-3">
              <div className="w-8 h-8 rounded-full bg-[#1D1D1F] text-white flex items-center justify-center">
                <Sparkles size={14} />
              </div>
              <div className="flex flex-col">
                <span className="font-medium text-sm leading-none">Stella Assistant</span>
                <span className="text-[#86868B] text-[10px] uppercase font-bold tracking-wider mt-1">Available</span>
              </div>
            </div>
          </div>

          <div className="flex-1 p-6 overflow-y-auto flex flex-col gap-6">
            <AIResponse text="The interface has been completely redesigned. Monochrome palette, noise textures, and refined typography. How does this industrial look feel to you?" />
            <UserMessage text="Much better. This is exactly the Apple/Tech aesthetic I wanted." />
            <AIResponse text="Calculated and applied. I've also updated the data structures for maximum clarity." />
          </div>

          <div className="p-4 pt-0">
            <div className="w-full bg-white border border-[#E8E8ED] rounded-full px-5 py-3 shadow-[0_2px_8px_rgba(0,0,0,0.02)] flex items-center">
              <input 
                type="text"
                placeholder="Ask Stella..."
                className="w-full bg-transparent outline-none text-sm placeholder-[#86868B]"
              />
              <button className="w-8 h-8 rounded-full bg-black text-white flex items-center justify-center hover:scale-105 transition-transform flex-shrink-0">
                <ArrowRight size={14} />
              </button>
            </div>
          </div>

        </div>
      </motion.aside>

    </div>
  );
}

// Minimal Components
function NavItem({ active, icon }: { active?: boolean, icon: React.ReactNode }) {
  return (
    <div className={`w-12 h-12 rounded-xl flex items-center justify-center transition-all duration-300 cursor-pointer
      ${active ? 'bg-white shadow-[0_2px_10px_rgba(0,0,0,0.04)] text-black border border-[#E8E8ED]' : 'text-[#86868B] hover:bg-black/5 hover:text-black'}`}>
      {icon}
    </div>
  );
}

function TodoRow({ active, title, time }: { active?: boolean, title: string, time: string }) {
  return (
    <div className="group flex items-center gap-4 px-5 py-4 cursor-pointer hover:bg-black/[0.02] transition-colors">
      <div className={`w-5 h-5 rounded-full border-[1.5px] flex items-center justify-center transition-all
        ${active ? 'bg-black border-black text-white' : 'border-[#C7C7CC] text-transparent group-hover:border-black'}`}>
        <CheckCircle2 size={12} className={active ? "opacity-100" : "opacity-0"} />
      </div>
      <div className="flex-1">
        <h4 className={`text-sm font-medium ${active ? 'line-through text-[#86868B]' : 'text-[#1D1D1F]'}`}>
          {title}
        </h4>
      </div>
      <div className="text-xs font-medium text-[#86868B] tracking-wide">
        {time}
      </div>
    </div>
  );
}

function AIResponse({ text }: { text: string }) {
  return (
    <div className="flex gap-3 max-w-[90%]">
      <div className="w-6 h-6 rounded-full bg-black flex-shrink-0 flex items-center justify-center text-white mt-1 shadow-sm">
        <Sparkles size={10} />
      </div>
      <div className="text-[14px] leading-relaxed text-[#1D1D1F] font-medium tracking-tight">
        {text}
      </div>
    </div>
  );
}

function UserMessage({ text }: { text: string }) {
  return (
    <div className="self-end max-w-[85%] bg-[#F5F5F7] border border-[#E8E8ED] rounded-2xl rounded-tr-sm p-4 text-[13px] leading-relaxed text-[#1D1D1F] font-medium shadow-sm">
      {text}
    </div>
  );
}
