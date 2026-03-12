import { CheckCircle2 } from 'lucide-react'

export function TodoRow({
  active,
  title,
  time,
}: {
  active?: boolean
  title: string
  time: string
}) {
  return (
    <div className="group flex items-center gap-4 px-5 py-4 cursor-pointer hover:bg-black/[0.02] transition-colors">
      <div
        className={`w-5 h-5 rounded-full border-[1.5px] flex items-center justify-center transition-all ${
          active ? 'bg-black border-black text-white' : 'border-[#C7C7CC] text-transparent group-hover:border-black'
        }`}
      >
        <CheckCircle2 size={12} className={active ? 'opacity-100' : 'opacity-0'} />
      </div>
      <div className="flex-1">
        <h4 className={`text-sm font-medium ${active ? 'line-through text-[#86868B]' : 'text-[#1D1D1F]'}`}>
          {title}
        </h4>
      </div>
      <div className="text-xs font-medium text-[#86868B] tracking-wide">{time}</div>
    </div>
  )
}
