import { Sparkles } from 'lucide-react'
import ReactMarkdown from 'react-markdown'
import remarkGfm from 'remark-gfm'

export function AIResponse({ text, streaming }: { text: string; streaming?: boolean }) {
  return (
    <div className="flex gap-3 max-w-[90%]">
      <div className="w-6 h-6 rounded-full bg-black flex-shrink-0 flex items-center justify-center text-white mt-1 shadow-sm">
        <Sparkles size={10} />
      </div>
      <div className="text-[13px] leading-relaxed text-[#1D1D1F]">
        <div className="prose prose-sm prose-neutral max-w-none prose-p:my-1 prose-headings:my-2 prose-ul:my-1 prose-ol:my-1 prose-pre:my-1 prose-code:text-xs prose-code:before:content-none prose-code:after:content-none">
          <ReactMarkdown remarkPlugins={[remarkGfm]}>{text}</ReactMarkdown>
        </div>
        {streaming && <span className="inline-block w-1 h-3 bg-black ml-1 animate-pulse" />}
      </div>
    </div>
  )
}

export function UserMessage({ text }: { text: string }) {
  return (
    <div className="self-end max-w-[85%] bg-[#F5F5F7] border border-[#E8E8ED] rounded-2xl rounded-tr-sm p-4 text-[13px] leading-relaxed text-[#1D1D1F] font-medium shadow-sm">
      {text}
    </div>
  )
}

export function ReasoningMessage({ text, streaming }: { text: string; streaming?: boolean }) {
  return (
    <div className="max-w-[90%] border border-dashed border-[#D6D6DB] bg-[#FAFAFC] rounded-2xl p-3">
      <div className="text-[10px] uppercase tracking-wider text-[#86868B] mb-1">Reasoning</div>
      <div className="text-[12px] leading-relaxed text-[#4B4B50] whitespace-pre-wrap">{text}</div>
      {streaming && <span className="inline-block w-1 h-3 bg-[#86868B] ml-1 animate-pulse" />}
    </div>
  )
}

export function MetaMessage({ text }: { text: string }) {
  return (
    <div className="max-w-[90%] text-[11px] text-[#86868B] border border-[#E8E8ED] bg-white/80 rounded-xl px-3 py-2">
      {text}
    </div>
  )
}

export function ToolCallMessage({ text }: { text: string }) {
  const toolName = text.match(/Tool call:\s*([^\n]+)/)?.[1] ?? text

  return (
    <div className="max-w-[90%] border border-[#E8E8ED] bg-[#F9F9FB] rounded-xl px-3 py-2">
      <div className="text-[10px] uppercase tracking-wider text-[#86868B] mb-1">Tool Call</div>
      <div className="text-[12px] leading-relaxed text-[#1D1D1F] font-mono">{toolName}</div>
    </div>
  )
}

export function ToolResultMessage({ text }: { text: string }) {
  return (
    <div className="max-w-[90%] border border-[#E8E8ED] bg-white rounded-xl px-3 py-2">
      <div className="text-[10px] uppercase tracking-wider text-[#86868B] mb-1">Tool Result</div>
      <pre className="text-[11px] leading-relaxed whitespace-pre-wrap text-[#1D1D1F] font-mono">{text}</pre>
    </div>
  )
}
